//! Coilcraft Engine: your length is a resource, and your body is a
//! toolkit — not just a score that makes you easier to kill.
//!
//! Playtest evidence (2026-12-27, headless autopilot): `SinglePlayer`
//! seeds 1, 2 and 3 all ended `GameOver` with three deaths each and
//! grade D (830, 161 and 498 ticks). Danger Sense peaked at Doomed in
//! every run and recorded **zero escapes** in all three: once the
//! board closed in, the only verbs were steer and sprint, and length
//! — the thing food builds — was pure liability. There was no active
//! answer to "I am about to die", and no reason to want a long body
//! beyond the points it already paid.
//!
//! Coilcraft gives the body three verbs, each paid for in segments
//! off your own tail, so growing is also arming yourself:
//!
//! * **Coil Guard (`G`, 2 segments).** For [`GUARD_TICKS`] ticks the
//!   snake wears its coil as armour. The next fatal blow shatters the
//!   guard instead of killing you: the body recoils head-to-tail
//!   (you re-form at your own tail, facing outward) and phases
//!   briefly, keeping your life, length and combo chain.
//! * **Tail Lash (`X`, 1 segment).** The tail whips a radius-2 arc:
//!   obstacles and mines in the arc shatter for points, rival snakes
//!   caught in it lose tail segments, and bosses take damage. The
//!   tail stops being the part you protect and becomes a weapon you
//!   position.
//! * **Shed Skin (`C`, 3 segments).** Leave a husk of your old body
//!   on the board and slip out of it: for [`PHASE_TICKS`] ticks you
//!   phase through your own body and obstacles, and the husk stays
//!   behind as a visible ghost of where you were. The classic
//!   self-trap — the most common snake death — finally has an exit
//!   that costs something real.
//!
//! Every cast is a trade: segments are survival margin, score
//! potential and remnant legacy all at once, so spending them is a
//! decision, not a cooldown to mash. Cooldowns keep the verbs from
//! becoming the whole game, and a craft rank (Novice -> Master)
//! tracks how much of your body you have spent learning them.
//!
//! Pure arithmetic, no RNG: seeded runs and replays stay seeded.

use serde::{Deserialize, Serialize};

use crate::snake::Point;

/// Segments a Coil Guard costs.
pub const GUARD_COST: usize = 2;
/// Segments a Tail Lash costs.
pub const LASH_COST: usize = 1;
/// Segments a Shed Skin costs.
pub const SHED_COST: usize = 3;
/// Body length that must remain after paying any cost.
pub const MIN_BODY_AFTER_CAST: usize = 3;
/// Ticks a Coil Guard stays armed waiting for a fatal blow.
pub const GUARD_TICKS: u32 = 140;
/// Ticks of phasing granted by Shed Skin (and by a guard shatter).
pub const PHASE_TICKS: u32 = 45;
/// Ticks a shed husk lingers on the board.
pub const HUSK_TICKS: u32 = 260;
/// Coil Guard cooldown, in ticks.
pub const GUARD_COOLDOWN: u32 = 260;
/// Tail Lash cooldown, in ticks.
pub const LASH_COOLDOWN: u32 = 80;
/// Shed Skin cooldown, in ticks.
pub const SHED_COOLDOWN: u32 = 320;
/// Tail Lash arc radius (Manhattan distance from the tail).
pub const LASH_RADIUS: i32 = 2;
/// Points per obstacle or mine shattered by a Tail Lash.
pub const LASH_CLEAR_POINTS: u32 = 5;
/// Points per rival caught in a Tail Lash arc.
pub const LASH_RIVAL_POINTS: u32 = 15;
/// Tail segments a lashed rival loses.
pub const LASH_RIVAL_SEGMENTS: usize = 3;
/// Damage a lashed boss takes.
pub const LASH_BOSS_DAMAGE: u32 = 2;
/// Points a guard shatter pays: surviving the unsurvivable is a feat.
pub const GUARD_SAVE_POINTS: u32 = 25;

/// One of the three body verbs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoilAbility {
    /// Armour that absorbs one fatal blow and recoils you to your tail.
    CoilGuard,
    /// A tail-whip arc that clears, maims and damages.
    TailLash,
    /// Leave a husk, phase through body and obstacles.
    ShedSkin,
}

impl CoilAbility {
    /// All three verbs, in HUD order.
    pub const ALL: [Self; 3] = [Self::CoilGuard, Self::TailLash, Self::ShedSkin];

    /// Display name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CoilGuard => "COIL GUARD",
            Self::TailLash => "TAIL LASH",
            Self::ShedSkin => "SHED SKIN",
        }
    }

    /// Short HUD name.
    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::CoilGuard => "coil",
            Self::TailLash => "lash",
            Self::ShedSkin => "shed",
        }
    }

    /// The key that casts it (terminal and web agree).
    #[must_use]
    pub const fn key(self) -> char {
        match self {
            Self::CoilGuard => 'G',
            Self::TailLash => 'X',
            Self::ShedSkin => 'C',
        }
    }

    /// Board/HUD glyph.
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::CoilGuard => '◎',
            Self::TailLash => '〰',
            Self::ShedSkin => '◌',
        }
    }

    /// Segments this verb costs off the tail.
    #[must_use]
    pub const fn cost(self) -> usize {
        match self {
            Self::CoilGuard => GUARD_COST,
            Self::TailLash => LASH_COST,
            Self::ShedSkin => SHED_COST,
        }
    }

    /// Cooldown after casting, in ticks.
    #[must_use]
    pub const fn cooldown(self) -> u32 {
        match self {
            Self::CoilGuard => GUARD_COOLDOWN,
            Self::TailLash => LASH_COOLDOWN,
            Self::ShedSkin => SHED_COOLDOWN,
        }
    }

    /// 0..=2, for audio pitch / particle colour.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::CoilGuard => 0,
            Self::TailLash => 1,
            Self::ShedSkin => 2,
        }
    }

    /// Body length needed before this verb can be paid for.
    #[must_use]
    pub const fn min_body(self) -> usize {
        self.cost() + MIN_BODY_AFTER_CAST
    }
}

/// Why a cast was refused. The game layer shows this to the player:
/// a verb you cannot afford must say so, not silently do nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoilDenial {
    /// Not enough body to pay the segment cost.
    TooShort { needed: usize, have: usize },
    /// Still cooling down.
    CoolingDown { ticks_left: u32 },
    /// The guard is already armed; re-casting would waste segments.
    AlreadyGuarded,
    /// Already phasing from a shed.
    AlreadyPhasing,
}

impl CoilDenial {
    /// Player-facing explanation.
    #[must_use]
    pub fn message(self, ability: CoilAbility) -> String {
        match self {
            Self::TooShort { needed, have } => {
                format!("{} needs length {needed} (you are {have})", ability.name())
            },
            Self::CoolingDown { ticks_left } => {
                format!("{} ready in {ticks_left}t", ability.name())
            },
            Self::AlreadyGuarded => "COIL GUARD already armed".to_string(),
            Self::AlreadyPhasing => "already phasing".to_string(),
        }
    }
}

/// Things the game layer must make visible/audible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoilEvent {
    /// An armed guard ran out without being tested.
    GuardExpired,
    /// Phasing ended; the body is solid again.
    PhaseExpired,
    /// A shed husk dissolved.
    HuskDissolved,
    /// A verb came off cooldown.
    AbilityReady { ability: CoilAbility },
}

/// Coilcraft state for one run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Coilcraft {
    /// Ticks of armed Coil Guard remaining (0 = unguarded).
    pub guard_ticks: u32,
    /// Ticks of phasing remaining (0 = solid).
    pub phase_ticks: u32,
    /// Per-ability cooldowns, indexed by [`CoilAbility::level`].
    pub cooldowns: [u32; 3],
    /// The shed husk left on the board, head first.
    pub husk: Vec<Point>,
    /// Ticks until the husk dissolves.
    pub husk_ticks: u32,
    /// Coil Guards cast this run.
    pub guards_cast: u32,
    /// Fatal blows the guard absorbed.
    pub guard_saves: u32,
    /// Tail Lashes cast this run.
    pub lashes_cast: u32,
    /// Rivals caught in lash arcs.
    pub lash_rivals_hit: u32,
    /// Obstacles/mines shattered by lashes.
    pub lash_cleared: u32,
    /// Bosses damaged by lashes.
    pub lash_bosses_hit: u32,
    /// Skins shed this run.
    pub sheds_cast: u32,
    /// Total segments spent on verbs.
    pub segments_spent: u32,
    /// Points paid by Coilcraft feats (saves, lash clears/hits).
    pub points_total: u32,
}

impl Coilcraft {
    /// Modes with their own opponents/architecture keep them; every
    /// other mode gets the body verbs (same gate as the living arena).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: no armour, no husk, no history.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether the Coil Guard is armed right now.
    #[must_use]
    pub const fn guard_active(&self) -> bool {
        self.guard_ticks > 0
    }

    /// Whether the snake is phasing right now.
    #[must_use]
    pub const fn phase_active(&self) -> bool {
        self.phase_ticks > 0
    }

    /// Cooldown remaining for one verb.
    #[must_use]
    pub const fn cooldown_left(&self, ability: CoilAbility) -> u32 {
        self.cooldowns[ability.level() as usize]
    }

    /// Total verbs cast this run (drives the craft rank).
    #[must_use]
    pub const fn casts(&self) -> u32 {
        self.guards_cast + self.lashes_cast + self.sheds_cast
    }

    /// Craft rank from lifetime casts this run.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match self.casts() {
            0 => "Uncoiled",
            1..=2 => "Novice",
            3..=5 => "Adept",
            6..=9 => "Coilwright",
            _ => "Master of Coils",
        }
    }

    /// Why `ability` cannot be cast at `body_len`, if it cannot.
    #[must_use]
    pub fn denial(&self, ability: CoilAbility, body_len: usize) -> Option<CoilDenial> {
        if ability == CoilAbility::CoilGuard && self.guard_active() {
            return Some(CoilDenial::AlreadyGuarded);
        }
        if ability == CoilAbility::ShedSkin && self.phase_active() {
            return Some(CoilDenial::AlreadyPhasing);
        }
        let ticks_left = self.cooldown_left(ability);
        if ticks_left > 0 {
            return Some(CoilDenial::CoolingDown { ticks_left });
        }
        if body_len < ability.min_body() {
            return Some(CoilDenial::TooShort {
                needed: ability.min_body(),
                have: body_len,
            });
        }
        None
    }

    /// Whether `ability` can be cast at `body_len` right now.
    #[must_use]
    pub fn can_cast(&self, ability: CoilAbility, body_len: usize) -> bool {
        self.denial(ability, body_len).is_none()
    }

    /// Cast a verb. The caller spends the segments off the tail;
    /// this records the cast, starts timers/cooldowns, and returns
    /// the segment cost to spend.
    ///
    /// # Errors
    ///
    /// Returns the [`CoilDenial`] explaining why the cast was refused
    /// (too short, cooling down, already guarded/phasing).
    pub fn cast(
        &mut self,
        ability: CoilAbility,
        body_len: usize,
    ) -> Result<usize, CoilDenial> {
        if let Some(denial) = self.denial(ability, body_len) {
            return Err(denial);
        }
        self.cooldowns[ability.level() as usize] = ability.cooldown();
        self.segments_spent = self
            .segments_spent
            .saturating_add(u32::try_from(ability.cost()).unwrap_or(u32::MAX));
        match ability {
            CoilAbility::CoilGuard => {
                self.guard_ticks = GUARD_TICKS;
                self.guards_cast = self.guards_cast.saturating_add(1);
            },
            CoilAbility::TailLash => {
                self.lashes_cast = self.lashes_cast.saturating_add(1);
            },
            CoilAbility::ShedSkin => {
                self.phase_ticks = PHASE_TICKS;
                self.sheds_cast = self.sheds_cast.saturating_add(1);
            },
        }
        Ok(ability.cost())
    }

    /// Leave a husk where the body was when the skin was shed.
    pub fn leave_husk(&mut self, body: &[Point]) {
        self.husk = body.to_vec();
        self.husk_ticks = HUSK_TICKS;
    }

    /// A fatal blow landed. If the guard is armed it shatters and
    /// absorbs the blow: returns the points the save pays, grants
    /// phasing for the recoil, and disarms. `None` means death lands.
    pub fn absorb_death(&mut self) -> Option<u32> {
        if !self.guard_active() {
            return None;
        }
        self.guard_ticks = 0;
        self.phase_ticks = self.phase_ticks.max(PHASE_TICKS);
        self.guard_saves = self.guard_saves.saturating_add(1);
        self.points_total = self.points_total.saturating_add(GUARD_SAVE_POINTS);
        Some(GUARD_SAVE_POINTS)
    }

    /// Record what a Tail Lash actually hit; returns points paid.
    pub const fn record_lash(&mut self, rivals_hit: u32, cleared: u32, bosses_hit: u32) -> u32 {
        self.lash_rivals_hit = self.lash_rivals_hit.saturating_add(rivals_hit);
        self.lash_cleared = self.lash_cleared.saturating_add(cleared);
        self.lash_bosses_hit = self.lash_bosses_hit.saturating_add(bosses_hit);
        let points = rivals_hit
            .saturating_mul(LASH_RIVAL_POINTS)
            .saturating_add(cleared.saturating_mul(LASH_CLEAR_POINTS));
        self.points_total = self.points_total.saturating_add(points);
        points
    }

    /// Cells in a Tail Lash arc around `tail` (Manhattan radius
    /// [`LASH_RADIUS`], tail cell itself excluded), clipped to the
    /// board interior.
    #[must_use]
    pub fn lash_cells(tail: Point, width: u16, height: u16) -> Vec<Point> {
        let mut cells = Vec::new();
        for dy in -LASH_RADIUS..=LASH_RADIUS {
            for dx in -LASH_RADIUS..=LASH_RADIUS {
                if dx == 0 && dy == 0 {
                    continue;
                }
                if dx.abs() + dy.abs() > LASH_RADIUS {
                    continue;
                }
                let x = i32::from(tail.x) + dx;
                let y = i32::from(tail.y) + dy;
                if x <= 0 || y <= 0 {
                    continue;
                }
                let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) else {
                    continue;
                };
                if x >= width.saturating_sub(1) || y >= height.saturating_sub(1) {
                    continue;
                }
                cells.push(Point { x, y });
            }
        }
        cells
    }

    /// One simulation tick: timers and cooldowns run down.
    pub fn tick(&mut self) -> Vec<CoilEvent> {
        let mut events = Vec::new();
        if self.guard_ticks > 0 {
            self.guard_ticks -= 1;
            if self.guard_ticks == 0 {
                events.push(CoilEvent::GuardExpired);
            }
        }
        if self.phase_ticks > 0 {
            self.phase_ticks -= 1;
            if self.phase_ticks == 0 {
                events.push(CoilEvent::PhaseExpired);
            }
        }
        if self.husk_ticks > 0 {
            self.husk_ticks -= 1;
            if self.husk_ticks == 0 {
                self.husk.clear();
                events.push(CoilEvent::HuskDissolved);
            }
        }
        for ability in CoilAbility::ALL {
            let slot = &mut self.cooldowns[ability.level() as usize];
            if *slot > 0 {
                *slot -= 1;
                if *slot == 0 {
                    events.push(CoilEvent::AbilityReady { ability });
                }
            }
        }
        events
    }

    /// Always-visible HUD label: the three verbs, their keys and
    /// segment costs, and what is armed/cooling right now. The verbs
    /// must be discoverable before the moment they would save you.
    #[must_use]
    pub fn hud_label(&self, body_len: usize) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.guard_active() {
            parts.push(format!("GUARD {}t", self.guard_ticks));
        }
        if self.phase_active() {
            parts.push(format!("PHASE {}t", self.phase_ticks));
        }
        for ability in CoilAbility::ALL {
            let left = self.cooldown_left(ability);
            if left > 0 {
                parts.push(format!("[{}]{} {left}t", ability.key(), ability.short_name()));
            } else if body_len >= ability.min_body() {
                parts.push(format!(
                    "[{}]{} {}seg",
                    ability.key(),
                    ability.short_name(),
                    ability.cost()
                ));
            } else {
                parts.push(format!(
                    "[{}]{} len{}+",
                    ability.key(),
                    ability.short_name(),
                    ability.min_body()
                ));
            }
        }
        format!("◎ {}", parts.join(" · "))
    }

    /// Game-over summary lines (empty when no verb was ever cast).
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.casts() == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Coilcraft {}: {} casts, {} segments spent, {} pts",
            self.rank(),
            self.casts(),
            self.segments_spent,
            self.points_total
        )];
        if self.guards_cast > 0 {
            lines.push(format!(
                "Coil Guard x{} ({} fatal blows absorbed)",
                self.guards_cast, self.guard_saves
            ));
        }
        if self.lashes_cast > 0 {
            lines.push(format!(
                "Tail Lash x{} ({} rivals maimed, {} tiles shattered, {} bosses hit)",
                self.lashes_cast, self.lash_rivals_hit, self.lash_cleared,
                self.lash_bosses_hit
            ));
        }
        if self.sheds_cast > 0 {
            lines.push(format!("Shed Skin x{} (husks left behind)", self.sheds_cast));
        }
        lines
    }
}
