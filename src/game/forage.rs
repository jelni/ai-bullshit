//! Forage Engine: the board grows wild food, and food has a life
//! cycle — instead of one contested point on an otherwise static
//! floor.
//!
//! Playtest evidence (2026-12-27, headless autopilot): `SinglePlayer`
//! seed 1 ate 34 food in 1079 ticks with a longest food gap of 103
//! ticks, and food was worth 94 of 1062 points while pickups paid
//! 413; seed 4's rivals stole 108 food — the single food point is
//! sparse, contested, and a minor part of the score. Between biome
//! shifts the floor itself offers no routing decision at all: there
//! is exactly one place worth going, and everyone races for it.
//!
//! The Forage Engine fixes that vertically, for every supported mode
//! at once:
//!
//! * **Wild patches sprout across the board** (up to a cap scaled by
//!   board area) in three species — Berry (fast, balanced), Pepper
//!   (quick, stamina-rich, rots fast), Truffle (slow, golden jackpot).
//! * **Every patch lives a life**: Sprout -> Ripe -> Golden ->
//!   Rotten -> withered. Eating early is safe and small; waiting for
//!   Golden pays big, chains the combo, and refuels sprint stamina —
//!   but a rival may take it first, and waiting too long leaves a
//!   rotten trap that breaks your chain and singes your score.
//!   Timing a harvest against the rivals and the rot clock is the
//!   routing decision the floor was missing.
//! * **Rivals forage too.** A rival crossing a Ripe or Golden patch
//!   takes it and banks the points, so a golden patch near a rival
//!   is a race, not a savings account.
//! * **Always readable**: stage glyphs and colors on terminal, web,
//!   and screenshot; golden patches glow in the lighting pass; the
//!   HUD counts what is ripe/golden and when the next golden lands;
//!   narration calls goldens and rotten traps.
//!
//! Placement and species come from a private splitmix stream seeded
//! by the run seed (never `Game::rng`), so seeded runs and replays
//! stay seeded.

use std::collections::HashSet;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::snake::Point;

/// Ticks a Berry spends as a sprout before ripening.
pub const SPROUT_TICKS: u32 = 110;
/// Ticks a Berry stays ripe before turning golden.
pub const RIPE_TICKS: u32 = 300;
/// Ticks a Berry stays golden before rotting.
pub const GOLDEN_TICKS: u32 = 180;
/// Ticks a Berry stays rotten before withering away.
pub const ROTTEN_TICKS: u32 = 240;
/// Ticks between sprout attempts while below the patch cap.
pub const SPROUT_COOLDOWN_TICKS: u32 = 70;
/// Minimum Manhattan distance from the head for a fresh sprout, so a
/// patch is a destination, never a freebie underfoot.
pub const SPROUT_HEAD_CLEARANCE: u16 = 6;
/// Score singed by eating a rotten patch (plus the broken chain).
pub const ROTTEN_PENALTY: u32 = 6;
/// Extra points per consecutive golden harvest, capped.
pub const GOLDEN_STREAK_BONUS: u32 = 5;
/// Cap on the golden-streak bonus.
pub const GOLDEN_STREAK_BONUS_CAP: u32 = 25;

/// What is growing in a patch. Species bend the life cycle and the
/// payoff, so two patches at the same stage are not the same bet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ForageSpecies {
    /// Fast and balanced: the baseline life cycle.
    Berry,
    /// Quick to ripen, stamina-rich, rots almost as fast.
    Pepper,
    /// Slow to mature, but the golden harvest is a jackpot.
    Truffle,
}

impl ForageSpecies {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Berry => "BERRY",
            Self::Pepper => "PEPPER",
            Self::Truffle => "TRUFFLE",
        }
    }

    /// Stage durations as (sprout, ripe, golden, rotten) ticks.
    #[must_use]
    pub const fn stage_ticks(self) -> (u32, u32, u32, u32) {
        match self {
            Self::Berry => (SPROUT_TICKS, RIPE_TICKS, GOLDEN_TICKS, ROTTEN_TICKS),
            Self::Pepper => (70, 200, 120, 140),
            Self::Truffle => (220, 460, 240, 300),
        }
    }

    /// Points multiplier numerator over 10 (Berry = 1.0x).
    const fn points_tenths(self) -> u32 {
        match self {
            Self::Berry => 10,
            Self::Pepper => 8,
            Self::Truffle => 22,
        }
    }

    /// Sprint stamina refuelled by a ripe harvest (golden pays more).
    const fn stamina(self) -> f32 {
        match self {
            Self::Berry => 10.0,
            Self::Pepper => 22.0,
            Self::Truffle => 8.0,
        }
    }

    /// Stage color (r, g, b) for renderers; golden and rotten
    /// override the species tint so the clock reads at a glance.
    #[must_use]
    pub const fn color(self, stage: ForageStage) -> (u8, u8, u8) {
        match stage {
            ForageStage::Golden => (255, 205, 60),
            ForageStage::Rotten => (150, 130, 90),
            ForageStage::Sprout => (110, 190, 110),
            ForageStage::Ripe => match self {
                Self::Berry => (235, 80, 120),
                Self::Pepper => (255, 110, 50),
                Self::Truffle => (190, 150, 235),
            },
        }
    }
}

/// Where a patch is in its life.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum ForageStage {
    Sprout,
    Ripe,
    Golden,
    Rotten,
}

impl ForageStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sprout => "SPROUT",
            Self::Ripe => "RIPE",
            Self::Golden => "GOLDEN",
            Self::Rotten => "ROTTEN",
        }
    }

    /// Board glyph; shape carries the stage even without color.
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Sprout => '\u{2667}', // ♧
            Self::Ripe => '\u{25cf}',   // ●
            Self::Golden => '\u{2726}', // ✦
            Self::Rotten => '\u{2716}', // ✖
        }
    }

    /// 0..=3, for audio pitch.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Sprout => 0,
            Self::Ripe => 1,
            Self::Golden => 2,
            Self::Rotten => 3,
        }
    }
}

/// What eating a patch does to the combo chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForageCombo {
    /// Nothing (sprouts are a snack, not a link).
    None,
    /// Hold the window open without adding a link (ripe).
    Refresh,
    /// Add a link, like food (golden).
    Chain,
    /// Break the chain (rotten).
    Break,
}

/// One wild patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForagePatch {
    pub point: Point,
    pub species: ForageSpecies,
    /// Ticks since it sprouted.
    pub age_ticks: u32,
}

impl ForagePatch {
    /// Current life stage, from age and species timing.
    #[must_use]
    pub const fn stage(&self) -> ForageStage {
        let (sprout, ripe, golden, _) = self.species.stage_ticks();
        if self.age_ticks < sprout {
            ForageStage::Sprout
        } else if self.age_ticks < sprout + ripe {
            ForageStage::Ripe
        } else if self.age_ticks < sprout + ripe + golden {
            ForageStage::Golden
        } else {
            ForageStage::Rotten
        }
    }

    /// Ticks until this patch withers (0 when already past).
    #[must_use]
    pub const fn ticks_left(&self) -> u32 {
        let (sprout, ripe, golden, rotten) = self.species.stage_ticks();
        (sprout + ripe + golden + rotten).saturating_sub(self.age_ticks)
    }

    /// Ticks until golden, if it is still on its way there.
    #[must_use]
    pub const fn ticks_until_golden(&self) -> Option<u32> {
        let (sprout, ripe, _, _) = self.species.stage_ticks();
        let golden_at = sprout + ripe;
        if self.age_ticks < golden_at {
            Some(golden_at - self.age_ticks)
        } else {
            None
        }
    }

    /// Harvest payoff at the current stage: (points, stamina, combo).
    /// Rotten pays nothing here; the caller applies the penalty.
    #[must_use]
    pub fn payoff(&self) -> (u32, f32, ForageCombo) {
        let base = match self.stage() {
            ForageStage::Sprout => 2,
            ForageStage::Ripe => 8,
            ForageStage::Golden => 25,
            ForageStage::Rotten => 0,
        };
        let points = base * self.species.points_tenths() / 10;
        let stamina = match self.stage() {
            ForageStage::Sprout => self.species.stamina() * 0.4,
            ForageStage::Ripe => self.species.stamina(),
            ForageStage::Golden => self.species.stamina() * 1.8,
            ForageStage::Rotten => 0.0,
        };
        let combo = match self.stage() {
            ForageStage::Sprout => ForageCombo::None,
            ForageStage::Ripe => ForageCombo::Refresh,
            ForageStage::Golden => ForageCombo::Chain,
            ForageStage::Rotten => ForageCombo::Break,
        };
        (points, stamina, combo)
    }
}

/// Things the game layer must make visible/audible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForageEvent {
    /// A new patch sprouted.
    Sprouted { patch: ForagePatch },
    /// A patch turned golden: the harvest window is open.
    TurnedGolden { patch: ForagePatch },
    /// A patch rotted: the window closed, a trap remains.
    TurnedRotten { patch: ForagePatch },
    /// A rotten patch withered away unharvested.
    Withered { patch: ForagePatch },
}

/// Result of the player harvesting a patch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForageHarvest {
    pub patch: ForagePatch,
    pub stage: ForageStage,
    /// Points to award (0 when rotten; apply `ROTTEN_PENALTY`).
    pub points: u32,
    /// Sprint stamina to refuel.
    pub stamina: f32,
    pub combo: ForageCombo,
    /// Consecutive golden harvests including this one (0 unless golden).
    pub golden_streak: u32,
}

/// The whole forage state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ForageEngine {
    pub patches: Vec<ForagePatch>,
    /// Ticks until the next sprout attempt.
    pub spawn_cooldown: u32,
    /// True once the opening patches have been scattered.
    pub seeded: bool,
    /// Private splitmix stream; never `Game::rng`.
    rng_state: u64,
    pub sprouted: u32,
    pub eaten_sprout: u32,
    pub eaten_ripe: u32,
    pub eaten_golden: u32,
    pub eaten_rotten: u32,
    pub stolen: u32,
    pub withered: u32,
    pub points_total: u32,
    /// Current run of consecutive golden harvests.
    pub golden_streak: u32,
    pub best_golden_streak: u32,
}

impl Default for ForageEngine {
    fn default() -> Self {
        Self {
            patches: Vec::new(),
            spawn_cooldown: 0,
            seeded: false,
            rng_state: 0xF04A_6E5E_ED00_0001,
            sprouted: 0,
            eaten_sprout: 0,
            eaten_ripe: 0,
            eaten_golden: 0,
            eaten_rotten: 0,
            stolen: 0,
            withered: 0,
            points_total: 0,
            golden_streak: 0,
            best_golden_streak: 0,
        }
    }
}

impl ForageEngine {
    /// Modes where the floor is a shared arena (same set as biomes).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::BiomeDirector::mode_supported(mode)
    }

    /// Fresh run: reseed the private stream from the run seed.
    pub fn reset(&mut self, run_seed: u64) {
        *self = Self::default();
        self.rng_state =
            super::splitmix64(run_seed ^ 0xF04A_6E5E_ED5E_ED01).max(1);
    }

    /// Patch cap for a board: one patch per ~160 cells, 3..=8.
    #[must_use]
    pub const fn cap(width: u16, height: u16) -> usize {
        let area = width as usize * height as usize;
        let cap = area / 160;
        if cap < 3 {
            3
        } else if cap > 8 {
            8
        } else {
            cap
        }
    }

    const fn next_rand(&mut self) -> u64 {
        self.rng_state = super::splitmix64(self.rng_state);
        self.rng_state
    }

    const fn roll_species(&mut self) -> ForageSpecies {
        match self.next_rand() % 10 {
            0..=4 => ForageSpecies::Berry,
            5..=7 => ForageSpecies::Pepper,
            _ => ForageSpecies::Truffle,
        }
    }

    /// One free interior cell worth sprouting on, or `None` after
    /// bounded tries. Never on `occupied`, an existing patch, or
    /// within `SPROUT_HEAD_CLEARANCE` of the head.
    fn sprout_cell(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        head: Point,
        flora_at: Option<&dyn Fn(Point) -> u8>,
    ) -> Option<Point> {
        if width < 5 || height < 5 {
            return None;
        }
        // Patches grow where plants already are (see
        // `flora.rs`): the first valid cell in real growth
        // wins outright; bare ground is only a fallback.
        let mut fallback: Option<Point> = None;
        for _ in 0..48 {
            let x = 1 + u16::try_from(self.next_rand() % u64::from(width - 2))
                .unwrap_or(1);
            let y = 1 + u16::try_from(self.next_rand() % u64::from(height - 2))
                .unwrap_or(1);
            let point = Point { x, y };
            let clearance = x.abs_diff(head.x) + y.abs_diff(head.y);
            if clearance < SPROUT_HEAD_CLEARANCE
                || occupied.contains(&point)
                || self.patches.iter().any(|patch| patch.point == point)
            {
                continue;
            }
            match flora_at {
                Some(flora_at) if flora_at(point) >= 4 => {
                    return Some(point);
                },
                Some(_) => {
                    if fallback.is_none() {
                        fallback = Some(point);
                    }
                },
                None => return Some(point),
            }
        }
        fallback
    }

    fn sprout(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        head: Point,
        age_ticks: u32,
        flora_at: Option<&dyn Fn(Point) -> u8>,
    ) -> Option<ForagePatch> {
        let point =
            self.sprout_cell(width, height, occupied, head, flora_at)?;
        let patch = ForagePatch {
            point,
            species: self.roll_species(),
            age_ticks,
        };
        self.patches.push(patch);
        self.sprouted = self.sprouted.saturating_add(1);
        Some(patch)
    }

    /// Advance one tick: age patches, report stage turns and
    /// withering, scatter the opening patches on the first tick
    /// (staggered ages, so the board is alive immediately), and
    /// sprout replacements under the cap.
    pub fn tick(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        head: Point,
    ) -> Vec<ForageEvent> {
        self.tick_with_flora(width, height, occupied, head, None)
    }

    /// As `tick`, plus `flora_at` returning the vegetation
    /// density at a cell: sprouts favour real growth, so
    /// patches finally grow where plants already are.
    pub fn tick_with_flora(
        &mut self,
        width: u16,
        height: u16,
        occupied: &HashSet<Point>,
        head: Point,
        flora_at: Option<&dyn Fn(Point) -> u8>,
    ) -> Vec<ForageEvent> {
        let mut events = Vec::new();
        if !self.seeded {
            self.seeded = true;
            let cap = Self::cap(width, height);
            for i in 0..cap {
                // Stagger: one ripe soon, one mid-ripe, rest sprouts.
                let age = match i {
                    0 => SPROUT_TICKS + RIPE_TICKS - 90,
                    1 => SPROUT_TICKS + 60,
                    _ => u32::try_from(i).unwrap_or(0) * 23 % SPROUT_TICKS,
                };
                if let Some(patch) =
                    self.sprout(
                        width, height, occupied, head, age, flora_at,
                    )
                {
                    events.push(ForageEvent::Sprouted { patch });
                }
            }
            self.spawn_cooldown = SPROUT_COOLDOWN_TICKS;
            return events;
        }

        let mut kept = Vec::with_capacity(self.patches.len());
        for mut patch in self.patches.drain(..) {
            let before = patch.stage();
            patch.age_ticks = patch.age_ticks.saturating_add(1);
            if patch.ticks_left() == 0 {
                self.withered = self.withered.saturating_add(1);
                events.push(ForageEvent::Withered { patch });
                continue;
            }
            match (before, patch.stage()) {
                (ForageStage::Ripe, ForageStage::Golden) => {
                    events.push(ForageEvent::TurnedGolden { patch });
                }
                (ForageStage::Golden, ForageStage::Rotten) => {
                    events.push(ForageEvent::TurnedRotten { patch });
                }
                _ => {}
            }
            kept.push(patch);
        }
        self.patches = kept;

        self.spawn_cooldown = self.spawn_cooldown.saturating_sub(1);
        if self.spawn_cooldown == 0 {
            self.spawn_cooldown = SPROUT_COOLDOWN_TICKS;
            if self.patches.len() < Self::cap(width, height)
                && let Some(patch) = self.sprout(
                    width, height, occupied, head, 0, flora_at,
                )
            {
                events.push(ForageEvent::Sprouted { patch });
            }
        }
        events
    }

    /// The player harvested whatever patch is under `head`, if any.
    /// Bookkeeping (counters, streak, points) is done here; the
    /// caller awards score/stamina/combo from the harvest.
    pub fn harvest_at(&mut self, head: Point) -> Option<ForageHarvest> {
        let index = self.patches.iter().position(|patch| patch.point == head)?;
        let patch = self.patches.remove(index);
        let stage = patch.stage();
        let (mut points, stamina, combo) = patch.payoff();
        match stage {
            ForageStage::Sprout => {
                self.eaten_sprout = self.eaten_sprout.saturating_add(1);
            }
            ForageStage::Ripe => {
                self.eaten_ripe = self.eaten_ripe.saturating_add(1);
            }
            ForageStage::Golden => {
                self.eaten_golden = self.eaten_golden.saturating_add(1);
                self.golden_streak = self.golden_streak.saturating_add(1);
                self.best_golden_streak =
                    self.best_golden_streak.max(self.golden_streak);
                let bonus = (self.golden_streak.saturating_sub(1)
                    * GOLDEN_STREAK_BONUS)
                    .min(GOLDEN_STREAK_BONUS_CAP);
                points = points.saturating_add(bonus);
            }
            ForageStage::Rotten => {
                self.eaten_rotten = self.eaten_rotten.saturating_add(1);
                self.golden_streak = 0;
            }
        }
        self.points_total = self.points_total.saturating_add(points);
        Some(ForageHarvest {
            patch,
            stage,
            points,
            stamina,
            combo,
            golden_streak: if stage == ForageStage::Golden {
                self.golden_streak
            } else {
                0
            },
        })
    }

    /// A rival crossing a Ripe or Golden patch takes it. Returns the
    /// stolen patch and the points the rival banks. Sprouts are
    /// beneath them and rotten patches are traps they avoid.
    pub fn rival_steal_at(&mut self, head: Point) -> Option<(ForagePatch, u32)> {
        let index = self.patches.iter().position(|patch| {
            patch.point == head
                && matches!(patch.stage(), ForageStage::Ripe | ForageStage::Golden)
        })?;
        let patch = self.patches.remove(index);
        let (points, _, _) = patch.payoff();
        self.stolen = self.stolen.saturating_add(1);
        if patch.stage() == ForageStage::Golden {
            // Losing a golden to a rival ends the harvest streak:
            // the streak is about timing, and you were out-timed.
            self.golden_streak = 0;
        }
        Some((patch, points))
    }

    /// Patches currently at `stage`.
    #[must_use]
    pub fn count(&self, stage: ForageStage) -> usize {
        self.patches
            .iter()
            .filter(|patch| patch.stage() == stage)
            .count()
    }

    /// Ticks until the next patch turns golden, if any is coming.
    #[must_use]
    pub fn next_golden_in(&self) -> Option<u32> {
        self.patches
            .iter()
            .filter_map(ForagePatch::ticks_until_golden)
            .min()
    }

    /// HUD fragment, e.g. `🌿 ripe×2 ✦×1 · next ✦ 42t`. Empty when
    /// nothing is growing.
    #[must_use]
    pub fn hud_label(&self) -> String {
        if self.patches.is_empty() {
            return String::new();
        }
        let mut label = format!("\u{1f33f} ripe\u{d7}{}", self.count(ForageStage::Ripe));
        let golden = self.count(ForageStage::Golden);
        if golden > 0 {
            let _ = write!(label, " \u{2726}\u{d7}{golden}");
        }
        let rotten = self.count(ForageStage::Rotten);
        if rotten > 0 {
            let _ = write!(label, " \u{2716}\u{d7}{rotten}");
        }
        if golden == 0
            && let Some(ticks) = self.next_golden_in()
        {
            let _ = write!(label, " \u{b7} next \u{2726} {ticks}t");
        }
        label
    }

    /// Game-over summary lines. Empty when nothing was ever foraged.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        let eaten = self.eaten_sprout
            + self.eaten_ripe
            + self.eaten_golden
            + self.eaten_rotten;
        if eaten == 0 && self.stolen == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Forage: {eaten} harvested ({} golden, best streak {}) for {} pts",
            self.eaten_golden, self.best_golden_streak, self.points_total
        )];
        if self.stolen > 0 || self.eaten_rotten > 0 {
            lines.push(format!(
                "Rivals took {} patch(es); {} rotten trap(s) sprung",
                self.stolen, self.eaten_rotten
            ));
        }
        lines
    }
}
