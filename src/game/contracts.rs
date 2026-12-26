//! Run Contracts: a rotating objective with a deadline, all run long.
//!
//! Playtest evidence (2026-12-26, headless autopilot, 4000 ticks x
//! 2 seeds x 4 modes) showed long runs with nothing to chase moment to
//! moment: the ghost gives you a pace, the arena gives you walls, but
//! between foods the only goal is "more food", banked offers pile up
//! unopened (6-10 per run), and 50-66% of score arrives passively from
//! pickups. A run had escalation and rivalry, but no *directed* play.
//!
//! Contracts fix that vertically, for every supported mode at once.
//! Shortly after a run starts (and 30 ticks after each resolution) the
//! director issues exactly one contract with a visible target, a tick
//! deadline, and a reward: feast on N food, build an N-chain, reach a
//! golden beacon placed across the board, survive N ticks deathless,
//! grow to a length, or live through the next arena shift. The HUD
//! always shows the contract, its progress, and the ticks left, so the
//! player is always routing *for* something. Completing one pays coins
//! (streak-multiplied), a modest score bonus booked into the run
//! director's ledger, and XP; failing one only breaks the streak.
//! Targets and rewards scale with the number of contracts already
//! resolved this run, so late-run contracts ask more and pay more.
//!
//! The director is a pure observer: `Game` feeds it a snapshot each
//! tick and applies the rewards of the outcome it returns. Beacon
//! placement (which needs the board) also lives in `Game`; the
//! director only remembers the cell so renderers can draw it and the
//! snapshot can test arrival.

use serde::{Deserialize, Serialize};

use super::GameMode;
use crate::snake::Point;

/// Ticks between a contract resolving and the next one being issued,
/// so resolutions get a beat to land (popup, sound) before the next ask.
pub const ISSUE_COOLDOWN_TICKS: u32 = 30;
/// Minimum Manhattan distance from the head for a contract beacon:
/// reaching it must be a routing decision, not a step sideways.
pub const BEACON_MIN_DISTANCE: u16 = 10;

/// The kinds of ask a contract can make.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContractKind {
    /// Eat `target` food before the deadline.
    Feast,
    /// Reach a combo chain of `target`.
    Chain,
    /// Reach the golden beacon cell before it expires.
    Beacon,
    /// Survive `target` ticks without dying.
    Endurance,
    /// Grow the snake to `target` segments.
    Length,
    /// Live through `target` living-arena shifts.
    Arena,
}

impl ContractKind {
    pub const ALL: [Self; 6] = [
        Self::Feast,
        Self::Chain,
        Self::Beacon,
        Self::Endurance,
        Self::Length,
        Self::Arena,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Feast => "Feast",
            Self::Chain => "Chain",
            Self::Beacon => "Beacon",
            Self::Endurance => "Endurance",
            Self::Length => "Length",
            Self::Arena => "Arena",
        }
    }
}

/// One live contract.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Contract {
    pub kind: ContractKind,
    /// Goal value in the kind's own units (food, chain, ticks, …).
    pub target: u32,
    /// Progress in the same units, updated every tick.
    pub progress: u32,
    /// Ticks allowed from issue to resolution.
    pub deadline_ticks: u32,
    /// Ticks elapsed since issue.
    pub elapsed_ticks: u32,
    /// Snapshot values at issue time, so progress is run-relative.
    pub start_food: u32,
    pub start_phase: u32,
    pub start_deaths: u32,
    /// Best chain seen since issue (Chain contracts).
    pub best_chain: u32,
    /// The cell to reach (Beacon contracts only).
    pub beacon: Option<Point>,
    pub reward_coins: u32,
    pub reward_score: u32,
    pub reward_xp: u32,
}

impl Contract {
    #[must_use]
    pub const fn ticks_left(&self) -> u32 {
        self.deadline_ticks.saturating_sub(self.elapsed_ticks)
    }

    /// 0.0..=1.0 completion, for HUD bars and renderers.
    #[must_use]
    pub fn fraction(&self) -> f32 {
        if self.target == 0 {
            return 1.0;
        }
        #[expect(clippy::cast_precision_loss, reason = "contract-sized counts")]
        let frac = self.progress as f32 / self.target as f32;
        frac.clamp(0.0, 1.0)
    }
}

/// What the director needs to know about the run each tick.
#[derive(Clone, Copy, Debug)]
pub struct ContractSnapshot {
    pub food: u32,
    pub chain: u32,
    pub length: u32,
    pub arena_phase: u32,
    pub deaths: u32,
    pub head: Point,
}

/// A contract resolved this tick; `Game` applies the rewards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContractOutcome {
    Completed {
        kind: ContractKind,
        coins: u32,
        score: u32,
        xp: u32,
        /// Consecutive completions including this one.
        streak: u32,
    },
    Failed {
        kind: ContractKind,
    },
}

/// Per-run contract state. Owned by `Game`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContractDirector {
    pub active: Option<Contract>,
    pub completed: u32,
    pub failed: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub coins_earned: u32,
    pub score_earned: u32,
    /// Kind of the most recently issued contract (never repeated back
    /// to back, so the ask keeps changing shape).
    pub last_kind: Option<ContractKind>,
    /// Ticks until the next contract may be issued.
    pub cooldown_ticks: u32,
    /// Director-owned xorshift state. Contracts deliberately never
    /// draw from `Game::rng`: consuming the game's stream would shift
    /// every seeded spawn downstream (mode fairness tests caught
    /// exactly that), so kind choice and beacon placement run on this
    /// private stream, mixed with the run snapshot at issue time.
    #[serde(default = "default_rng_state")]
    pub rng_state: u64,
}

const fn default_rng_state() -> u64 {
    0x9E37_79B9_7F4A_7C15
}

impl Default for ContractDirector {
    fn default() -> Self {
        Self {
            active: None,
            completed: 0,
            failed: 0,
            streak: 0,
            best_streak: 0,
            coins_earned: 0,
            score_earned: 0,
            last_kind: None,
            cooldown_ticks: 0,
            rng_state: default_rng_state(),
        }
    }
}

impl ContractDirector {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Contracts share the arena's supported-mode list: authored,
    /// shared, or endless boards keep their own structure.
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Escalation tier: contracts resolved so far this run.
    #[must_use]
    pub const fn tier(&self) -> u32 {
        self.completed + self.failed
    }

    /// Advance the private xorshift stream; returns a value in
    /// `0..bound`. Used for kind choice and beacon placement.
    pub const fn next_below(&mut self, bound: u64) -> u64 {
        let mut x = if self.rng_state == 0 {
            default_rng_state()
        } else {
            self.rng_state
        };
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        if bound == 0 { 0 } else { x % bound }
    }

    /// Pick the next kind: random on the private stream, never the
    /// same twice in a row, and no Arena contracts where the arena
    /// does not run.
    pub fn choose_kind(&mut self, arena_supported: bool) -> ContractKind {
        let pool: Vec<ContractKind> = ContractKind::ALL
            .into_iter()
            .filter(|kind| arena_supported || *kind != ContractKind::Arena)
            .filter(|kind| Some(*kind) != self.last_kind)
            .collect();
        let index = usize::try_from(self.next_below(pool.len() as u64)).unwrap_or(0);
        pool[index]
    }

    /// Issue a contract of `kind` against the current snapshot.
    /// `beacon` must be set for Beacon contracts (placed by `Game`,
    /// which owns the board); the deadline then scales with distance.
    pub fn issue(
        &mut self,
        kind: ContractKind,
        snapshot: ContractSnapshot,
        beacon: Option<Point>,
    ) {
        // Mix the run snapshot into the private stream so different
        // runs (and different moments) draw different contracts.
        self.rng_state ^= u64::from(snapshot.food).wrapping_mul(0xBF58_476D_1CE4_E5B9)
            ^ u64::from(snapshot.length).wrapping_mul(0x94D0_49BB_1331_11EB)
            ^ u64::from(snapshot.head.x) << 32
            ^ u64::from(snapshot.head.y);
        let tier = self.tier();
        let (target, deadline_ticks) = match kind {
            ContractKind::Feast => {
                let target = (5 + tier / 2).min(12);
                (target, target * 90)
            }
            ContractKind::Chain => ((4 + tier / 2).min(10), 600),
            ContractKind::Beacon => {
                let distance = beacon.map_or(20, |cell| {
                    u32::from(cell.x.abs_diff(snapshot.head.x))
                        + u32::from(cell.y.abs_diff(snapshot.head.y))
                });
                (1, distance * 4 + 120)
            }
            ContractKind::Endurance => {
                let target = 300 + tier * 40;
                (target, target)
            }
            ContractKind::Length => (snapshot.length + 5 + tier / 2, 900),
            ContractKind::Arena => (1, 1_200),
        };
        // Rewards stay modest: playtest showed multiplicative streak
        // coins flooding the economy (2,640 coins in one run), so the
        // streak adds a flat bonus instead of multiplying the base.
        let streak_bonus = self.streak.min(4) * 10;
        self.active = Some(Contract {
            kind,
            target,
            progress: match kind {
                ContractKind::Length => snapshot.length,
                _ => 0,
            },
            deadline_ticks,
            elapsed_ticks: 0,
            start_food: snapshot.food,
            start_phase: snapshot.arena_phase,
            start_deaths: snapshot.deaths,
            best_chain: snapshot.chain,
            beacon: if kind == ContractKind::Beacon {
                beacon
            } else {
                None
            },
            reward_coins: 15 + tier * 5 + streak_bonus,
            reward_score: (15 + tier * 5).min(50),
            reward_xp: 5 + tier,
        });
        self.last_kind = Some(kind);
        self.cooldown_ticks = 0;
    }

    /// Advance one tick. Returns the outcome if the active contract
    /// resolved (completed or failed) on this tick.
    pub fn observe(&mut self, snapshot: ContractSnapshot) -> Option<ContractOutcome> {
        if self.active.is_none() {
            self.cooldown_ticks = self.cooldown_ticks.saturating_sub(1);
            return None;
        }
        let contract = self.active.as_mut()?;
        contract.elapsed_ticks += 1;
        contract.best_chain = contract.best_chain.max(snapshot.chain);
        contract.progress = match contract.kind {
            ContractKind::Feast => snapshot.food.saturating_sub(contract.start_food),
            ContractKind::Chain => contract.best_chain,
            ContractKind::Beacon => u32::from(contract.beacon == Some(snapshot.head)),
            ContractKind::Endurance => contract.elapsed_ticks,
            ContractKind::Length => snapshot.length,
            ContractKind::Arena => snapshot.arena_phase.saturating_sub(contract.start_phase),
        };
        // Dying fails an Endurance contract on the spot, even if the
        // tick count would have completed it.
        let died = snapshot.deaths > contract.start_deaths;
        let done = contract.progress >= contract.target
            && !(contract.kind == ContractKind::Endurance && died);
        let expired = contract.elapsed_ticks >= contract.deadline_ticks
            || (contract.kind == ContractKind::Endurance && died);
        if !done && !expired {
            return None;
        }
        let contract = self.active.take()?;
        self.cooldown_ticks = ISSUE_COOLDOWN_TICKS;
        if done {
            self.completed += 1;
            self.streak += 1;
            self.best_streak = self.best_streak.max(self.streak);
            self.coins_earned = self.coins_earned.saturating_add(contract.reward_coins);
            self.score_earned = self.score_earned.saturating_add(contract.reward_score);
            Some(ContractOutcome::Completed {
                kind: contract.kind,
                coins: contract.reward_coins,
                score: contract.reward_score,
                xp: contract.reward_xp,
                streak: self.streak,
            })
        } else {
            self.failed += 1;
            self.streak = 0;
            Some(ContractOutcome::Failed {
                kind: contract.kind,
            })
        }
    }

    /// The beacon cell to draw, if a Beacon contract is live.
    #[must_use]
    pub fn beacon(&self) -> Option<Point> {
        self.active.as_ref().and_then(|contract| contract.beacon)
    }

    /// HUD fragment, e.g. `Contract Feast 3/5 (212t)` or, for a
    /// beacon, `Contract Beacon 14 away (96t)`.
    #[must_use]
    pub fn hud_label(&self, head: Point) -> Option<String> {
        let contract = self.active.as_ref()?;
        let left = contract.ticks_left();
        Some(match contract.kind {
            ContractKind::Beacon => {
                let distance = contract.beacon.map_or(0, |cell| {
                    cell.x.abs_diff(head.x) + cell.y.abs_diff(head.y)
                });
                format!("Contract Beacon {distance} away ({left}t)")
            }
            ContractKind::Endurance => format!(
                "Contract Endurance {}/{}t deathless ({left}t)",
                contract.progress, contract.target
            ),
            kind => format!(
                "Contract {} {}/{} ({left}t)",
                kind.name(),
                contract.progress,
                contract.target
            ),
        })
    }

    /// Game-over report lines; empty if no contract ever resolved.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.completed == 0 && self.failed == 0 {
            return Vec::new();
        }
        vec![format!(
            "Contracts: {} done, {} failed, best streak {}, +{} coins",
            self.completed, self.failed, self.best_streak, self.coins_earned
        )]
    }
}
