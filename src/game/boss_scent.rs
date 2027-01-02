//! Boss Scent: cover finally hides you from the thing that
//! kills you.
//!
//! Playtest evidence (2027-01-02, autopilot `SinglePlayer`
//! seeds 1–2): every run ended "Bit your own body!" with
//! boss-touch deaths before it — and every one of the 14
//! boss targeting branches aimed at the exact head cell.
//! Flora concealment (grown by the season sky, digger soil,
//! and the snake's own seed dispersal) hid the head from
//! prey, birds, and moles, but the boss had perfect
//! information forever. Cover was a verb against everything
//! except the main killer.
//!
//! The scent model is shared by all corporeal bosses (they
//! hunt the same trail):
//!
//! * **Tracking.** Open ground — or sprinting, which rustles
//!   and clears concealment in flora — updates `last_seen`
//!   to the head every tick, exactly as before.
//! * **Ducking in.** A concealed head freezes `last_seen`
//!   at the cover's edge. A brief pass through the leaves
//!   already bends the boss's path to where you entered.
//! * **Shaken.** A sustained hidden streak
//!   (`SHAKE_MIN_STREAK`, the same streak that readies an
//!   ambush) breaks tracking: the boss paths to `last_seen`,
//!   and once it arrives it sweeps a deterministic ring
//!   around that cover instead of camping the cell or
//!   homing on the head. Slow and hidden shakes it; fast
//!   and heard does not — the flora bargain, extended to
//!   the boss.
//! * **Under its nose.** A boss within `SENSE_RADIUS` of
//!   the head smells it through the leaves. Concealment is
//!   not invisibility, and the search ring can still blunder
//!   into you.
//! * **Spectral kinds** (`Phantom`, `ShadowClone`,
//!   `IllusionClone`) never lose the scent: they were never
//!   hunting by smell. A decoy still outranks scent.
//!
//! No RNG: the sweep is a pure function of search ticks, so
//! seeded runs stay seeded.

use serde::{Deserialize, Serialize};

use super::{BossType, Game};
use crate::snake::Point;

/// Concealed streak that breaks boss tracking — the same
/// streak that readies a flora ambush.
pub const SHAKE_MIN_STREAK: u32 = 4;
/// Manhattan distance at which a boss smells a concealed
/// head through cover.
pub const SENSE_RADIUS: u16 = 2;
/// Ticks a searching boss spends sweeping each ring cell
/// once it reaches last-seen.
pub const SEARCH_SWEEP_TICKS: u32 = 18;
/// Manhattan distance within which breaking cover (or
/// rustling) is seen/heard by a searching boss. Beyond it,
/// slipping out of the far side of the cover keeps the
/// boss searching — briefly.
pub const SIGHT_RADIUS: u16 = 12;
/// Ticks a searching boss stays fooled by a far-away
/// exposed head before it picks the trail back up.
pub const EXPOSED_BUDGET_TICKS: u32 = 30;
/// Radius of the search ring around last-seen.
pub const SEARCH_RING_RADIUS: i32 = 3;

/// What changed in the boss's tracking this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossScentEvent {
    /// Sustained concealment broke tracking.
    Shaken,
    /// The boss found the trail again.
    Reacquired,
}

/// Shared boss tracking state: where the trail was last
/// seen, and whether the bosses are searching cover.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BossScent {
    last_seen: Option<Point>,
    searching: bool,
    search_ticks: u32,
    #[serde(default)]
    exposed_ticks: u32,
    /// Times concealment broke tracking this run.
    pub shakes: u32,
    /// Times the boss found the trail again this run.
    pub reacquires: u32,
    /// Ticks spent searching cover this run.
    pub search_ticks_total: u32,
}

impl BossScent {
    /// Fresh run: no trail, no ledger.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether corporeal bosses are currently searching
    /// cover instead of tracking the head.
    #[must_use]
    pub const fn searching(&self) -> bool {
        self.searching
    }

    /// Where the trail was last seen, if ever.
    #[must_use]
    pub const fn last_seen(&self) -> Option<Point> {
        self.last_seen
    }

    /// Grade one tick of concealment against the nearest
    /// boss. `nearest_boss` is the Manhattan distance to
    /// the closest boss, or `None` when no boss is out.
    pub const fn observe(
        &mut self,
        head: Point,
        concealed: bool,
        conceal_streak: u32,
        nearest_boss: Option<u16>,
    ) -> Option<BossScentEvent> {
        let Some(nearest) = nearest_boss else {
            // No boss out: clear any search silently so the
            // next boss starts tracking fresh.
            self.searching = false;
            self.search_ticks = 0;
            self.exposed_ticks = 0;
            self.last_seen = Some(head);
            return None;
        };
        if nearest <= SENSE_RADIUS {
            // Smelled through the leaves, hidden or not.
            return self.reacquire(head);
        }
        if !concealed {
            if self.searching && nearest > SIGHT_RADIUS {
                // Slipped out of the far side: the boss
                // keeps searching the cover for a while
                // before it picks the trail back up.
                self.exposed_ticks =
                    self.exposed_ticks.saturating_add(1);
                self.search_ticks =
                    self.search_ticks.saturating_add(1);
                self.search_ticks_total =
                    self.search_ticks_total.saturating_add(1);
                if self.exposed_ticks
                    > EXPOSED_BUDGET_TICKS
                {
                    return self.reacquire(head);
                }
                return None;
            }
            return self.reacquire(head);
        }
        self.exposed_ticks = 0;
        // Concealed: last_seen stays frozen at the cover's
        // edge. A sustained streak shakes the boss.
        if self.searching {
            self.search_ticks =
                self.search_ticks.saturating_add(1);
            self.search_ticks_total =
                self.search_ticks_total.saturating_add(1);
            return None;
        }
        if conceal_streak >= SHAKE_MIN_STREAK {
            self.searching = true;
            self.search_ticks = 0;
            self.shakes = self.shakes.saturating_add(1);
            return Some(BossScentEvent::Shaken);
        }
        None
    }

    /// End any search: the trail is found at `head`.
    const fn reacquire(
        &mut self,
        head: Point,
    ) -> Option<BossScentEvent> {
        let was_searching = self.searching;
        self.searching = false;
        self.search_ticks = 0;
        self.exposed_ticks = 0;
        self.last_seen = Some(head);
        if was_searching {
            self.reacquires =
                self.reacquires.saturating_add(1);
            return Some(BossScentEvent::Reacquired);
        }
        None
    }

    /// Where a corporeal boss at `boss_pos` should hunt.
    /// Tracking (or never seen) is the exact head, as
    /// before; searching is last-seen until the boss
    /// arrives, then a deterministic sweep ring around it.
    #[must_use]
    pub fn target(
        &self,
        head: Point,
        boss_pos: Point,
        width: u16,
        height: u16,
    ) -> Point {
        const RING: [(i32, i32); 8] = [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ];
        if !self.searching {
            return head;
        }
        let Some(last) = self.last_seen else {
            return head;
        };
        let dist = u16::try_from(
            i32::from(boss_pos.x).abs_diff(i32::from(last.x))
                + i32::from(boss_pos.y)
                    .abs_diff(i32::from(last.y)),
        )
        .unwrap_or(u16::MAX);
        if dist > 1 {
            return last;
        }
        // Arrived and still hidden: sweep the ring.
        let step = (self.search_ticks / SEARCH_SWEEP_TICKS)
            as usize
            % RING.len();
        let (dx, dy) = RING[step];
        let x = (i32::from(last.x) + dx * SEARCH_RING_RADIUS)
            .clamp(1, i32::from(width).saturating_sub(2).max(1));
        let y = (i32::from(last.y) + dy * SEARCH_RING_RADIUS)
            .clamp(1, i32::from(height).saturating_sub(2).max(1));
        Point {
            x: u16::try_from(x).unwrap_or(last.x),
            y: u16::try_from(y).unwrap_or(last.y),
        }
    }

    /// HUD suffix for the flora segment while searching.
    #[must_use]
    pub fn hud_suffix(&self) -> String {
        if self.searching {
            " · 👁 boss searching cover".to_string()
        } else {
            String::new()
        }
    }

    /// One-line run summary; empty until a shake happens.
    #[must_use]
    pub fn summary_line(&self) -> String {
        if self.shakes == 0 {
            return String::new();
        }
        format!(
            "boss scent: {} shake(s) in cover, {} search tick(s), {} reacquire(s)",
            self.shakes,
            self.search_ticks_total,
            self.reacquires
        )
    }
}

/// Whether this kind hunts by something other than smell
/// and never loses a concealed head.
#[must_use]
pub const fn boss_tracks_through_cover(kind: BossType) -> bool {
    matches!(
        kind,
        BossType::Phantom
            | BossType::ShadowClone
            | BossType::IllusionClone
    )
}

impl Game {
    /// The cell a boss of `kind` at `boss_pos` hunts: a
    /// decoy first, spectral kinds always the head, other
    /// bosses whatever the scent says.
    #[must_use]
    pub fn boss_target(
        &self,
        kind: BossType,
        boss_pos: Point,
    ) -> Point {
        if let Some((decoy_pos, _)) = self.decoy {
            return decoy_pos;
        }
        let head = self.snake.head();
        if boss_tracks_through_cover(kind) {
            return head;
        }
        self.boss_scent
            .target(head, boss_pos, self.width, self.height)
    }

    /// Feed this tick's concealment to the boss scent and
    /// announce shakes/reacquires. Called from the flora
    /// tick, after concealment is graded; bosses read the
    /// result on their next move.
    pub fn update_boss_scent(&mut self) {
        let head = self.snake.head();
        let nearest = self
            .bosses
            .iter()
            .map(|boss| {
                u16::try_from(
                    i32::from(boss.position.x)
                        .abs_diff(i32::from(head.x))
                        + i32::from(boss.position.y)
                            .abs_diff(i32::from(head.y)),
                )
                .unwrap_or(u16::MAX)
            })
            .min();
        let event = self.boss_scent.observe(
            head,
            self.flora.concealed,
            self.flora.conceal_streak,
            nearest,
        );
        match event {
            Some(BossScentEvent::Shaken) => {
                self.spawn_floating_text(
                    f32::from(head.x),
                    f32::from(head.y.saturating_sub(1)),
                    "🌿 BOSS LOST YOUR SCENT".to_string(),
                    crate::color::Color::Green,
                );
                self.narrate(
                    self.tick_counter,
                    crate::accessibility::AnnouncementKind::Flora,
                    "The boss lost your scent in the cover and is searching where it last saw you."
                        .to_string(),
                );
            },
            Some(BossScentEvent::Reacquired) => {
                self.spawn_floating_text(
                    f32::from(head.x),
                    f32::from(head.y.saturating_sub(1)),
                    "👁 BOSS FOUND YOUR TRAIL".to_string(),
                    crate::color::Color::Yellow,
                );
                self.narrate(
                    self.tick_counter,
                    crate::accessibility::AnnouncementKind::Flora,
                    "The boss found your trail again.".to_string(),
                );
            },
            None => {},
        }
    }
}
