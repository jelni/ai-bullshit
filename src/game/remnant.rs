//! Remnant Engine: death leaves a legacy on the board instead of
//! erasing you.
//!
//! Playtest evidence (2026-12-27, headless autopilot): `SinglePlayer`
//! seed 1 died 3 times in 1459 ticks and seed 2 died 4 times in 178
//! ticks; both graded D. Every death was pure loss — the body you had
//! spent hundreds of ticks growing vanished, the combo chain broke,
//! respawn restarted at length 3 in the middle of the board, and the
//! only feedback was a generic "You Died!". There was no comeback
//! loop, no reason to route anywhere after respawning, and nothing on
//! the floor remembered you had ever been long.
//!
//! The Remnant Engine fixes that vertically, for every supported mode
//! at once:
//!
//! * **Your body becomes shards.** When a life is actually lost, the
//!   dead snake's segments crystallise where they fell: a Heart shard
//!   at the head, Soul shards along the body, an Echo at the tail —
//!   plus a grave marker (†) that stays for the rest of the run.
//! * **Reclaim yourself before you fade.** Shards age Fresh ->
//!   Fading -> Ghost -> dissolved over [`REMNANT_LIFETIME_TICKS`],
//!   paying less the longer you wait. Crossing a shard reclaims its
//!   points, regrows a segment of the length death took, refuels
//!   sprint stamina, and chains the combo; the Heart also restores
//!   the combo chain death broke. A short grace period after death
//!   keeps respawn overlap from collecting shards for free.
//! * **Legacy is a race.** Reclaiming the Heart plus half of a
//!   death's shards before they dissolve completes the Legacy: a
//!   bonus, a heart fragment (two fragments mend into +1 life), and a
//!   legacy streak. Rivals cross shards too and bank them, and a
//!   rival taking your Heart ends the legacy on the spot — so the
//!   route back to your own corpse is contested, not a formality.
//! * **Always readable**: kind glyphs and fade colors on terminal,
//!   web, and screenshot; fresh shards glow in the lighting pass;
//!   the HUD counts live shards and the ticks until they dissolve;
//!   narration calls the death legacy, the ghost warning, and the
//!   reclaim. The autopilot routes for its own Heart first, the way
//!   a player would.
//!
//! Everything is derived from the dead body itself (no RNG stream),
//! so seeded runs and replays stay seeded.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::snake::Point;

/// Minimum body length for a death to leave shards (shorter deaths
/// leave only a grave, so early scripted deaths stay clean).
pub const REMNANT_MIN_BODY: usize = 6;
/// Most shards one death can leave, however long the snake was.
pub const REMNANT_MAX_SHARDS: usize = 18;
/// Ticks after death before shards can be reclaimed or stolen, so
/// respawning on top of your old body is not a free collection.
pub const REMNANT_GRACE_TICKS: u32 = 25;
/// Ticks a shard stays Fresh (full value).
pub const REMNANT_FRESH_TICKS: u32 = 240;
/// Ticks a shard then stays Fading (60% value).
pub const REMNANT_FADING_TICKS: u32 = 240;
/// Ticks a shard then stays Ghost (30% value) before dissolving.
pub const REMNANT_GHOST_TICKS: u32 = 240;
/// Total shard lifetime: Fresh + Fading + Ghost.
pub const REMNANT_LIFETIME_TICKS: u32 =
    REMNANT_FRESH_TICKS + REMNANT_FADING_TICKS + REMNANT_GHOST_TICKS;
/// Heart fragments that mend into one extra life.
pub const FRAGMENTS_PER_LIFE: u32 = 2;
/// Lives cap for fragment-mended lives.
pub const REMNANT_MAX_LIVES: u32 = 5;
/// Graves kept on the board at once (oldest crumble first).
pub const REMNANT_MAX_GRAVES: usize = 12;

/// What a shard was in life. Position in the dead body decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemnantKind {
    /// The head: the big reclaim, restores the broken combo chain,
    /// and the shard the Legacy cannot complete without.
    Heart,
    /// Body segments: steady points and regrown length.
    Soul,
    /// The tail: small, but it is still you.
    Echo,
}

impl RemnantKind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Heart => "HEART",
            Self::Soul => "SOUL",
            Self::Echo => "ECHO",
        }
    }

    /// Board glyph; shape carries the kind even without color.
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Heart => '\u{2665}', // ♥
            Self::Soul => '\u{2726}',  // ✦
            Self::Echo => '\u{00b7}',  // ·
        }
    }

    /// 0..=2, for audio pitch (heart lowest and warmest).
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Heart => 0,
            Self::Soul => 1,
            Self::Echo => 2,
        }
    }

    /// Segments regrown by reclaiming this shard.
    #[must_use]
    pub const fn growth(self) -> usize {
        match self {
            Self::Heart => 2,
            Self::Soul | Self::Echo => 1,
        }
    }

    /// Sprint stamina refuelled by reclaiming this shard.
    #[must_use]
    pub const fn stamina(self) -> f32 {
        match self {
            Self::Heart => 40.0,
            Self::Soul => 14.0,
            Self::Echo => 7.0,
        }
    }

    /// Base points before the fade multiplier, scaled by how long
    /// the dead snake was: a longer life leaves a richer legacy.
    #[must_use]
    pub const fn base_points(self, body_len: u32) -> u32 {
        match self {
            Self::Heart => 40 + body_len,
            Self::Soul => 8 + body_len / 2,
            Self::Echo => 4 + body_len / 4,
        }
    }

    /// Kind color (r, g, b) at a fade stage; ghosting drains the
    /// color toward pale blue-grey so the clock reads at a glance.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "faded channels max out at 241, inside u8"
    )]
    pub const fn color(self, fade: RemnantFade) -> (u8, u8, u8) {
        let (r, g, b) = match self {
            Self::Heart => (255, 90, 120),
            Self::Soul => (170, 140, 255),
            Self::Echo => (120, 200, 235),
        };
        match fade {
            RemnantFade::Fresh => (r, g, b),
            RemnantFade::Fading => (
                (r as u16 * 3 / 4 + 40) as u8,
                (g as u16 * 3 / 4 + 40) as u8,
                (b as u16 * 3 / 4 + 50) as u8,
            ),
            RemnantFade::Ghost => (150, 165, 190),
        }
    }
}

/// How far a shard has faded.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum RemnantFade {
    Fresh,
    Fading,
    Ghost,
}

impl RemnantFade {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Fresh => "FRESH",
            Self::Fading => "FADING",
            Self::Ghost => "GHOST",
        }
    }

    /// Value multiplier numerator over 10.
    #[must_use]
    pub const fn value_tenths(self) -> u32 {
        match self {
            Self::Fresh => 10,
            Self::Fading => 6,
            Self::Ghost => 3,
        }
    }
}

/// One crystallised segment of a dead snake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemnantShard {
    pub point: Point,
    pub kind: RemnantKind,
    /// Which death left this shard (batch bookkeeping for Legacy).
    pub batch: u32,
    /// Length of the snake that died, for value scaling.
    pub body_len: u32,
    /// Ticks since the death.
    pub age_ticks: u32,
}

impl RemnantShard {
    #[must_use]
    pub const fn fade(&self) -> RemnantFade {
        if self.age_ticks < REMNANT_FRESH_TICKS {
            RemnantFade::Fresh
        } else if self.age_ticks < REMNANT_FRESH_TICKS + REMNANT_FADING_TICKS {
            RemnantFade::Fading
        } else {
            RemnantFade::Ghost
        }
    }

    /// Ticks until this shard dissolves (0 when already past).
    #[must_use]
    pub const fn ticks_left(&self) -> u32 {
        REMNANT_LIFETIME_TICKS.saturating_sub(self.age_ticks)
    }

    /// Past the post-death grace period, so it can change hands.
    #[must_use]
    pub const fn collectible(&self) -> bool {
        self.age_ticks >= REMNANT_GRACE_TICKS
    }

    /// Points for reclaiming (or stealing) it right now.
    #[must_use]
    pub const fn points(&self) -> u32 {
        self.kind.base_points(self.body_len) * self.fade().value_tenths() / 10
    }
}

/// A grave where a death happened. Graves outlive their shards:
/// visiting one (once) pays a little stamina and an epitaph.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemnantGrave {
    pub point: Point,
    /// Length of the snake that died here.
    pub body_len: u32,
    /// What killed it, for the epitaph.
    pub cause: String,
    /// Whether the visit bonus has been claimed.
    pub visited: bool,
}

/// Things the game layer must make visible/audible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemnantEvent {
    /// A batch of shards turned Ghost: last chance warning.
    TurnedGhost { batch: u32, shards: usize },
    /// Shards dissolved unreclaimed.
    Dissolved { batch: u32, shards: usize },
}

/// Result of the player reclaiming a shard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemnantReclaim {
    pub shard: RemnantShard,
    /// Points to award.
    pub points: u32,
    /// Sprint stamina to refuel.
    pub stamina: f32,
    /// Segments to regrow.
    pub growth: usize,
    /// Combo chain to restore (Heart only, capped); 0 = none.
    pub restore_chain: u32,
    /// True when this reclaim completed the death's Legacy.
    pub legacy_complete: bool,
    /// Legacy bonus points (only when `legacy_complete`).
    pub legacy_bonus: u32,
    /// True when a heart fragment mended into an extra life.
    pub life_mended: bool,
}

/// The whole remnant state for one run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RemnantEngine {
    pub shards: Vec<RemnantShard>,
    pub graves: Vec<RemnantGrave>,
    /// Next death batch id.
    pub next_batch: u32,
    /// Shards the current (latest) death left.
    pub batch_total: u32,
    /// Of those, how many the player has reclaimed.
    pub batch_reclaimed: u32,
    /// Whether the latest death's Heart is back.
    pub batch_heart: bool,
    /// Whether the latest Legacy already completed (no double pay).
    pub batch_legacy_done: bool,
    /// Combo chain the latest death broke, restored by its Heart.
    pub lost_chain: u32,
    /// Heart fragments banked toward an extra life.
    pub fragments: u32,
    pub deaths_remembered: u32,
    pub shards_left: u32,
    pub reclaimed: u32,
    pub hearts_reclaimed: u32,
    pub stolen: u32,
    pub hearts_stolen: u32,
    pub dissolved: u32,
    pub legacies: u32,
    pub legacy_streak: u32,
    pub best_legacy_streak: u32,
    pub points_total: u32,
    pub graves_visited: u32,
}

impl RemnantEngine {
    /// Modes where the floor is a shared arena (same set as biomes).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::BiomeDirector::mode_supported(mode)
    }

    /// Fresh run.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// A life was lost: crystallise `body` (head first) into shards
    /// and raise a grave at the head. Returns how many shards were
    /// left (0 for a body too short to remember). Any shards from an
    /// earlier death keep fading alongside the new batch.
    pub fn on_death(&mut self, body: &[Point], cause: &str, lost_chain: u32) -> usize {
        self.deaths_remembered = self.deaths_remembered.saturating_add(1);
        let body_len = u32::try_from(body.len()).unwrap_or(u32::MAX);
        if let Some(head) = body.first() {
            self.graves.push(RemnantGrave {
                point: *head,
                body_len,
                cause: cause.to_string(),
                visited: false,
            });
            if self.graves.len() > REMNANT_MAX_GRAVES {
                self.graves.remove(0);
            }
        }
        if body.len() < REMNANT_MIN_BODY {
            return 0;
        }
        // A new death supersedes the old Legacy chase: an unfinished
        // legacy streak breaks, the old shards merely fade.
        if self.batch_total > 0 && !self.batch_legacy_done {
            self.legacy_streak = 0;
        }
        self.next_batch = self.next_batch.saturating_add(1);
        let batch = self.next_batch;
        self.lost_chain = lost_chain;
        self.batch_reclaimed = 0;
        self.batch_heart = false;
        self.batch_legacy_done = false;

        // Sample the body evenly under the shard cap, always keeping
        // the head (Heart) and the tail (Echo).
        let stride = body.len().div_ceil(REMNANT_MAX_SHARDS).max(1);
        let mut indices: Vec<usize> = (0..body.len()).step_by(stride).collect();
        if indices.last() != Some(&(body.len() - 1)) {
            indices.push(body.len() - 1);
        }
        let mut left = 0_usize;
        for index in indices {
            let point = body[index];
            if self.shards.iter().any(|shard| shard.point == point) {
                continue;
            }
            let kind = if index == 0 {
                RemnantKind::Heart
            } else if index == body.len() - 1 {
                RemnantKind::Echo
            } else {
                RemnantKind::Soul
            };
            self.shards.push(RemnantShard {
                point,
                kind,
                batch,
                body_len,
                age_ticks: 0,
            });
            left += 1;
        }
        self.batch_total = u32::try_from(left).unwrap_or(u32::MAX);
        self.shards_left = self.shards_left.saturating_add(self.batch_total);
        left
    }

    /// Digestion spill (see `digestion.rs`): undigested meals
    /// crystallise as extra Soul shards of the latest death
    /// batch where their segments fell. Only when a batch
    /// exists (the body was long enough to leave a legacy);
    /// returns how many shards were actually left.
    pub fn add_spill_shards(&mut self, points: &[Point]) -> usize {
        if self.batch_total == 0 || self.next_batch == 0 {
            return 0;
        }
        let body_len = self
            .shards
            .iter()
            .filter(|shard| shard.batch == self.next_batch)
            .map(|shard| shard.body_len)
            .max()
            .unwrap_or(0);
        let mut left = 0_usize;
        for point in points {
            if self.shards.iter().any(|shard| shard.point == *point) {
                continue;
            }
            self.shards.push(RemnantShard {
                point: *point,
                kind: RemnantKind::Soul,
                batch: self.next_batch,
                body_len,
                age_ticks: 0,
            });
            left += 1;
        }
        let left_u32 = u32::try_from(left).unwrap_or(0);
        self.batch_total = self.batch_total.saturating_add(left_u32);
        self.shards_left = self.shards_left.saturating_add(left_u32);
        left
    }

    /// Advance one tick: shards age, turn Ghost, and dissolve.
    pub fn tick(&mut self) -> Vec<RemnantEvent> {
        let mut events = Vec::new();
        let mut ghosted: Vec<(u32, usize)> = Vec::new();
        let mut dissolved: Vec<(u32, usize)> = Vec::new();
        let mut kept = Vec::with_capacity(self.shards.len());
        for mut shard in self.shards.drain(..) {
            let before = shard.fade();
            shard.age_ticks = shard.age_ticks.saturating_add(1);
            if shard.ticks_left() == 0 {
                self.dissolved = self.dissolved.saturating_add(1);
                match dissolved.iter_mut().find(|(batch, _)| *batch == shard.batch) {
                    Some((_, count)) => *count += 1,
                    None => dissolved.push((shard.batch, 1)),
                }
                continue;
            }
            if before != RemnantFade::Ghost && shard.fade() == RemnantFade::Ghost {
                match ghosted.iter_mut().find(|(batch, _)| *batch == shard.batch) {
                    Some((_, count)) => *count += 1,
                    None => ghosted.push((shard.batch, 1)),
                }
            }
            kept.push(shard);
        }
        self.shards = kept;
        for (batch, shards) in ghosted {
            events.push(RemnantEvent::TurnedGhost { batch, shards });
        }
        for (batch, shards) in dissolved {
            events.push(RemnantEvent::Dissolved { batch, shards });
        }
        events
    }

    /// Shards of the latest death still needed for its Legacy:
    /// the Heart plus half of the batch.
    #[must_use]
    pub const fn legacy_needed(&self) -> u32 {
        self.batch_total.div_ceil(2)
    }

    /// The player crossed a shard: reclaim it. Bookkeeping is done
    /// here; the caller awards score/stamina/growth/chain/life.
    pub fn reclaim_at(&mut self, head: Point) -> Option<RemnantReclaim> {
        let index = self
            .shards
            .iter()
            .position(|shard| shard.point == head && shard.collectible())?;
        let shard = self.shards.remove(index);
        let points = shard.points();
        self.reclaimed = self.reclaimed.saturating_add(1);
        self.points_total = self.points_total.saturating_add(points);
        let mut restore_chain = 0;
        if shard.kind == RemnantKind::Heart {
            self.hearts_reclaimed = self.hearts_reclaimed.saturating_add(1);
            if shard.batch == self.next_batch {
                self.batch_heart = true;
                restore_chain = self.lost_chain.min(20);
            }
        }
        let mut legacy_complete = false;
        let mut legacy_bonus = 0;
        let mut life_mended = false;
        if shard.batch == self.next_batch && !self.batch_legacy_done {
            self.batch_reclaimed = self.batch_reclaimed.saturating_add(1);
            if self.batch_heart && self.batch_reclaimed >= self.legacy_needed() {
                legacy_complete = true;
                self.batch_legacy_done = true;
                self.legacies = self.legacies.saturating_add(1);
                self.legacy_streak = self.legacy_streak.saturating_add(1);
                self.best_legacy_streak =
                    self.best_legacy_streak.max(self.legacy_streak);
                legacy_bonus = 100 + 10 * self.batch_total
                    + 25 * self.legacy_streak.saturating_sub(1);
                self.points_total = self.points_total.saturating_add(legacy_bonus);
                self.fragments = self.fragments.saturating_add(1);
                if self.fragments >= FRAGMENTS_PER_LIFE {
                    self.fragments -= FRAGMENTS_PER_LIFE;
                    life_mended = true;
                }
            }
        }
        Some(RemnantReclaim {
            shard,
            points,
            stamina: shard.kind.stamina(),
            growth: shard.kind.growth(),
            restore_chain,
            legacy_complete,
            legacy_bonus,
            life_mended,
        })
    }

    /// A rival crossing a collectible shard banks it. Returns the
    /// stolen shard and the points the rival banks. Losing the
    /// latest Heart to a rival breaks the legacy streak.
    pub fn rival_steal_at(&mut self, head: Point) -> Option<(RemnantShard, u32)> {
        let index = self
            .shards
            .iter()
            .position(|shard| shard.point == head && shard.collectible())?;
        let shard = self.shards.remove(index);
        self.stolen = self.stolen.saturating_add(1);
        if shard.kind == RemnantKind::Heart {
            self.hearts_stolen = self.hearts_stolen.saturating_add(1);
            if shard.batch == self.next_batch && !self.batch_legacy_done {
                self.legacy_streak = 0;
            }
        }
        Some((shard, shard.points()))
    }

    /// The player crossed an unvisited grave: claim its epitaph.
    pub fn visit_grave_at(&mut self, head: Point) -> Option<RemnantGrave> {
        let grave = self
            .graves
            .iter_mut()
            .find(|grave| grave.point == head && !grave.visited)?;
        grave.visited = true;
        self.graves_visited = self.graves_visited.saturating_add(1);
        Some(grave.clone())
    }

    /// The latest death's Heart, if it is still on the board — the
    /// autopilot's first route after respawning.
    #[must_use]
    pub fn heart_point(&self) -> Option<Point> {
        self.shards
            .iter()
            .find(|shard| {
                shard.kind == RemnantKind::Heart && shard.batch == self.next_batch
            })
            .map(|shard| shard.point)
    }

    /// Nearest collectible shard to `from`, for autopilot routing
    /// once the Heart is home.
    #[must_use]
    pub fn nearest_shard(&self, from: Point) -> Option<Point> {
        self.shards
            .iter()
            .filter(|shard| shard.collectible())
            .min_by_key(|shard| {
                shard.point.x.abs_diff(from.x) + shard.point.y.abs_diff(from.y)
            })
            .map(|shard| shard.point)
    }

    /// Ticks until the soonest shard dissolves, if any live.
    #[must_use]
    pub fn soonest_dissolve(&self) -> Option<u32> {
        self.shards.iter().map(RemnantShard::ticks_left).min()
    }

    /// HUD fragment, e.g. `† remnant×7 ♥ 320t · frag 1/2`. Empty
    /// when nothing of you is left on the board.
    #[must_use]
    pub fn hud_label(&self) -> String {
        if self.shards.is_empty() && self.fragments == 0 {
            return String::new();
        }
        let mut label = String::new();
        if !self.shards.is_empty() {
            let _ = write!(label, "\u{2020} remnant\u{d7}{}", self.shards.len());
            if self.heart_point().is_some() {
                label.push_str(" \u{2665}");
            }
            if let Some(ticks) = self.soonest_dissolve() {
                let _ = write!(label, " {ticks}t");
            }
        }
        if self.fragments > 0 {
            if !label.is_empty() {
                label.push_str(" \u{b7} ");
            }
            let _ = write!(label, "frag {}/{FRAGMENTS_PER_LIFE}", self.fragments);
        }
        label
    }

    /// Game-over summary lines. Empty when no death left a legacy.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.shards_left == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Remnant: {} of {} shards reclaimed ({} hearts) for {} pts; {} legacies (best streak {})",
            self.reclaimed,
            self.shards_left,
            self.hearts_reclaimed,
            self.points_total,
            self.legacies,
            self.best_legacy_streak
        )];
        if self.stolen > 0 || self.dissolved > 0 {
            lines.push(format!(
                "Rivals stole {} shard(s) ({} hearts); {} dissolved unreclaimed",
                self.stolen, self.hearts_stolen, self.dissolved
            ));
        }
        lines
    }
}
