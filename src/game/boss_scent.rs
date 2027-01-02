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
//! * **Weather bends the hunt** (see `season.rs`
//!   `Front::senses`): fog blinds the boss's eyes but
//!   scent pools in it, rain and storm wash the trail so
//!   a shorter disappearance shakes it and a slip-out
//!   stays masked longer, and snow keeps tracks so
//!   hiding takes longer and the nose reaches farther.
//!   Fronts painted the board and moved the land for
//!   days; now the chase itself reads the sky.
//! * **Blocked sight hides too** (see `sightline.rs`): a
//!   head no boss can actually see — wall, ridge, thicket,
//!   or a ridge between it and every boss (bosses tower
//!   over coils and brush; only solid cover hides you) —
//!   freezes `last_seen` and shakes tracking on a longer
//!   sustained streak, and breaking flora cover where no
//!   boss has a sightline does not start the exposed
//!   budget.
//!
//! * **Intent is drawn, not just logged.** The last four
//!   slices made the boss's senses real (cover, sightlines,
//!   sun, weather) but the board showed none of it: searching
//!   was a HUD suffix, last-seen and the sweep ring invisible,
//!   a tracking gaze indistinguishable from a lost one.
//!   Playtest 2027-01-02: bosses spent 43-122 ticks/run
//!   searching with nothing on the board saying where they
//!   would look next. [`Game::boss_intent`] now exposes the
//!   shared telegraph every frontend draws: a gaze line
//!   while tracking (truncated at the cover that breaks it
//!   while the trail is being lost, dashed through walls for
//!   spectral kinds), and while searching the last-seen
//!   marker, the sweep ring, and the cell being swept next.
//!
//! No RNG: the sweep is a pure function of search ticks, so
//! seeded runs stay seeded.

use serde::{Deserialize, Serialize};

use super::{
    Boss, BossType, FrontSenses, Game, SunPhase, line_cells,
};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Concealed streak that breaks boss tracking — the same
/// streak that readies a flora ambush.
pub const SHAKE_MIN_STREAK: u32 = 4;
/// Sight-blocked (but unconcealed) streak that breaks
/// boss tracking. Longer than the flora streak: ducking
/// behind a wall for a moment bends the boss's path, but
/// only a real disappearance shakes it — playtesting at
/// the flora streak left bosses searching most of a run.
pub const SIGHT_SHAKE_MIN_STREAK: u32 = 8;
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
/// Boss sight radius under the actual sun (see
/// `shadow.rs`): full [`SIGHT_RADIUS`] at day, shorter at
/// dawn/dusk, and barely half at night — after dark the
/// boss hunts the scent trail and the search ring, not
/// its eyes, so breaking cover seven-plus cells away at
/// night keeps it searching where plain daylight would
/// reacquire you on the spot.
#[must_use]
pub const fn sight_radius_in_sun(phase: SunPhase) -> u16 {
    match phase {
        SunPhase::Day => SIGHT_RADIUS,
        SunPhase::Dawn | SunPhase::Dusk => 10,
        SunPhase::Night => 7,
    }
}
/// Boss sight radius under sun and weather: the
/// sun-bent radius shifted by the front's sight delta,
/// floored at 4 — even thick fog at night leaves the
/// boss some eyes, and its nose (see `FrontSenses`)
/// covers the rest.
#[must_use]
pub fn sight_radius_in_weather(
    phase: SunPhase,
    senses: FrontSenses,
) -> u16 {
    let radius =
        i32::from(sight_radius_in_sun(phase)) + i32::from(senses.sight_delta);
    u16::try_from(radius.clamp(4, i32::from(SIGHT_RADIUS)))
        .unwrap_or(SIGHT_RADIUS)
}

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
    /// Consecutive hidden ticks (concealed in flora or
    /// sight-blocked, see `sightline.rs`) against a live
    /// boss; a sustained streak shakes tracking.
    #[serde(default)]
    hidden_streak: u32,
    /// Times concealment or blocked sight broke tracking.
    pub shakes: u32,
    /// Of those, shakes where blocked sight (not flora
    /// concealment) did the hiding.
    #[serde(default)]
    pub sight_shakes: u32,
    /// Shakes the weather helped or hindered: tracking
    /// broke under a front whose shake delta was nonzero.
    #[serde(default)]
    pub weather_shakes: u32,
    /// Times the boss found the trail again this run.
    pub reacquires: u32,
    /// Ticks spent searching cover this run.
    pub search_ticks_total: u32,
    /// Cooldown between audible hunt cues (search heartbeat,
    /// exposed tick) so the hunt is heard, not spammed.
    #[serde(default)]
    cue_cooldown: u32,
    /// Audible hunt cues emitted this run (ledger).
    #[serde(default)]
    pub hunt_cues: u32,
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
    /// `head_visible` is whether any boss that hunts by
    /// sight/scent has a clear sightline to the head (see
    /// `sightline.rs`); a blocked head is hidden exactly
    /// as a concealed one is.
    pub const fn observe(
        &mut self,
        head: Point,
        concealed: bool,
        conceal_streak: u32,
        nearest_boss: Option<u16>,
    ) -> Option<BossScentEvent> {
        self.observe_with_sight(
            head,
            concealed,
            conceal_streak,
            nearest_boss,
            true,
        )
    }

    /// [`Self::observe`] with the sightline verdict.
    pub const fn observe_with_sight(
        &mut self,
        head: Point,
        concealed: bool,
        conceal_streak: u32,
        nearest_boss: Option<u16>,
        head_visible: bool,
    ) -> Option<BossScentEvent> {
        self.observe_with_sun(
            head,
            concealed,
            conceal_streak,
            nearest_boss,
            head_visible,
            SIGHT_RADIUS,
        )
    }

    /// [`Self::observe_with_sight`] with the sun-bent
    /// sight radius (see `sight_radius_in_sun`): at night
    /// an exposed head beyond the shorter radius keeps a
    /// searching boss searching, exactly as a far slip-out
    /// does by day.
    pub const fn observe_with_sun(
        &mut self,
        head: Point,
        concealed: bool,
        conceal_streak: u32,
        nearest_boss: Option<u16>,
        head_visible: bool,
        sight_radius: u16,
    ) -> Option<BossScentEvent> {
        self.observe_with_front(
            head,
            concealed,
            conceal_streak,
            nearest_boss,
            head_visible,
            sight_radius,
            FrontSenses::CLEAR,
        )
    }

    /// [`Self::observe_with_sun`] under a weather front
    /// (see `Front::senses`): the nose that smells through
    /// cover, the hidden streak that shakes tracking, and
    /// the exposed budget all bend with the sky. Rain
    /// washes the trail (shorter streak, longer mask,
    /// weaker nose); snow keeps tracks (longer streak,
    /// shorter mask, longer nose); fog blinds the eyes
    /// (`sight_radius` arrives already bent) while scent
    /// pools under its nose.
    #[expect(
        clippy::too_many_arguments,
        reason = "head, cover, boss, sight, and weather"
    )]
    pub const fn observe_with_front(
        &mut self,
        head: Point,
        concealed: bool,
        conceal_streak: u32,
        nearest_boss: Option<u16>,
        head_visible: bool,
        sight_radius: u16,
        senses: FrontSenses,
    ) -> Option<BossScentEvent> {
        let Some(nearest) = nearest_boss else {
            // No boss out: clear any search silently so the
            // next boss starts tracking fresh.
            self.searching = false;
            self.search_ticks = 0;
            self.exposed_ticks = 0;
            self.hidden_streak = 0;
            self.last_seen = Some(head);
            return None;
        };
        if nearest <= senses.boss_nose {
            // Smelled through the leaves, hidden or not.
            return self.reacquire(head);
        }
        if !concealed && head_visible {
            self.hidden_streak = 0;
            if self.searching && nearest > sight_radius {
                // Slipped out of the far side: the boss
                // keeps searching the cover for a while
                // before it picks the trail back up.
                self.exposed_ticks =
                    self.exposed_ticks.saturating_add(1);
                self.search_ticks =
                    self.search_ticks.saturating_add(1);
                self.search_ticks_total =
                    self.search_ticks_total.saturating_add(1);
                let raw_budget = EXPOSED_BUDGET_TICKS as i64
                    + senses.exposed_delta as i64;
                #[expect(
                    clippy::manual_clamp,
                    reason = "clamp is not const in this toolchain"
                )]
                let budget = if raw_budget < 10 {
                    10
                } else if raw_budget > 300 {
                    300
                } else {
                    raw_budget
                };
                if self.exposed_ticks as i64 > budget {
                    return self.reacquire(head);
                }
                return None;
            }
            return self.reacquire(head);
        }
        self.exposed_ticks = 0;
        // Hidden — concealed in flora, or sight-blocked
        // behind a wall, ridge, thicket, or the snake's own
        // coils: last_seen stays frozen where the trail
        // vanished. A sustained streak shakes the boss.
        self.hidden_streak = self.hidden_streak.saturating_add(1);
        if self.searching {
            self.search_ticks =
                self.search_ticks.saturating_add(1);
            self.search_ticks_total =
                self.search_ticks_total.saturating_add(1);
            return None;
        }
        let flora_raw =
            SHAKE_MIN_STREAK as i64 + senses.shake_delta as i64;
        #[expect(
            clippy::manual_clamp,
            reason = "clamp is not const in this toolchain"
        )]
        let flora_needed = if flora_raw < 2 {
            2
        } else if flora_raw > 30 {
            30
        } else {
            flora_raw
        } as u32;
        let sight_raw = SIGHT_SHAKE_MIN_STREAK as i64
            + senses.shake_delta as i64;
        #[expect(
            clippy::manual_clamp,
            reason = "clamp is not const in this toolchain"
        )]
        let sight_needed = if sight_raw < 3 {
            3
        } else if sight_raw > 40 {
            40
        } else {
            sight_raw
        } as u32;
        if conceal_streak >= flora_needed
            || (concealed && self.hidden_streak >= flora_needed)
            || (!concealed && self.hidden_streak >= sight_needed)
        {
            self.searching = true;
            self.search_ticks = 0;
            self.shakes = self.shakes.saturating_add(1);
            if senses.shake_delta != 0 {
                self.weather_shakes =
                    self.weather_shakes.saturating_add(1);
            }
            if !concealed {
                self.sight_shakes =
                    self.sight_shakes.saturating_add(1);
            }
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
        self.hidden_streak = 0;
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
        // Searching without ever seeing the head (spawned
        // behind a wall): sweep around the boss itself,
        // never home on a head it has not seen.
        let last = self.last_seen.unwrap_or(boss_pos);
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

    /// Consecutive hidden ticks building toward a shake.
    #[must_use]
    pub const fn hidden_streak(&self) -> u32 {
        self.hidden_streak
    }

    /// Exposed ticks banked against a searching boss.
    #[must_use]
    pub const fn exposed_ticks(&self) -> u32 {
        self.exposed_ticks
    }

    /// Ticks spent in the current search.
    #[must_use]
    pub const fn search_ticks(&self) -> u32 {
        self.search_ticks
    }

    /// Whether an audible hunt cue may sound now; arms the
    /// cooldown for `period` cue-condition ticks when it may.
    /// Called only on ticks where a cue condition holds, so
    /// the period measures danger, not wall time.
    pub const fn cue_due(&mut self, period: u32) -> bool {
        if self.cue_cooldown > 0 {
            self.cue_cooldown -= 1;
            return false;
        }
        self.cue_cooldown = period;
        self.hunt_cues = self.hunt_cues.saturating_add(1);
        true
    }

    /// The eight sweep-ring cells around last-seen (or the
    /// boss itself when it never saw the head), clamped to
    /// the board and deduplicated. Empty unless searching.
    #[must_use]
    pub fn sweep_cells(
        &self,
        boss_pos: Point,
        width: u16,
        height: u16,
    ) -> Vec<Point> {
        if !self.searching {
            return Vec::new();
        }
        let centre = self.last_seen.unwrap_or(boss_pos);
        let mut cells: Vec<Point> = Vec::new();
        for (dx, dy) in [
            (1, 0), (1, 1), (0, 1), (-1, 1),
            (-1, 0), (-1, -1), (0, -1), (1, -1),
        ] {
            let x = (i32::from(centre.x) + dx * SEARCH_RING_RADIUS)
                .clamp(1, i32::from(width).saturating_sub(2).max(1));
            let y = (i32::from(centre.y) + dy * SEARCH_RING_RADIUS)
                .clamp(1, i32::from(height).saturating_sub(2).max(1));
            let cell = Point {
                x: u16::try_from(x).unwrap_or(centre.x),
                y: u16::try_from(y).unwrap_or(centre.y),
            };
            if !cells.contains(&cell) {
                cells.push(cell);
            }
        }
        cells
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
            "boss scent: {} shake(s) in cover ({} by blocked sight, {} bent by weather), {} search tick(s), {} reacquire(s)",
            self.shakes,
            self.sight_shakes,
            self.weather_shakes,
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

/// What a boss is doing with its senses right now, as the
/// board should draw it (see the module header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossIntentKind {
    /// Locked on: gaze reaches the head (or decoy).
    Tracking,
    /// Head hidden (cover or blocked sight) but the streak
    /// has not shaken tracking yet: gaze stops at the cover.
    LosingTrail,
    /// Shaken: hunting last-seen and sweeping its ring.
    Searching,
    /// Spectral kind: never loses the trail, gaze through
    /// walls.
    Spectral,
}

/// The shared boss telegraph every frontend draws.
#[derive(Clone, Debug, PartialEq)]
pub struct BossIntent {
    pub kind: BossIntentKind,
    /// Gaze cells from boss toward its target, endpoints
    /// excluded. Empty while searching or beyond sight.
    pub gaze: Vec<Point>,
    /// Where the trail was last seen, while searching.
    pub last_seen: Option<Point>,
    /// Sweep-ring cells around last-seen, while searching.
    pub sweep: Vec<Point>,
    /// The cell the boss is heading for while searching.
    pub sweep_target: Option<Point>,
    /// 0..=1 progress toward the next state change: hidden
    /// streak toward a shake, or exposed budget toward a
    /// reacquire. Renderers fade/pulse with it.
    pub alert: f32,
}

impl Game {
    /// Hunt state as one level for the conductor and other
    /// listeners: 0 no boss, 1 tracking, 2 losing the trail
    /// (head hidden, streak building), 3 searching cover,
    /// 4 searching close (nearest boss within 6) or the head
    /// exposed against the search.
    #[must_use]
    pub fn boss_hunt_level(&self) -> u8 {
        if self.bosses.is_empty() {
            return 0;
        }
        if self.boss_scent.searching() {
            let head = self.snake.head();
            let close = self.bosses.iter().any(|boss| {
                boss.position.x.abs_diff(head.x)
                    + boss.position.y.abs_diff(head.y)
                    <= 6
            });
            if close || self.boss_scent.exposed_ticks() > 0 {
                4
            } else {
                3
            }
        } else if self.boss_scent.hidden_streak() > 0 {
            2
        } else {
            1
        }
    }

    /// The telegraph for one boss: what its senses are
    /// doing, in cells every frontend can draw identically.
    #[must_use]
    pub fn boss_intent(&self, boss: &Boss) -> BossIntent {
        let head = self.snake.head();
        let target = self.decoy.map_or(head, |(pos, _)| pos);
        let senses =
            self.season.front.senses(self.season.intensity);
        let sight_radius = sight_radius_in_weather(
            self.shadow.sun().phase,
            senses,
        );
        let dist = boss.position.x.abs_diff(target.x)
            + boss.position.y.abs_diff(target.y);
        if boss_tracks_through_cover(boss.kind) {
            return BossIntent {
                kind: BossIntentKind::Spectral,
                gaze: line_cells(boss.position, target),
                last_seen: None,
                sweep: Vec::new(),
                sweep_target: None,
                alert: 1.0,
            };
        }
        if self.boss_scent.searching() {
            #[expect(
                clippy::cast_precision_loss,
                reason = "tick counts are tiny"
            )]
            let alert = (self.boss_scent.exposed_ticks() as f32
                / EXPOSED_BUDGET_TICKS as f32)
                .clamp(0.0, 1.0);
            return BossIntent {
                kind: BossIntentKind::Searching,
                gaze: Vec::new(),
                last_seen: self.boss_scent.last_seen(),
                sweep: self.boss_scent.sweep_cells(
                    boss.position,
                    self.width,
                    self.height,
                ),
                sweep_target: Some(self.boss_scent.target(
                    head,
                    boss.position,
                    self.width,
                    self.height,
                )),
                alert,
            };
        }
        let seen = dist > sight_radius
            || self.boss_can_see(boss.position, target);
        if seen && !self.flora.concealed {
            BossIntent {
                kind: BossIntentKind::Tracking,
                gaze: if dist <= sight_radius {
                    line_cells(boss.position, target)
                } else {
                    Vec::new()
                },
                last_seen: None,
                sweep: Vec::new(),
                sweep_target: None,
                alert: 1.0,
            }
        } else {
            // Gaze reaches only as far as the cover that
            // breaks it: truncate at the first solid cell.
            let mut gaze = Vec::new();
            for cell in line_cells(boss.position, target) {
                if self.sight_blocked_at_solid(cell) {
                    break;
                }
                gaze.push(cell);
            }
            #[expect(
                clippy::cast_precision_loss,
                reason = "tick counts are tiny"
            )]
            let alert = (self.boss_scent.hidden_streak() as f32
                / SIGHT_SHAKE_MIN_STREAK as f32)
                .clamp(0.0, 1.0);
            BossIntent {
                kind: BossIntentKind::LosingTrail,
                gaze,
                last_seen: self.boss_scent.last_seen(),
                sweep: Vec::new(),
                sweep_target: None,
                alert,
            }
        }
    }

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
        // Eyes need a line (see `sightline.rs`): within
        // sight radius the head is visible only if some
        // boss has a clear sightline to it. Beyond sight
        // radius bosses hunt the scent trail as before —
        // a long line across the whole board crosses some
        // thicket almost by definition, and playtesting
        // showed that blinding bosses at range left them
        // searching a third of every run. Spectral kinds
        // never lose the trail, so their presence counts
        // as sight.
        // Eyes follow the sun (see `shadow.rs`): the
        // radius inside which a clear line counts as seen
        // shrinks after dark.
        // Weather bends the hunt (see `season.rs`): the
        // front over the board shifts boss sight, nose,
        // shake streak, and exposed mask together.
        let senses =
            self.season.front.senses(self.season.intensity);
        let sight_radius = sight_radius_in_weather(
            self.shadow.sun().phase,
            senses,
        );
        let head_visible = self.bosses.iter().any(|boss| {
            if boss_tracks_through_cover(boss.kind) {
                return true;
            }
            let dist = boss.position.x.abs_diff(head.x)
                + boss.position.y.abs_diff(head.y);
            dist > sight_radius
                || self.boss_can_see(boss.position, head)
        });
        let event = self.boss_scent.observe_with_front(
            head,
            self.flora.concealed,
            self.flora.conceal_streak,
            nearest,
            head_visible,
            sight_radius,
            senses,
        );
        match event {
            Some(BossScentEvent::Shaken) => {
                self.emit_audio(AudioEvent::BossHunt {
                    moment: 0,
                    detail: u8::from(self.flora.concealed),
                });
                self.spawn_floating_text(
                    f32::from(head.x),
                    f32::from(head.y.saturating_sub(1)),
                    if self.flora.concealed {
                        "🌿 BOSS LOST YOUR SCENT".to_string()
                    } else {
                        "👁 BOSS LOST SIGHT OF YOU".to_string()
                    },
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
                self.emit_audio(AudioEvent::BossHunt {
                    moment: 1,
                    detail: u8::try_from(
                        self.boss_scent.shakes.min(4),
                    )
                    .unwrap_or(4),
                });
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
            None => {
                // The hunt can be heard between its turning
                // points too: a searching boss sweeping close
                // to your cover is a heartbeat that quickens
                // as it closes, and standing exposed while it
                // searches ticks your budget away. Both are
                // throttled by the cue cooldown; the Calm
                // arbiter can still hush them.
                if self.boss_scent.searching() {
                    let exposed = self.boss_scent.exposed_ticks();
                    if exposed > 0
                        && self.boss_scent.cue_due(10)
                    {
                        self.emit_audio(AudioEvent::BossHunt {
                            moment: 3,
                            detail: u8::try_from(
                                (exposed / 8).min(3),
                            )
                            .unwrap_or(3),
                        });
                    } else if let Some(dist) = nearest
                        && dist <= 6
                    {
                        let tier = (6 - dist).min(3);
                        let period =
                            26u32 - u32::from(tier) * 6;
                        if self.boss_scent.cue_due(period) {
                            self.emit_audio(
                                AudioEvent::BossHunt {
                                    moment: 2,
                                    detail: u8::try_from(tier)
                                        .unwrap_or(3),
                                },
                            );
                        }
                    }
                }
            },
        }
    }
}
