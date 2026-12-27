//! Expedition Campaign: Campaign Mode as a routed roguelite run.
//!
//! Playtest evidence (2026-12-27, headless autopilot, 40x20 Normal,
//! Campaign seeds 1..=3) showed the old campaign was a corridor with
//! no decisions in it: level-ups landed at ticks 323/746/1265/2883
//! (seed 1), each one silently swapping in a denser obstacle map
//! (205-368 blocked cells) and resetting the food counter to zero.
//! Campaign was excluded from the living arena, contracts, rivals,
//! and the ghost, so nothing about a level differed except wall
//! density; there was no route, no reward, no endpoint, and death
//! simply erased the level. Two of three seeds died at level 3
//! having made no choice the whole run.
//!
//! The expedition fixes that vertically. Campaign Mode now opens a
//! seeded branching route map: nine depths, three lanes, one boss
//! gate. Every node is a board with a food objective, and the node
//! kind decides which of the game's existing systems wake up on
//! that board — Elite and Boss nodes field live rivals and a living
//! arena, Contract nodes issue run contracts, Cache nodes guarantee
//! merchant/bonus/power-up spawns, Rest nodes heal, and the Boss
//! gate spawns a real boss. Score, lives, snake length, player
//! level, XP, and in-game upgrades carry from node to node, so the
//! route you pick is a build decision, not a menu. Elite and Cache
//! nodes offer a choice of three relics that bend the rest of the
//! expedition (cheaper objectives, richer rewards, a second wind).
//! Progress persists in `Statistics`, so closing the game mid-route
//! resumes at the map; clearing the boss completes the act and the
//! next expedition is seeded fresh at a higher act.
//!
//! The map generator and progress state are pure and deterministic
//! (private xorshift stream, never `Game::rng`), so a seed always
//! deals the same route and seeded mode spawns are untouched.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Write as _;

use rand::Rng;
use serde::{Deserialize, Serialize};

use super::{Boss, BossType, Game, GameMode, GameState, InGameUpgrade, PowerUp, PowerUpType};
use crate::snake::Point;

/// Depths in one expedition route, start (0) to boss gate (8).
pub const EXPEDITION_DEPTHS: u8 = 9;
/// Lanes across the route map.
pub const EXPEDITION_LANES: u8 = 3;

/// What a route node asks of you, and which systems it wakes up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpeditionNodeKind {
    /// Plain campaign board: eat the objective, move on.
    Forage,
    /// Live rivals race you and the arena escalates; relic on clear.
    Elite,
    /// Run contracts issue all board long; clear one for a bonus.
    Contract,
    /// Merchant, bonus food, and a power-up are guaranteed; relic.
    Cache,
    /// Short objective; clearing it restores lives.
    Rest,
    /// A boss, all three rivals, and the arena. Clears the act.
    Boss,
}

impl ExpeditionNodeKind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Forage => "Forage",
            Self::Elite => "Elite",
            Self::Contract => "Contract",
            Self::Cache => "Cache",
            Self::Rest => "Rest",
            Self::Boss => "Boss",
        }
    }

    /// Short label that fits a route-map slot.
    #[must_use]
    pub const fn map_label(self) -> &'static str {
        match self {
            Self::Forage => "Forage",
            Self::Elite => "Elite",
            Self::Contract => "Terms",
            Self::Cache => "Cache",
            Self::Rest => "Rest",
            Self::Boss => "Boss",
        }
    }

    /// One-letter map glyph (shape-coded, not color-only).
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Forage => 'F',
            Self::Elite => 'E',
            Self::Contract => 'C',
            Self::Cache => '$',
            Self::Rest => '+',
            Self::Boss => 'B',
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Forage => "A quiet board. Eat the objective and move on.",
            Self::Elite => "Rivals race you while the arena closes in. Relic on clear.",
            Self::Contract => "Contracts issue all board long. Clear one for a bonus.",
            Self::Cache => "Merchant, bonus food, and a power-up guaranteed. Relic on clear.",
            Self::Rest => "A short board. Clearing it restores lives.",
            Self::Boss => "A boss, every rival, and a living arena. Clear it to finish the act.",
        }
    }

    /// Whether live rivals enter this node's board.
    #[must_use]
    pub const fn fields_rivals(self) -> bool {
        matches!(self, Self::Elite | Self::Boss)
    }

    /// Whether run contracts issue on this node's board.
    #[must_use]
    pub const fn fields_contracts(self) -> bool {
        matches!(self, Self::Contract | Self::Boss)
    }

    /// Whether the living arena escalates on this node's board.
    #[must_use]
    pub const fn fields_arena(self) -> bool {
        matches!(self, Self::Elite | Self::Boss)
    }

    /// Whether clearing this node offers a relic choice.
    #[must_use]
    pub const fn grants_relic(self) -> bool {
        matches!(self, Self::Elite | Self::Cache)
    }
}

/// One stop on the route map.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpeditionNode {
    pub id: usize,
    pub depth: u8,
    pub lane: u8,
    pub kind: ExpeditionNodeKind,
    pub name: String,
    pub food_goal: u32,
    pub danger: u32,
    pub reward_coins: u32,
    pub reward_xp: u32,
    /// Node ids reachable from here (next depth, adjacent lanes).
    pub links: Vec<usize>,
}

/// A seeded route map for one act.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpeditionMap {
    pub seed: u64,
    pub act: u32,
    pub nodes: Vec<ExpeditionNode>,
}

struct XorShift(u64);

impl XorShift {
    const fn next_below(&mut self, bound: u64) -> u64 {
        let mut x = if self.0 == 0 { 0x9E37_79B9_7F4A_7C15 } else { self.0 };
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        if bound == 0 { 0 } else { x % bound }
    }
}

const FORAGE_NAMES: [&str; 6] = [
    "Ember Meadow",
    "Quiet Hollow",
    "Mossback Field",
    "Sunken Orchard",
    "Lowgrass Run",
    "Pale Thicket",
];
const ELITE_NAMES: [&str; 6] = [
    "Vex's Crossing",
    "The Proving Ring",
    "Rookfall",
    "Champion's Furrow",
    "The Gauntlet",
    "Mossgrave",
];
const CONTRACT_NAMES: [&str; 6] = [
    "Ledger Bend",
    "The Counting House",
    "Sealed Terms",
    "Broker's Hollow",
    "The Fine Print",
    "Due Date Downs",
];
const CACHE_NAMES: [&str; 6] = [
    "Buried Pantry",
    "The Gilded Burrow",
    "Smuggler's Coil",
    "Hoard Hollow",
    "The Velvet Vault",
    "Pilfered Stores",
];
const REST_NAMES: [&str; 6] = [
    "Stillwater Camp",
    "The Warm Stones",
    "Lantern Rest",
    "Soft Earth",
    "The Quiet Coil",
    "Hearth Hollow",
];
const BOSS_NAMES: [&str; 6] = [
    "The Gatekeeper",
    "Throne of Scales",
    "The Last Furrow",
    "Crown Hollow",
    "The Warden's Coil",
    "Gate of Teeth",
];

fn node_name(kind: ExpeditionNodeKind, rng: &mut XorShift) -> String {
    let names = match kind {
        ExpeditionNodeKind::Forage => &FORAGE_NAMES,
        ExpeditionNodeKind::Elite => &ELITE_NAMES,
        ExpeditionNodeKind::Contract => &CONTRACT_NAMES,
        ExpeditionNodeKind::Cache => &CACHE_NAMES,
        ExpeditionNodeKind::Rest => &REST_NAMES,
        ExpeditionNodeKind::Boss => &BOSS_NAMES,
    };
    let index = usize::try_from(rng.next_below(names.len() as u64)).unwrap_or(0);
    names[index].to_string()
}

fn roll_kind(depth: u8, rng: &mut XorShift) -> ExpeditionNodeKind {
    let roll = rng.next_below(100);
    let kind = match roll {
        0..=33 => ExpeditionNodeKind::Forage,
        34..=55 => ExpeditionNodeKind::Contract,
        56..=71 => ExpeditionNodeKind::Cache,
        72..=87 => ExpeditionNodeKind::Elite,
        _ => ExpeditionNodeKind::Rest,
    };
    // No resting before the route has asked anything of you.
    if depth <= 1 && kind == ExpeditionNodeKind::Rest {
        ExpeditionNodeKind::Forage
    } else {
        kind
    }
}

impl ExpeditionMap {
    /// Deal the route for `seed`/`act`. Deterministic: the same
    /// pair always produces the same map, and every node can reach
    /// the boss gate by following links.
    #[must_use]
    pub fn generate(seed: u64, act: u32) -> Self {
        let mut rng = XorShift(seed ^ u64::from(act).wrapping_mul(0xBF58_476D_1CE4_E5B9));
        // Guaranteed beats: a rest at the midpoint, an elite guarding
        // the approach to the boss.
        let elite_lane = u8::try_from(rng.next_below(u64::from(EXPEDITION_LANES))).unwrap_or(1);
        // One midpoint flank is always a Cache, the other a Contract.
        let cache_lane = if rng.next_below(2) == 0 { 0 } else { 2 };
        let mut nodes: Vec<ExpeditionNode> = Vec::new();
        for depth in 0..EXPEDITION_DEPTHS {
            let lanes: &[u8] = if depth == 0 || depth == EXPEDITION_DEPTHS - 1 {
                &[1]
            } else {
                &[0, 1, 2]
            };
            for &lane in lanes {
                let kind = if depth == 0 {
                    ExpeditionNodeKind::Forage
                } else if depth == EXPEDITION_DEPTHS - 1 {
                    ExpeditionNodeKind::Boss
                } else if depth == 4 && lane == 1 {
                    ExpeditionNodeKind::Rest
                } else if depth == 4 {
                    // The midpoint flanks are always worth the detour.
                    if lane == cache_lane {
                        ExpeditionNodeKind::Cache
                    } else {
                        ExpeditionNodeKind::Contract
                    }
                } else if depth == EXPEDITION_DEPTHS - 2 && lane == elite_lane {
                    ExpeditionNodeKind::Elite
                } else {
                    roll_kind(depth, &mut rng)
                };
                let depth_u32 = u32::from(depth);
                let food_goal = match kind {
                    ExpeditionNodeKind::Forage => 4 + depth_u32 / 2,
                    ExpeditionNodeKind::Contract => 5 + depth_u32 / 2,
                    ExpeditionNodeKind::Cache => 4 + depth_u32 / 3,
                    ExpeditionNodeKind::Rest => 3,
                    ExpeditionNodeKind::Elite => 6 + depth_u32 / 2,
                    ExpeditionNodeKind::Boss => 8 + act.min(4),
                };
                let danger = 1 + depth_u32 / 2
                    + match kind {
                        ExpeditionNodeKind::Elite => 2,
                        ExpeditionNodeKind::Boss => 4,
                        ExpeditionNodeKind::Contract => 1,
                        _ => 0,
                    };
                let base_coins = match kind {
                    ExpeditionNodeKind::Forage => 30,
                    ExpeditionNodeKind::Contract => 55,
                    ExpeditionNodeKind::Cache => 90,
                    ExpeditionNodeKind::Rest => 15,
                    ExpeditionNodeKind::Elite => 110,
                    ExpeditionNodeKind::Boss => 300,
                };
                let reward_coins = base_coins + depth_u32 * 8 + act.saturating_sub(1) * 15;
                let reward_xp = 4 + depth_u32 + danger;
                nodes.push(ExpeditionNode {
                    id: nodes.len(),
                    depth,
                    lane,
                    kind,
                    name: node_name(kind, &mut rng),
                    food_goal,
                    danger,
                    reward_coins,
                    reward_xp,
                    links: Vec::new(),
                });
            }
        }
        // Links: next depth, same or adjacent lane. The start links
        // to all three first lanes; every depth-7 node links to the
        // boss, so no route can dead-end.
        let layout: Vec<(u8, u8)> = nodes.iter().map(|n| (n.depth, n.lane)).collect();
        for node in &mut nodes {
            node.links = layout
                .iter()
                .enumerate()
                .filter(|(_, (depth, lane))| {
                    *depth == node.depth + 1 && lane.abs_diff(node.lane) <= 1
                })
                .map(|(id, _)| id)
                .collect();
        }
        Self { seed, act, nodes }
    }

    #[must_use]
    pub fn node(&self, id: usize) -> Option<&ExpeditionNode> {
        self.nodes.get(id)
    }

    /// The start node (depth 0).
    #[must_use]
    pub fn start(&self) -> &ExpeditionNode {
        &self.nodes[0]
    }

    /// The boss gate (final depth).
    ///
    /// # Panics
    /// Panics only if the map has no nodes, which `generate` never
    /// produces.
    #[must_use]
    pub fn boss(&self) -> &ExpeditionNode {
        self.nodes.last().expect("map always has a boss gate")
    }
}

/// Build-defining rewards chosen after Elite/Cache nodes. A relic
/// lasts for the rest of the expedition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpeditionRelic {
    /// +1 life immediately.
    EmberHeart,
    /// Node coin rewards +50%.
    CoinCompass,
    /// Every node objective is 1 food shorter (minimum 3).
    LongTable,
    /// Contract nodes pay double; contracts also issue on Cache nodes.
    ScoutLens,
    /// Elite/Boss coin rewards +75%.
    RivalBane,
    /// A merchant waits on every node.
    MerchantSeal,
    /// Rest nodes heal +2 instead of +1; +1 life immediately.
    ThickScales,
    /// XP rewards +50%; the boss objective is 1 food shorter.
    StarChart,
    /// Once per expedition, a fatal death leaves you at 1 life.
    SecondWind,
}

impl ExpeditionRelic {
    pub const ALL: [Self; 9] = [
        Self::EmberHeart,
        Self::CoinCompass,
        Self::LongTable,
        Self::ScoutLens,
        Self::RivalBane,
        Self::MerchantSeal,
        Self::ThickScales,
        Self::StarChart,
        Self::SecondWind,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::EmberHeart => "Ember Heart",
            Self::CoinCompass => "Coin Compass",
            Self::LongTable => "Long Table",
            Self::ScoutLens => "Scout Lens",
            Self::RivalBane => "Rival Bane",
            Self::MerchantSeal => "Merchant Seal",
            Self::ThickScales => "Thick Scales",
            Self::StarChart => "Star Chart",
            Self::SecondWind => "Second Wind",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::EmberHeart => '♥',
            Self::CoinCompass => '◎',
            Self::LongTable => '≡',
            Self::ScoutLens => '◉',
            Self::RivalBane => '⚔',
            Self::MerchantSeal => '§',
            Self::ThickScales => '▦',
            Self::StarChart => '✦',
            Self::SecondWind => '↺',
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::EmberHeart => "+1 life, right now.",
            Self::CoinCompass => "Node coin rewards +50%.",
            Self::LongTable => "Every objective is 1 food shorter (min 3).",
            Self::ScoutLens => "Contract nodes pay double; contracts issue on Cache nodes too.",
            Self::RivalBane => "Elite and Boss coin rewards +75%.",
            Self::MerchantSeal => "A merchant waits on every node.",
            Self::ThickScales => "+1 life now; Rest nodes heal +2.",
            Self::StarChart => "XP rewards +50%; boss objective 1 shorter.",
            Self::SecondWind => "Once per expedition, death leaves you at 1 life instead.",
        }
    }
}

/// Persistent expedition progress, stored in `Statistics` so the
/// route survives closing the game. Lifetime counters ride along.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExpeditionProgress {
    /// A route is in progress (not yet cleared or failed).
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub seed: u64,
    #[serde(default = "default_act")]
    pub act: u32,
    /// Last node cleared; `None` before the first clear.
    #[serde(default)]
    pub current: Option<usize>,
    #[serde(default)]
    pub completed: Vec<usize>,
    /// Highlighted reachable node on the map screen.
    #[serde(default)]
    pub selected: Option<usize>,
    /// Relic choices waiting to be picked (blocks route selection).
    #[serde(default)]
    pub pending_relics: Vec<ExpeditionRelic>,
    #[serde(default)]
    pub relic_selection: usize,
    #[serde(default)]
    pub relics: Vec<ExpeditionRelic>,
    #[serde(default)]
    pub second_wind_used: bool,
    // Carried run state, restored at the start of every node.
    #[serde(default)]
    pub carried_score: u32,
    /// 0 means "use the board's default lives" (fresh expedition).
    #[serde(default)]
    pub carried_lives: u32,
    #[serde(default = "default_carried_length")]
    pub carried_length: usize,
    #[serde(default = "default_player_level")]
    pub carried_player_level: u32,
    #[serde(default)]
    pub carried_xp: u32,
    #[serde(default = "default_xp_to_next")]
    pub carried_xp_to_next: u32,
    #[serde(default)]
    pub carried_upgrades: HashMap<InGameUpgrade, u32>,
    // Lifetime record.
    #[serde(default)]
    pub nodes_cleared: u32,
    #[serde(default)]
    pub expeditions_completed: u32,
    #[serde(default)]
    pub expeditions_failed: u32,
    #[serde(default)]
    pub best_depth: u32,
    #[serde(default)]
    pub total_coins_earned: u32,
    /// Victory/defeat text waiting to be acknowledged on the map.
    #[serde(default)]
    pub last_outcome: String,
    #[serde(default)]
    pub outcome_pending: bool,
}

const fn default_act() -> u32 {
    1
}

const fn default_carried_length() -> usize {
    3
}

const fn default_player_level() -> u32 {
    1
}

const fn default_xp_to_next() -> u32 {
    5
}

impl Default for ExpeditionProgress {
    fn default() -> Self {
        Self {
            active: false,
            seed: 0,
            act: 1,
            current: None,
            completed: Vec::new(),
            selected: None,
            pending_relics: Vec::new(),
            relic_selection: 0,
            relics: Vec::new(),
            second_wind_used: false,
            carried_score: 0,
            carried_lives: 0,
            carried_length: default_carried_length(),
            carried_player_level: default_player_level(),
            carried_xp: 0,
            carried_xp_to_next: default_xp_to_next(),
            carried_upgrades: HashMap::new(),
            nodes_cleared: 0,
            expeditions_completed: 0,
            expeditions_failed: 0,
            best_depth: 0,
            total_coins_earned: 0,
            last_outcome: String::new(),
            outcome_pending: false,
        }
    }
}

impl ExpeditionProgress {
    /// The route map for the current seed/act (regenerated, never
    /// stored, so saves stay small and maps can never desync).
    #[must_use]
    pub fn map(&self) -> ExpeditionMap {
        ExpeditionMap::generate(self.seed, self.act)
    }

    /// Start a fresh expedition at the current act (a failed act is
    /// retried; a cleared act has already advanced `act`).
    pub fn start_new(&mut self, seed: u64) {
        self.active = true;
        self.seed = if seed == 0 { 0x5EED } else { seed };
        self.current = None;
        self.completed.clear();
        self.selected = Some(0);
        self.pending_relics.clear();
        self.relic_selection = 0;
        self.relics.clear();
        self.second_wind_used = false;
        self.carried_score = 0;
        self.carried_lives = 0;
        self.carried_length = default_carried_length();
        self.carried_player_level = default_player_level();
        self.carried_xp = 0;
        self.carried_xp_to_next = default_xp_to_next();
        self.carried_upgrades.clear();
        self.outcome_pending = false;
        self.last_outcome.clear();
    }

    #[must_use]
    pub fn has_relic(&self, relic: ExpeditionRelic) -> bool {
        self.relics.contains(&relic)
    }

    /// Nodes the player may enter next, in lane order. Empty while
    /// a relic choice is pending or no expedition is active.
    #[must_use]
    pub fn reachable_ids(&self) -> Vec<usize> {
        if !self.active || !self.pending_relics.is_empty() {
            return Vec::new();
        }
        let map = self.map();
        let mut ids = self.current.map_or_else(
            || vec![map.start().id],
            |current| {
                map.node(current)
                    .map_or_else(Vec::new, |node| node.links.clone())
            },
        );
        ids.retain(|id| !self.completed.contains(id));
        ids.sort_by_key(|id| map.node(*id).map_or(0, |node| node.lane));
        ids
    }

    /// The highlighted node, repairing the selection if it went stale.
    pub fn selected_node(&mut self) -> Option<ExpeditionNode> {
        let reachable = self.reachable_ids();
        if reachable.is_empty() {
            return None;
        }
        if !self.selected.is_some_and(|id| reachable.contains(&id)) {
            self.selected = reachable.first().copied();
        }
        self.selected.and_then(|id| self.map().node(id).cloned())
    }

    /// Cycle the map highlight (or the relic choice) by `delta`.
    pub fn move_selection(&mut self, delta: i32) {
        if !self.pending_relics.is_empty() {
            let count = i32::try_from(self.pending_relics.len()).unwrap_or(1).max(1);
            let current = i32::try_from(self.relic_selection).unwrap_or(0);
            self.relic_selection =
                usize::try_from((current + delta).rem_euclid(count)).unwrap_or(0);
            return;
        }
        let reachable = self.reachable_ids();
        if reachable.is_empty() {
            return;
        }
        let current = self
            .selected
            .and_then(|id| reachable.iter().position(|&r| r == id))
            .unwrap_or(0);
        let count = i32::try_from(reachable.len()).unwrap_or(1).max(1);
        let next = (i32::try_from(current).unwrap_or(0) + delta).rem_euclid(count);
        self.selected = reachable.get(usize::try_from(next).unwrap_or(0)).copied();
    }

    /// Objective for a node after relic adjustments.
    #[must_use]
    pub fn adjusted_food_goal(&self, node: &ExpeditionNode) -> u32 {
        let mut goal = node.food_goal;
        if self.has_relic(ExpeditionRelic::LongTable) {
            goal = goal.saturating_sub(1);
        }
        if node.kind == ExpeditionNodeKind::Boss && self.has_relic(ExpeditionRelic::StarChart) {
            goal = goal.saturating_sub(1);
        }
        goal.max(3)
    }

    /// Coin reward for a node after relic adjustments (before any
    /// in-board bonuses like a cleared contract).
    #[must_use]
    pub fn adjusted_coins(&self, node: &ExpeditionNode) -> u32 {
        let mut coins = node.reward_coins;
        if self.has_relic(ExpeditionRelic::CoinCompass) {
            coins += coins / 2;
        }
        if matches!(node.kind, ExpeditionNodeKind::Elite | ExpeditionNodeKind::Boss)
            && self.has_relic(ExpeditionRelic::RivalBane)
        {
            coins += coins * 3 / 4;
        }
        if node.kind == ExpeditionNodeKind::Contract
            && self.has_relic(ExpeditionRelic::ScoutLens)
        {
            coins *= 2;
        }
        coins
    }

    /// XP reward for a node after relic adjustments.
    #[must_use]
    pub fn adjusted_xp(&self, node: &ExpeditionNode) -> u32 {
        let mut xp = node.reward_xp;
        if self.has_relic(ExpeditionRelic::StarChart) {
            xp += xp / 2;
        }
        if node.kind == ExpeditionNodeKind::Contract
            && self.has_relic(ExpeditionRelic::ScoutLens)
        {
            xp *= 2;
        }
        xp
    }

    fn roll_relic_choices(&self, node: &ExpeditionNode) -> Vec<ExpeditionRelic> {
        let mut rng = XorShift(
            self.seed
                ^ (node.id as u64).wrapping_mul(0x94D0_49BB_1331_11EB)
                ^ u64::from(self.nodes_cleared).wrapping_mul(0x2545_F491_4F6C_DD1D),
        );
        let mut pool: Vec<ExpeditionRelic> = ExpeditionRelic::ALL
            .into_iter()
            .filter(|relic| !self.has_relic(*relic))
            .collect();
        if pool.len() < 3 {
            pool = ExpeditionRelic::ALL.to_vec();
        }
        let mut choices = Vec::new();
        while choices.len() < 3 && !pool.is_empty() {
            let index = usize::try_from(rng.next_below(pool.len() as u64)).unwrap_or(0);
            choices.push(pool.remove(index));
        }
        choices
    }

    /// Record a cleared node. Returns true when the expedition is
    /// complete (boss gate cleared).
    pub fn complete_node(&mut self, node: &ExpeditionNode, coins_earned: u32) -> bool {
        if !self.completed.contains(&node.id) {
            self.completed.push(node.id);
        }
        self.current = Some(node.id);
        self.nodes_cleared = self.nodes_cleared.saturating_add(1);
        self.best_depth = self.best_depth.max(u32::from(node.depth) + 1);
        self.total_coins_earned = self.total_coins_earned.saturating_add(coins_earned);
        if node.kind == ExpeditionNodeKind::Boss {
            self.active = false;
            self.expeditions_completed = self.expeditions_completed.saturating_add(1);
            self.last_outcome = format!(
                "Act {} cleared at {}! Score {} · {} nodes · {} relics. The route redraws deeper.",
                self.act,
                node.name,
                self.carried_score,
                self.completed.len(),
                self.relics.len(),
            );
            self.act = self.act.saturating_add(1);
            self.outcome_pending = true;
            self.pending_relics.clear();
            self.selected = None;
            true
        } else {
            if node.kind.grants_relic() {
                self.pending_relics = self.roll_relic_choices(node);
                self.relic_selection = 0;
            }
            self.selected = node.links.first().copied();
            false
        }
    }

    /// Record a failed expedition (final death on a node board).
    pub fn fail(&mut self, node_name: &str) {
        self.active = false;
        self.expeditions_failed = self.expeditions_failed.saturating_add(1);
        self.pending_relics.clear();
        self.selected = None;
        self.last_outcome = format!(
            "The expedition fell at {node_name} (act {}, depth {}/{}). Score {} banked in memory only.",
            self.act,
            self.best_depth,
            EXPEDITION_DEPTHS,
            self.carried_score,
        );
        self.outcome_pending = true;
    }

    /// Take the highlighted pending relic. Returns it, if any.
    pub fn choose_relic(&mut self) -> Option<ExpeditionRelic> {
        if self.pending_relics.is_empty() {
            return None;
        }
        let index = self.relic_selection.min(self.pending_relics.len() - 1);
        let relic = self.pending_relics[index];
        self.pending_relics.clear();
        self.relic_selection = 0;
        if !self.has_relic(relic) {
            self.relics.push(relic);
        }
        if matches!(relic, ExpeditionRelic::EmberHeart | ExpeditionRelic::ThickScales) {
            self.carried_lives = self.carried_lives.saturating_add(1).max(1);
        }
        // Highlight the first reachable node again.
        self.selected = self.reachable_ids().first().copied();
        Some(relic)
    }

    /// Compact route map lines, boss gate at the top. `✓` cleared,
    /// `@` current position, `>` highlighted, `*` reachable.
    #[must_use]
    pub fn map_lines(&self) -> Vec<String> {
        let map = self.map();
        let reachable = self.reachable_ids();
        let mut lines = Vec::new();
        for depth in (0..EXPEDITION_DEPTHS).rev() {
            let mut row = format!("{depth} ");
            for lane in 0..EXPEDITION_LANES {
                let node = map
                    .nodes
                    .iter()
                    .find(|node| node.depth == depth && node.lane == lane);
                match node {
                    Some(node) => {
                        let marker = if self.current == Some(node.id) {
                            '@'
                        } else if self.completed.contains(&node.id) {
                            '✓'
                        } else if self.selected == Some(node.id) && reachable.contains(&node.id) {
                            '>'
                        } else if reachable.contains(&node.id) {
                            '*'
                        } else {
                            ' '
                        };
                        let _ = write!(
                            row,
                            "{marker}[{}{:<6}]",
                            node.kind.glyph(),
                            node.kind.map_label()
                        );
                    }
                    None => row.push_str("          "),
                }
            }
            lines.push(row);
        }
        lines
    }

    /// One-line carried-state summary for the map screen and HUD.
    #[must_use]
    pub fn carried_label(&self) -> String {
        let relics = if self.relics.is_empty() {
            "no relics".to_string()
        } else {
            self.relics
                .iter()
                .map(|relic| format!("{} {}", relic.glyph(), relic.name()))
                .collect::<Vec<_>>()
                .join(" · ")
        };
        format!(
            "Act {} · score {} · lives {} · length {} · level {} · {relics}",
            self.act,
            self.carried_score,
            if self.carried_lives == 0 {
                "full".to_string()
            } else {
                self.carried_lives.to_string()
            },
            self.carried_length,
            self.carried_player_level,
        )
    }

    /// Game-over / victory recap lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.nodes_cleared == 0 && !self.active && self.last_outcome.is_empty() {
            return Vec::new();
        }
        let mut lines = Vec::new();
        if !self.last_outcome.is_empty() {
            lines.push(self.last_outcome.clone());
        }
        lines.push(format!(
            "Expeditions: {} cleared · {} failed · best depth {}/{} · {} nodes · {} coins earned",
            self.expeditions_completed,
            self.expeditions_failed,
            self.best_depth,
            EXPEDITION_DEPTHS,
            self.nodes_cleared,
            self.total_coins_earned,
        ));
        lines
    }
}

/// The node board currently being played, if any. Owned by `Game`;
/// persisted in save files so a mid-node save resumes the objective.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ExpeditionRun {
    #[serde(default)]
    pub active_node: Option<usize>,
    #[serde(default)]
    pub kind: Option<ExpeditionNodeKind>,
    #[serde(default)]
    pub node_name: String,
    #[serde(default)]
    pub depth: u8,
    #[serde(default)]
    pub food_goal: u32,
    #[serde(default)]
    pub food_at_start: u32,
    #[serde(default)]
    pub campaign_level: u32,
    #[serde(default)]
    pub contracts_at_start: u32,
    #[serde(default)]
    pub rival_downs_at_start: u32,
}

impl ExpeditionRun {
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active_node.is_some()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// HUD fragment, e.g. `Expedition Elite Vex's Crossing: food 3/9`.
    #[must_use]
    pub fn hud_label(&self, food_eaten_session: u32) -> Option<String> {
        let kind = self.kind?;
        let progress = food_eaten_session.saturating_sub(self.food_at_start);
        Some(format!(
            "Expedition {} {}: food {}/{}",
            kind.name(),
            self.node_name,
            progress.min(self.food_goal),
            self.food_goal,
        ))
    }
}

/// Inputs the map screen understands, shared by terminal and web.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpeditionInput {
    Previous,
    Next,
    Activate,
    Back,
}

impl Game {
    /// Open the expedition route map (Campaign Mode's front door).
    /// Resumes a persisted route, shows a pending outcome, or deals
    /// a fresh expedition.
    pub fn open_expedition_map(&mut self) {
        self.mode = GameMode::Campaign;
        if !self.stats.expedition.active && !self.stats.expedition.outcome_pending {
            let seed = self.rng.r#gen::<u64>();
            self.stats.expedition.start_new(seed);
            self.save_stats();
        }
        let _ = self.stats.expedition.selected_node();
        self.state = GameState::ExpeditionMap;
    }

    /// Handle one map-screen input.
    pub fn handle_expedition_input(&mut self, input: ExpeditionInput) {
        match input {
            ExpeditionInput::Back => {
                self.state = GameState::Menu;
            }
            ExpeditionInput::Previous => self.stats.expedition.move_selection(-1),
            ExpeditionInput::Next => self.stats.expedition.move_selection(1),
            ExpeditionInput::Activate => {
                if !self.stats.expedition.active {
                    // Acknowledge the outcome and deal the next route.
                    let seed = self.rng.r#gen::<u64>();
                    self.stats.expedition.start_new(seed);
                    self.save_stats();
                } else if !self.stats.expedition.pending_relics.is_empty() {
                    if let Some(relic) = self.stats.expedition.choose_relic() {
                        self.emit_audio(crate::audio::AudioEvent::ExpeditionRelic);
                        self.announcer.push(
                            self.tick_counter,
                            crate::accessibility::AnnouncementKind::Expedition,
                            format!("Relic taken: {} — {}", relic.name(), relic.description()),
                        );
                        self.save_stats();
                    }
                } else {
                    self.start_selected_expedition_node();
                }
            }
        }
    }

    /// Enter the highlighted node's board with carried state and
    /// the node's systems switched on.
    pub fn start_selected_expedition_node(&mut self) -> bool {
        let Some(node) = self.stats.expedition.selected_node() else {
            return false;
        };
        let progress = &self.stats.expedition;
        let food_goal = progress.adjusted_food_goal(&node);
        let campaign_level =
            1 + u32::from(node.depth) + progress.act.saturating_sub(1) * 3;
        self.expedition = ExpeditionRun {
            active_node: Some(node.id),
            kind: Some(node.kind),
            node_name: node.name.clone(),
            depth: node.depth,
            food_goal,
            food_at_start: 0,
            campaign_level,
            contracts_at_start: 0,
            rival_downs_at_start: 0,
        };
        self.mode = GameMode::Campaign;
        self.campaign_level = campaign_level;
        // Node boards derive from the expedition seed (see
        // `seed.rs`): the whole route is reproducible, and
        // retrying a node replays the board that beat you.
        let node_seed = crate::game::derive_seed(
            progress.seed,
            u64::try_from(node.id).unwrap_or(0) + u64::from(progress.act) * 1_000,
        );
        self.set_run_seed(node_seed);
        self.reset();
        self.apply_expedition_node_setup(&node);
        self.state = GameState::Playing;
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Expedition,
            format!(
                "Expedition {} node {}: eat {} food. {}",
                node.kind.name(),
                node.name,
                food_goal,
                node.kind.description(),
            ),
        );
        self.spawn_floating_text(
            f32::from(self.width) / 2.0,
            f32::from(self.height) / 3.0,
            format!("{}: {} — eat {}", node.kind.name().to_uppercase(), node.name, food_goal),
            crate::color::Color::Yellow,
        );
        true
    }

    /// Restore carried state after `reset` and switch on the
    /// node's systems (rivals, arena priming, cache spawns, boss).
    fn apply_expedition_node_setup(&mut self, node: &ExpeditionNode) {
        let progress = self.stats.expedition.clone();
        self.score = progress.carried_score;
        if progress.carried_lives > 0 {
            self.lives = progress.carried_lives;
        }
        self.player_level = progress.carried_player_level.max(1);
        self.xp = progress.carried_xp;
        self.xp_to_next_level = progress.carried_xp_to_next.max(1);
        self.in_game_upgrades.clone_from(&progress.carried_upgrades);
        self.restore_carried_length(progress.carried_length);
        self.expedition.food_at_start = self.food_eaten_session;
        self.expedition.contracts_at_start = self.contracts.completed;
        self.expedition.rival_downs_at_start =
            self.rivals.knockouts + self.rivals.deaths;

        if node.kind.fields_rivals() {
            // Field the pack immediately instead of waiting for the
            // usual food thresholds: Elite gets Vex+Moss, the boss
            // gate gets all three.
            let floor = if node.kind == ExpeditionNodeKind::Boss {
                crate::game::rivals::ENTRY_FOOD[2]
            } else {
                crate::game::rivals::ENTRY_FOOD[1]
            };
            self.rivals.prime_entries(floor);
            // The arena starts escalating almost immediately.
            self.arena.next_phase_food = 3;
        }
        if (node.kind == ExpeditionNodeKind::Cache
            || progress.has_relic(ExpeditionRelic::MerchantSeal))
            && let Some(cell) = self.expedition_free_cell(6)
        {
            self.merchant = Some(cell);
        }
        if node.kind == ExpeditionNodeKind::Cache {
            if let Some(cell) = self.expedition_free_cell(5) {
                self.bonus_food = Some((cell, self.sim_tick));
            }
            if let Some(cell) = self.expedition_free_cell(5) {
                self.power_up = Some(PowerUp {
                    p_type: PowerUpType::ScoreMultiplier,
                    location: cell,
                    activation_time: None,
                });
            }
        }
        if node.kind == ExpeditionNodeKind::Rest
            && let Some(cell) = self.expedition_free_cell(5)
        {
            self.bonus_food = Some((cell, self.sim_tick));
        }
        if node.kind == ExpeditionNodeKind::Boss {
            self.spawn_expedition_boss(&progress);
        }
    }

    /// Rebuild the snake at carried length, coiled from the center,
    /// clearing obstacles and relocating food that would overlap.
    fn restore_carried_length(&mut self, carried_length: usize) {
        let max_length = (usize::from(self.width) * usize::from(self.height) / 3).max(3);
        let target = carried_length.clamp(3, max_length);
        if target <= self.snake.body.len() {
            return;
        }
        let head = self.snake.head();
        let mut body: VecDeque<Point> = VecDeque::new();
        body.push_back(head);
        // Serpentine downward from the head: down, step left, up,
        // step left, down… always inside the border ring.
        let mut x = head.x;
        let mut y = head.y;
        let mut going_down = true;
        while body.len() < target {
            let next_y = if going_down { y + 1 } else { y - 1 };
            if next_y == 0 || next_y >= self.height - 1 {
                if x <= 1 {
                    break;
                }
                x -= 1;
                going_down = !going_down;
                if body.contains(&Point { x, y }) {
                    break;
                }
            } else {
                y = next_y;
            }
            body.push_back(Point { x, y });
        }
        self.snake.body = body;
        self.snake.rebuild_map();
        let body_cells: HashSet<Point> = self.snake.body.iter().copied().collect();
        self.obstacles.retain(|cell| !body_cells.contains(cell));
        if (body_cells.contains(&self.food) || self.obstacles.contains(&self.food))
            && let Some(cell) = self.expedition_free_cell(6)
        {
            self.food = cell;
        }
        self.anim.snap(&self.snake.body);
    }

    /// A deterministic fair cell: interior, unoccupied, at least
    /// `clearance` from the head, farthest-first scan so spawns
    /// never depend on `Game::rng` ordering.
    fn expedition_free_cell(&self, clearance: u16) -> Option<Point> {
        let head = self.snake.head();
        let mut best: Option<(u16, Point)> = None;
        for y in 1..self.height.saturating_sub(1) {
            for x in 1..self.width.saturating_sub(1) {
                let cell = Point { x, y };
                let distance = cell.x.abs_diff(head.x) + cell.y.abs_diff(head.y);
                if distance < clearance
                    || self.obstacles.contains(&cell)
                    || self.snake.body_map.contains_key(&cell)
                    || cell == self.food
                    || self.bonus_food.is_some_and(|(p, _)| p == cell)
                    || self.poison_food.is_some_and(|(p, _)| p == cell)
                    || self.merchant == Some(cell)
                    || self.power_up.as_ref().is_some_and(|pu| pu.location == cell)
                    || self.bosses.iter().any(|boss| boss.position == cell)
                {
                    continue;
                }
                if best.is_none_or(|(best_distance, _)| distance > best_distance) {
                    best = Some((distance, cell));
                }
            }
        }
        best.map(|(_, cell)| cell)
    }

    fn spawn_expedition_boss(&mut self, progress: &ExpeditionProgress) {
        let Some(cell) = self.expedition_free_cell(10) else {
            return;
        };
        let kinds = [
            BossType::Dragon,
            BossType::Kraken,
            BossType::Leviathan,
            BossType::Behemoth,
            BossType::VampireLord,
            BossType::TimeWeaver,
        ];
        let index = usize::try_from(progress.seed % kinds.len() as u64).unwrap_or(0);
        let health = 18 + progress.act * 4;
        self.bosses.push(Boss {
            position: cell,
            health,
            max_health: health,
            move_timer: 0,
            shoot_timer: 0,
            kind: kinds[index],
            state_timer: 0,
        });
        self.spawn_particles(
            f32::from(cell.x),
            f32::from(cell.y),
            30,
            crate::color::Color::Magenta,
            'B',
        );
    }

    /// Whether the current board's systems include contracts
    /// (Contract/Boss nodes, or Cache nodes under Scout Lens).
    #[must_use]
    pub fn expedition_fields_contracts(&self) -> bool {
        self.expedition.kind.is_some_and(|kind| {
            kind.fields_contracts()
                || (kind == ExpeditionNodeKind::Cache
                    && self.stats.expedition.has_relic(ExpeditionRelic::ScoutLens))
        })
    }

    /// Check the node objective after a tick; on clear, pay rewards,
    /// bank carried state, and return to the route map.
    pub fn update_expedition_objective(&mut self) {
        if !self.expedition.is_active()
            || !matches!(self.state, GameState::Playing | GameState::LevelUp)
        {
            return;
        }
        let progress_food = self
            .food_eaten_session
            .saturating_sub(self.expedition.food_at_start);
        if progress_food < self.expedition.food_goal {
            return;
        }
        let Some(node_id) = self.expedition.active_node else {
            return;
        };
        let map = self.stats.expedition.map();
        let Some(node) = map.node(node_id).cloned() else {
            self.expedition.clear();
            return;
        };

        // In-board bonuses: a cleared contract on a Contract node,
        // rivals downed on Elite/Boss nodes.
        let mut coins = self.stats.expedition.adjusted_coins(&node);
        let contracts_done = self
            .contracts
            .completed
            .saturating_sub(self.expedition.contracts_at_start);
        if node.kind == ExpeditionNodeKind::Contract && contracts_done > 0 {
            coins += coins / 2;
        }
        let rival_downs = (self.rivals.knockouts + self.rivals.deaths)
            .saturating_sub(self.expedition.rival_downs_at_start);
        if node.kind.fields_rivals() {
            coins += rival_downs * 20;
        }
        let xp = self.stats.expedition.adjusted_xp(&node);

        if node.kind == ExpeditionNodeKind::Rest {
            let heal = if self
                .stats
                .expedition
                .has_relic(ExpeditionRelic::ThickScales)
            {
                2
            } else {
                1
            };
            self.lives = self.lives.saturating_add(heal);
        }

        self.stats.coins = self.stats.coins.saturating_add(coins);
        self.gain_xp(xp);

        // Bank carried state before recording the clear.
        {
            let progress = &mut self.stats.expedition;
            progress.carried_score = self.score;
            progress.carried_lives = self.lives;
            progress.carried_length = self.snake.body.len();
            progress.carried_player_level = self.player_level;
            progress.carried_xp = self.xp;
            progress.carried_xp_to_next = self.xp_to_next_level;
            progress.carried_upgrades.clone_from(&self.in_game_upgrades);
        }
        let expedition_complete = self.stats.expedition.complete_node(&node, coins);
        self.expedition.clear();
        self.state = GameState::ExpeditionMap;
        if expedition_complete {
            self.emit_audio(crate::audio::AudioEvent::Victory);
        } else {
            self.emit_audio(crate::audio::AudioEvent::ExpeditionNode {
                depth: u32::from(node.depth),
            });
        }
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Expedition,
            format!(
                "{} cleared: +{coins} coins, +{xp} XP.{}",
                node.name,
                if expedition_complete {
                    " Expedition complete!"
                } else if node.kind.grants_relic() {
                    " Choose a relic."
                } else {
                    " Choose the next node."
                },
            ),
        );
        let head = self.snake.head();
        self.particles.contract_confetti(
            f32::from(head.x),
            f32::from(head.y),
            u32::from(node.depth) + 1,
        );
        self.save_stats();
    }

    /// Second Wind check, called from `handle_death` when the last
    /// life is gone. Returns true if the expedition survives.
    pub fn expedition_second_wind(&mut self) -> bool {
        if !self.expedition.is_active()
            || !self.stats.expedition.has_relic(ExpeditionRelic::SecondWind)
            || self.stats.expedition.second_wind_used
        {
            return false;
        }
        self.stats.expedition.second_wind_used = true;
        self.lives = 1;
        self.emit_audio(crate::audio::AudioEvent::ExpeditionRelic);
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Expedition,
            "Second Wind: the expedition refuses to fall. 1 life left.".to_string(),
        );
        self.save_stats();
        true
    }

    /// Record expedition failure on final death. No-op off-route.
    pub fn fail_expedition_if_active(&mut self) {
        if !self.expedition.is_active() {
            return;
        }
        let node_name = self.expedition.node_name.clone();
        self.stats.expedition.carried_score = self.score;
        self.stats.expedition.fail(&node_name);
        self.expedition.clear();
    }
}
