//! Digestion Engine: eating is visible on the body, and a meal
//! is not finished when it is swallowed.
//!
//! Playtest evidence (2026-12-27, headless autopilot, release,
//! 20000 ticks x 3 seeds): `SinglePlayer` seed 1 ended
//! `GameOver` after 470 ticks with 17 food, score 1075, grade
//! D — and the score ledger shows why eating feels weightless:
//! food paid 81 of those points while pickups paid 516. Seed 2
//! is the same shape (303 ticks, 1255 points, food ledger 112
//! against pickup 818). Eating — the core verb of Snake — is
//! roughly 7% of the score and, worse, it is *invisible*: the
//! head crosses a point, a number ticks up, and the body looks
//! exactly as it did before. Every other system (forage, hunt,
//! territory, season) leaves a mark on the board; a meal leaves
//! nothing on the snake that ate it.
//!
//! The Digestion Engine gives every meal a body:
//!
//! * **Every eat becomes a bolus.** Plain food, bonus food,
//!   ripe and golden forage, and hunt catches each enter the
//!   gut at the neck as a swollen segment carrying its kind and
//!   value, rendered as a distinct glyph and color per kind,
//!   sized by value, in terminal, web, and screenshot. The
//!   largest bolus carries a soft light, so a feast glows
//!   through the body that is carrying it.
//! * **Peristalsis moves the meal tail-ward.** Boluses travel
//!   segment by segment at a steady rate; sprinting and higher
//!   Momentum tiers hurry the gut, so running a meal down is a
//!   real verb. When a bolus reaches the tail it digests:
//!   stamina refuels, the Reflex meter charges a little, and
//!   the tail pops with particles and a chime.
//! * **Digestions chain.** Meals that finish close together
//!   build a digestion chain; from the third link the chain
//!   pays escalating bonus points into the Food ledger (new
//!   points only — eat scoring itself is untouched), pitched
//!   higher with every link. Eating in a steady rhythm, so the
//!   gut delivers in a steady rhythm, is now a scoring skill.
//! * **The gut has a capacity.** It holds `length / 3 + 2`
//!   boluses comfortably. Gorge past that and the snake is
//!   Stuffed: peristalsis slows to a crawl, the HUD warns, and
//!   chain bonuses halve. Pacing a feast against gorging it is
//!   a routing decision, not a reflex.
//! * **Death spills the undigested.** Boluses still in the gut
//!   when a life ends spill into the Remnant legacy as extra
//!   shards where the body fell (or are mourned as a lost meal
//!   when the body was too short to crystallise). Coilcraft
//!   segment spends clamp the gut honestly: boluses beyond the
//!   new tail are dropped with a popup, never left floating
//!   past the body, and a guard-shatter recoil mirrors bolus
//!   depths with the reversed body.
//! * **`O` toggles gut view**: boluses render at full
//!   saturation with kind glyphs and the HUD spells out the
//!   gut's contents, next digest, and chain. The plain HUD
//!   segment is always visible while supported, so the meal
//!   pipeline is discoverable before it matters.
//!
//! Pure deterministic arithmetic — no RNG stream at all — so
//! seeded runs and replays stay seeded. Academy lessons are
//! gated out, and the chain bonus additionally requires a body
//! of at least [`DIGESTION_BONUS_MIN_BODY`] at digest time, so
//! staged short-snake tests keep their exact scores.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::{Game, GameMode, GameState, MomentumTier};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Gut ticks a meal spends crossing one segment at cruise.
///
/// A meal's journey is fixed when swallowed
/// (`(body_len - 1) * GUT_TICKS_PER_SEGMENT`), so growing a
/// longer tail never pushes dinner further away — the first
/// cut stored depth-from-head and a regularly eating snake
/// outgrew its own gut, digesting almost nothing.
pub const GUT_TICKS_PER_SEGMENT: u32 = 7;
/// Cruise peristalsis: one milli-tick of gut age per tick,
/// stored in thousandths so effort multipliers stay exact.
pub const PERISTALSIS_BASE_MILLI: u32 = 1000;
/// Peristalsis while sprinting: running hurries the gut.
pub const PERISTALSIS_SPRINT_MILLI: u32 = 1600;
/// Peristalsis at Momentum Surge.
pub const PERISTALSIS_SURGE_MILLI: u32 = 2000;
/// Peristalsis at Momentum Overdrive: the gut is a conveyor.
pub const PERISTALSIS_OVERDRIVE_MILLI: u32 = 2500;
/// Slowest peristalsis ever gets, even stuffed: the gut never
/// fully stops, it just complains.
pub const PERISTALSIS_MIN_MILLI: u32 = 400;
/// Ticks between digestions that still chain: meals finishing
/// inside this window build the chain, outside it the chain
/// restarts at one.
pub const DIGESTION_CHAIN_WINDOW_TICKS: u64 = 35;
/// Chain length at which bonus points start paying.
pub const DIGESTION_CHAIN_BONUS_AT: u32 = 3;
/// Body length required at digest time for the chain bonus, so
/// staged short-snake tests keep exact scores.
pub const DIGESTION_BONUS_MIN_BODY: usize = 7;
/// Most bonus points one digestion can pay, however long the
/// chain or rich the meal.
pub const DIGESTION_BONUS_CAP: u32 = 14;
/// Most undigested boluses death can spill into remnant shards.
pub const DIGESTION_SPILL_MAX_SHARDS: usize = 3;

/// What a bolus was before it was swallowed. Kinds bend the
/// glyph, color, and audio pitch, so the gut reads at a glance:
/// green meals, magenta feasts, golden forage, warm prey.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BolusKind {
    /// Plain food: the staple meal.
    Food,
    /// Bonus food: the magenta feast.
    Bonus,
    /// Ripe forage harvested off the floor.
    Forage,
    /// Golden forage: the gilded mouthful.
    Golden,
    /// A hunt catch, still warm.
    Prey,
}

impl BolusKind {
    /// Every kind, for staging and tests.
    pub const ALL: [Self; 5] = [
        Self::Food,
        Self::Bonus,
        Self::Forage,
        Self::Golden,
        Self::Prey,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Food => "FOOD",
            Self::Bonus => "BONUS",
            Self::Forage => "FORAGE",
            Self::Golden => "GOLDEN",
            Self::Prey => "PREY",
        }
    }

    /// Lowercase name for narration and HUD prose.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::Bonus => "bonus food",
            Self::Forage => "ripe forage",
            Self::Golden => "golden forage",
            Self::Prey => "prey",
        }
    }

    /// Swollen-segment glyph; shape carries the kind without
    /// color, so the gut reads in monochrome too.
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Food => '\u{25cf}',
            Self::Bonus => '\u{25c6}',
            Self::Forage => '\u{25cd}',
            Self::Golden => '\u{2726}',
            Self::Prey => '\u{2b22}',
        }
    }

    /// Kind color (r, g, b) for renderers.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Food => (120, 255, 140),
            Self::Bonus => (255, 110, 230),
            Self::Forage => (150, 235, 120),
            Self::Golden => (255, 215, 80),
            Self::Prey => (255, 170, 95),
        }
    }

    /// Terminal popup/particle color for the kind.
    #[must_use]
    pub const fn term_color(self) -> crate::color::Color {
        match self {
            Self::Food | Self::Forage => crate::color::Color::Green,
            Self::Bonus => crate::color::Color::Magenta,
            Self::Golden | Self::Prey => crate::color::Color::Yellow,
        }
    }

    /// 0..=4, for audio pitch: richer meals gulp deeper.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Food => 0,
            Self::Forage => 1,
            Self::Bonus => 2,
            Self::Golden => 3,
            Self::Prey => 4,
        }
    }
}

/// One swallowed meal travelling the gut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bolus {
    pub kind: BolusKind,
    /// Points the meal paid when eaten; sizes the swelling and
    /// scales the digestion payout.
    pub value: u32,
    /// Gut age in milli-ticks; digests at `journey_milli`.
    pub age_milli: u32,
    /// Journey length in milli-ticks, fixed at swallow time
    /// from the body length then, so growth cannot delay it.
    pub journey_milli: u32,
    /// Engine tick the meal was swallowed, for gut-view age.
    pub eaten_tick: u64,
}

impl Bolus {
    /// A fresh bolus at the neck of a `body_len` snake.
    #[must_use]
    pub const fn new(
        kind: BolusKind,
        value: u32,
        body_len: usize,
        eaten_tick: u64,
    ) -> Self {
        let segments = if body_len > 1 { body_len - 1 } else { 1 };
        #[expect(
            clippy::cast_possible_truncation,
            reason = "body length is bounded by the board"
        )]
        let journey_milli =
            segments as u32 * GUT_TICKS_PER_SEGMENT * 1000;
        Self {
            kind,
            value,
            age_milli: 0,
            journey_milli,
            eaten_tick,
        }
    }

    /// Journey progress in permille (0 = neck, 1000 = tail).
    #[must_use]
    pub const fn progress_permille(&self) -> u32 {
        if self.journey_milli == 0 {
            return 1000;
        }
        let progress = self.age_milli.saturating_mul(1000) / self.journey_milli;
        if progress > 1000 { 1000 } else { progress }
    }

    /// Body segment index the swelling renders on for a
    /// `body_len` snake (0 = head; boluses never render on the
    /// head itself, and never past the tail).
    #[must_use]
    pub const fn segment(&self, body_len: usize) -> usize {
        if body_len <= 2 {
            return 1;
        }
        let span = body_len - 2;
        let segment =
            1 + (self.progress_permille() as usize * span) / 1000;
        if segment >= body_len {
            body_len - 1
        } else {
            segment
        }
    }

    /// Render swell 0..=1: richer meals bulge more, saturating
    /// so a fawn does not swallow the whole ribbon.
    #[must_use]
    pub fn swell(&self) -> f32 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "meal values are small integers"
        )]
        let share = (self.value as f32 / 120.0).min(1.0);
        0.35f32.mul_add(share, 0.45)
    }

    /// Sprint stamina digesting this meal refuels.
    #[must_use]
    pub fn stamina(&self) -> f32 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "meal values are small integers"
        )]
        let rich = self.value as f32 / 30.0;
        (1.5 + rich).min(6.0)
    }
}

/// What swallowing a meal did to the gut, for the game layer's
/// audio/popup/narration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swallow {
    pub bolus: Bolus,
    /// Boluses in the gut after this meal.
    pub gut: usize,
    /// Comfortable capacity at the current body length.
    pub capacity: usize,
    /// True when this meal pushed the gut over capacity (the
    /// transition into Stuffed, not every stuffed meal).
    pub became_stuffed: bool,
    /// True while the gut is over capacity after this meal.
    pub stuffed: bool,
}

/// A meal finishing its journey: the game layer pays the bonus
/// (into the Food ledger), refuels, and celebrates at the tail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Digested {
    pub bolus: Bolus,
    /// Digestion chain length including this meal.
    pub chain: u32,
    /// Bonus points earned (0 below the chain/body gates).
    pub bonus: u32,
    /// Sprint stamina to refuel.
    pub stamina: f32,
    /// Reflex charge to grant.
    pub reflex: f32,
    /// True when the gut was stuffed as this meal landed, so
    /// the bonus was halved.
    pub stuffed: bool,
}

/// The undigested gut at death: what spilled, and what it was
/// worth, so the remnant legacy and the summary can mourn it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GutSpill {
    /// Spilled boluses, richest first (the shard candidates).
    pub boluses: Vec<Bolus>,
    /// Total points those meals had paid when eaten.
    pub value: u32,
}

impl GutSpill {
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.boluses.is_empty()
    }
}

/// The whole digestion state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DigestionEngine {
    /// Gut view highlighted (`O` toggles). Survives reset.
    pub gut_view: bool,
    /// Meals currently travelling, oldest first.
    pub boluses: Vec<Bolus>,
    /// Engine ticks this run (chain timing; never wall clock).
    pub ticks: u64,
    /// Peristalsis rate as of the last tick, for HUD ETA.
    pub last_rate_milli: u32,
    /// Body length as of the last tick, for HUD capacity.
    pub last_body_len: usize,
    /// Current digestion chain (meals finished in rhythm).
    pub chain: u32,
    /// Engine tick of the last digestion, for the chain window.
    pub last_digest_tick: Option<u64>,
    /// True while the gut is over capacity.
    pub stuffed: bool,
    pub eaten: u32,
    pub eaten_food: u32,
    pub eaten_bonus: u32,
    pub eaten_forage: u32,
    pub eaten_golden: u32,
    pub eaten_prey: u32,
    pub digested: u32,
    pub best_chain: u32,
    pub bonus_total: u32,
    pub best_bonus: u32,
    pub stuffed_ticks: u64,
    pub stuffed_events: u32,
    pub peak_gut: usize,
    pub spilled: u32,
    pub spilled_value: u32,
    pub spill_shards: u32,
    pub dropped: u32,
    pub toggles: u32,
}

impl Default for DigestionEngine {
    fn default() -> Self {
        Self {
            gut_view: false,
            boluses: Vec::new(),
            ticks: 0,
            last_rate_milli: PERISTALSIS_BASE_MILLI,
            last_body_len: 0,
            chain: 0,
            last_digest_tick: None,
            stuffed: false,
            eaten: 0,
            eaten_food: 0,
            eaten_bonus: 0,
            eaten_forage: 0,
            eaten_golden: 0,
            eaten_prey: 0,
            digested: 0,
            best_chain: 0,
            bonus_total: 0,
            best_bonus: 0,
            stuffed_ticks: 0,
            stuffed_events: 0,
            peak_gut: 0,
            spilled: 0,
            spilled_value: 0,
            spill_shards: 0,
            dropped: 0,
            toggles: 0,
        }
    }
}

impl DigestionEngine {
    /// Modes where the floor is a shared arena (same set as the
    /// Hunt prey and Season sky).
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run; the gut-view preference stays.
    pub fn reset(&mut self) {
        let gut_view = self.gut_view;
        *self = Self::default();
        self.gut_view = gut_view;
    }

    /// Toggle gut view (`O`). Returns the new state.
    pub const fn toggle_gut_view(&mut self) -> bool {
        self.gut_view = !self.gut_view;
        self.toggles = self.toggles.saturating_add(1);
        self.gut_view
    }

    /// Comfortable gut capacity for a body: one bolus per three
    /// segments, plus two, so a young snake can still feast a
    /// little before it is stuffed.
    #[must_use]
    pub const fn capacity(body_len: usize) -> usize {
        body_len / 3 + 2
    }

    /// True when `gut` boluses overfill a `body_len` snake.
    #[must_use]
    pub const fn is_stuffed(gut: usize, body_len: usize) -> bool {
        gut > Self::capacity(body_len)
    }

    /// Peristalsis rate for the current effort: sprinting and
    /// Momentum tiers hurry the gut; a stuffed gut crawls at
    /// half rate (never below the floor).
    #[must_use]
    pub const fn peristalsis_milli(
        sprinting: bool,
        tier: MomentumTier,
        stuffed: bool,
    ) -> u32 {
        let rate = match tier {
            MomentumTier::Overdrive => PERISTALSIS_OVERDRIVE_MILLI,
            MomentumTier::Surge => PERISTALSIS_SURGE_MILLI,
            MomentumTier::Cruise if sprinting => PERISTALSIS_SPRINT_MILLI,
            MomentumTier::Cruise => PERISTALSIS_BASE_MILLI,
        };
        if stuffed {
            let halved = rate / 2;
            if halved < PERISTALSIS_MIN_MILLI {
                PERISTALSIS_MIN_MILLI
            } else {
                halved
            }
        } else {
            rate
        }
    }

    /// Chain bonus for a digestion: escalating from the third
    /// link, scaled by the meal's value, capped, halved while
    /// stuffed, and gated on a body long enough that staged
    /// short-snake tests keep exact scores. New points only —
    /// eat scoring is never touched.
    #[must_use]
    pub const fn chain_bonus(
        chain: u32,
        value: u32,
        body_len: usize,
        stuffed: bool,
    ) -> u32 {
        if chain < DIGESTION_CHAIN_BONUS_AT
            || body_len < DIGESTION_BONUS_MIN_BODY
        {
            return 0;
        }
        // Escalation saturates fast: playtest chains ran to
        // x27+ (digestions land every ~20 ticks in a rhythm),
        // and a linear link paid the cap on every meal —
        // 32% of the score. A long chain should feel rich,
        // not replace the game.
        let link = chain - (DIGESTION_CHAIN_BONUS_AT - 1);
        let capped_link = if link > 7 { 7 } else { link };
        let mut bonus = (1 + capped_link).saturating_add(value / 40);
        if bonus > DIGESTION_BONUS_CAP {
            bonus = DIGESTION_BONUS_CAP;
        }
        if stuffed {
            bonus /= 2;
        }
        bonus
    }

    /// Reflex charge a digestion grants: a little, more as the
    /// chain climbs, capped so the gut cannot arm the dodge
    /// alone.
    #[must_use]
    pub fn reflex_fill(chain: u32) -> f32 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "chain lengths are small integers"
        )]
        let climb = chain.min(5) as f32 * 0.2;
        0.8 + climb
    }

    /// Swallow a meal: a bolus enters at the neck carrying its
    /// kind and value. Returns what the swallow did to the gut
    /// (including the Stuffed transition, if this meal caused
    /// it).
    pub fn swallow(
        &mut self,
        kind: BolusKind,
        value: u32,
        body_len: usize,
    ) -> Swallow {
        let bolus = Bolus::new(kind, value, body_len, self.ticks);
        self.boluses.push(bolus);
        self.eaten = self.eaten.saturating_add(1);
        match kind {
            BolusKind::Food => {
                self.eaten_food = self.eaten_food.saturating_add(1);
            }
            BolusKind::Bonus => {
                self.eaten_bonus = self.eaten_bonus.saturating_add(1);
            }
            BolusKind::Forage => {
                self.eaten_forage = self.eaten_forage.saturating_add(1);
            }
            BolusKind::Golden => {
                self.eaten_golden = self.eaten_golden.saturating_add(1);
            }
            BolusKind::Prey => {
                self.eaten_prey = self.eaten_prey.saturating_add(1);
            }
        }
        self.peak_gut = self.peak_gut.max(self.boluses.len());
        self.last_body_len = body_len;
        let capacity = Self::capacity(body_len);
        let stuffed = Self::is_stuffed(self.boluses.len(), body_len);
        let became_stuffed = stuffed && !self.stuffed;
        if became_stuffed {
            self.stuffed_events = self.stuffed_events.saturating_add(1);
        }
        self.stuffed = stuffed;
        Swallow {
            bolus,
            gut: self.boluses.len(),
            capacity,
            became_stuffed,
            stuffed,
        }
    }

    /// One digestion tick: peristalsis carries every bolus
    /// tail-ward; boluses reaching the tail digest (chain,
    /// bonus, stamina, Reflex), and the stuffed state is
    /// re-read against the current body. Boluses stranded past
    /// a shrunken tail digest immediately rather than floating
    /// beyond the body — segment spends clamp separately so
    /// they can narrate the drop.
    pub fn tick(
        &mut self,
        body_len: usize,
        sprinting: bool,
        tier: MomentumTier,
    ) -> Vec<Digested> {
        self.tick_with_thermal(body_len, sprinting, tier, 1000)
    }

    /// One digestion tick at a body-temperature rate
    /// (permille, from the Thermal Engine's zone): a warm
    /// gut runs half again as fast, a torpid gut crawls.
    pub fn tick_with_thermal(
        &mut self,
        body_len: usize,
        sprinting: bool,
        tier: MomentumTier,
        thermal_permille: u32,
    ) -> Vec<Digested> {
        self.ticks = self.ticks.saturating_add(1);
        self.last_body_len = body_len;
        self.stuffed = Self::is_stuffed(self.boluses.len(), body_len);
        if self.stuffed {
            self.stuffed_ticks = self.stuffed_ticks.saturating_add(1);
        }
        let rate = Self::peristalsis_milli(sprinting, tier, self.stuffed)
            * thermal_permille.clamp(100, 2000)
            / 1000;
        self.last_rate_milli = rate;
        // A chain gone quiet expires where the HUD can see it.
        if let Some(last) = self.last_digest_tick
            && self.ticks.saturating_sub(last)
                > DIGESTION_CHAIN_WINDOW_TICKS
        {
            self.chain = 0;
        }
        if body_len < 2 {
            return Vec::new();
        }
        let mut finished = Vec::new();
        let mut travelling = Vec::with_capacity(self.boluses.len());
        for mut bolus in self.boluses.drain(..) {
            bolus.age_milli = bolus.age_milli.saturating_add(rate);
            if bolus.age_milli >= bolus.journey_milli {
                finished.push(bolus);
            } else {
                travelling.push(bolus);
            }
        }
        self.boluses = travelling;
        // Most-progressed meal digests first, so a same-tick
        // pair chains in the order the gut delivered it.
        finished.sort_by_key(|bolus| {
            std::cmp::Reverse(bolus.progress_permille())
        });
        let stuffed = self.stuffed;
        finished
            .into_iter()
            .map(|bolus| self.digest(bolus, body_len, stuffed))
            .collect()
    }

    /// Record one digestion: chain bookkeeping and payout.
    fn digest(
        &mut self,
        bolus: Bolus,
        body_len: usize,
        stuffed: bool,
    ) -> Digested {
        let chained = self.last_digest_tick.is_some_and(|last| {
            self.ticks.saturating_sub(last)
                <= DIGESTION_CHAIN_WINDOW_TICKS
        });
        self.chain = if chained { self.chain + 1 } else { 1 };
        self.last_digest_tick = Some(self.ticks);
        self.best_chain = self.best_chain.max(self.chain);
        self.digested = self.digested.saturating_add(1);
        let payout =
            Self::chain_bonus(self.chain, bolus.value, body_len, stuffed);
        self.bonus_total = self.bonus_total.saturating_add(payout);
        self.best_bonus = self.best_bonus.max(payout);
        Digested {
            bolus,
            chain: self.chain,
            bonus: payout,
            stamina: bolus.stamina(),
            reflex: Self::reflex_fill(self.chain),
            stuffed,
        }
    }

    /// Drop boluses that were travelling in the segments a
    /// Coilcraft spend just removed (`old_len` -> `new_len`):
    /// a meal past the new tail's share of the journey drops,
    /// survivors keep their progress.
    pub fn clamp_to_body(
        &mut self,
        old_len: usize,
        new_len: usize,
    ) -> Vec<Bolus> {
        if old_len == 0 || new_len >= old_len {
            return Vec::new();
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "body length is bounded by the board"
        )]
        let limit_permille = (new_len as u32 * 1000) / old_len as u32;
        let mut dropped = Vec::new();
        self.boluses.retain(|bolus| {
            if bolus.progress_permille() >= limit_permille {
                dropped.push(*bolus);
                false
            } else {
                true
            }
        });
        self.dropped =
            self.dropped.saturating_add(u32::try_from(dropped.len()).unwrap_or(0));
        self.stuffed = Self::is_stuffed(self.boluses.len(), new_len);
        dropped
    }

    /// Mirror bolus progress for a reversed body (Coil Guard
    /// shatter recoil): a meal near the old tail is near the
    /// new head, exactly where the reversed gut puts it.
    pub fn mirror(&mut self, _body_len: usize) {
        for bolus in &mut self.boluses {
            bolus.age_milli =
                bolus.journey_milli.saturating_sub(bolus.age_milli);
        }
    }

    /// Death: the undigested gut spills. Returns the spilled
    /// meals richest-first and empties the gut; the chain dies
    /// with the life. Run totals keep the loss on the record.
    pub fn spill(&mut self) -> GutSpill {
        let mut boluses = std::mem::take(&mut self.boluses);
        boluses.sort_by_key(|bolus| std::cmp::Reverse(bolus.value));
        let value = boluses.iter().map(|bolus| bolus.value).sum();
        self.spilled =
            self.spilled.saturating_add(u32::try_from(boluses.len()).unwrap_or(0));
        self.spilled_value = self.spilled_value.saturating_add(value);
        self.chain = 0;
        self.last_digest_tick = None;
        self.stuffed = false;
        GutSpill { boluses, value }
    }

    /// The bolus swelling segment `index`, if any (richest wins
    /// a shared segment, so the feast shows through).
    #[must_use]
    pub fn bolus_at_segment(
        &self,
        index: usize,
        body_len: usize,
    ) -> Option<Bolus> {
        self.boluses
            .iter()
            .filter(|bolus| bolus.segment(body_len) == index)
            .max_by_key(|bolus| bolus.value)
            .copied()
    }

    /// The largest meal in the gut, for the body light.
    #[must_use]
    pub fn largest(&self) -> Option<Bolus> {
        self.boluses.iter().max_by_key(|bolus| bolus.value).copied()
    }

    /// Ticks until the next digestion at the current rate, if
    /// the gut is carrying anything.
    #[must_use]
    pub fn next_digest_eta(&self) -> Option<u32> {
        let rate = self.last_rate_milli.max(1);
        self.boluses
            .iter()
            .map(|bolus| {
                bolus
                    .journey_milli
                    .saturating_sub(bolus.age_milli)
                    .div_ceil(rate)
            })
            .min()
    }

    /// True while a digestion chain is live (HUD priority).
    #[must_use]
    pub const fn chain_live(&self) -> bool {
        self.chain >= 2
    }

    /// Digester rank from meals finished, best chain, and
    /// bonus banked, for the summary.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match (self.digested, self.best_chain) {
            (0, _) => "Empty Stomach",
            (1..=4, _) => "Nibbler",
            (5..=11, 0..=2) => "Steady Gut",
            (5..=11, _) => "Chain Digester",
            (12..=24, 0..=4) => "Peristalsis Pro",
            (12..=24, _) => "Gut Conveyor",
            _ => "The Second Stomach",
        }
    }

    /// HUD fragment, e.g. `◎ gut 3/7 · digest 42t · chain x2
    /// [O]`. Always non-empty while supported, so the meal
    /// pipeline is discoverable; stuffed warns in words, and
    /// gut view spells out the contents.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let capacity = Self::capacity(self.last_body_len);
        let mut label = if self.stuffed {
            format!(
                "\u{25ce} STUFFED {}/{}",
                self.boluses.len(),
                capacity
            )
        } else {
            format!("\u{25ce} gut {}/{}", self.boluses.len(), capacity)
        };
        if let Some(eta) = self.next_digest_eta() {
            let _ = write!(label, " · digest {eta}t");
        }
        if self.chain_live() {
            let _ = write!(label, " · chain x{}", self.chain);
        }
        if self.gut_view {
            if self.boluses.is_empty() {
                label.push_str(" · empty");
            } else {
                let kinds: Vec<String> = self
                    .boluses
                    .iter()
                    .map(|bolus| {
                        format!(
                            "{}{}",
                            bolus.kind.glyph(),
                            bolus.segment(self.last_body_len)
                        )
                    })
                    .collect();
                let _ = write!(label, " · {}", kinds.join(" "));
            }
        }
        label.push_str(" [O]");
        label
    }

    /// Game-over summary lines. Empty when nothing was ever
    /// swallowed: a quiet run stays quiet.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.eaten == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Digestion {}: {} meal(s) swallowed ({} food, {} bonus, {} forage, {} golden, {} prey), {} digested, best chain x{}, chain bonus {} pts",
            self.rank(),
            self.eaten,
            self.eaten_food,
            self.eaten_bonus,
            self.eaten_forage,
            self.eaten_golden,
            self.eaten_prey,
            self.digested,
            self.best_chain,
            self.bonus_total,
        )];
        if self.stuffed_events > 0 || self.spilled > 0 || self.dropped > 0 {
            lines.push(format!(
                "Gut ledger: stuffed {} time(s) for {}t (peak gut {}), {} undigested meal(s) spilled at death ({} pts of food, {} shard(s) left), {} dropped to segment spends",
                self.stuffed_events,
                self.stuffed_ticks,
                self.peak_gut,
                self.spilled,
                self.spilled_value,
                self.spill_shards,
                self.dropped,
            ));
        }
        lines
    }
}

impl Game {
    /// Toggle gut view (`O`), with the usual audio + narration
    /// + chat confirmation.
    pub fn toggle_gut_view(&mut self) -> bool {
        let view = self.digestion.toggle_gut_view();
        self.emit_audio(AudioEvent::Digestion {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Digestion,
            if view {
                format!(
                    "Gut view on: {} meal(s) travelling the body, highlighted by kind",
                    self.digestion.boluses.len()
                )
            } else {
                "Gut view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Digestion: gut view {} (O toggles; meals travel the body and digest at the tail).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Green,
        ));
        view
    }

    /// A meal was swallowed at `at`: if it was the player's own
    /// head on a supported board (never a companion, rival, or
    /// player 2 sharing the eat code), a bolus enters the gut
    /// with a gulp. Gorging past capacity warns once, in
    /// words, at the moment it happens.
    pub(crate) fn note_swallow(
        &mut self,
        kind: BolusKind,
        value: u32,
        at: Point,
    ) {
        // Plain/bonus food is processed before the head moves
        // onto it, so the player's meal lands on or beside the
        // head; a companion or player 2 sharing the eat code is
        // excluded by identity, not distance.
        let head = self.snake.head();
        let own_meal = at == head
            || at.x.abs_diff(head.x) + at.y.abs_diff(head.y) == 1;
        let companion_meal =
            self.companion.as_ref().is_some_and(|comp| comp.position == at)
                && at != head;
        let player2_meal = self
            .player2
            .as_ref()
            .is_some_and(|p2| p2.head() == at)
            && at != head;
        if !DigestionEngine::mode_supported(self.mode)
            || self.academy.is_active()
            || !own_meal
            || companion_meal
            || player2_meal
        {
            return;
        }
        let swallow =
            self.digestion
                .swallow(kind, value, self.snake.body.len());
        self.emit_audio(AudioEvent::Digestion {
            moment: 0,
            detail: kind.level(),
        });
        if swallow.became_stuffed {
            let head = self.snake.head();
            self.emit_audio(AudioEvent::Digestion {
                moment: 2,
                detail: kind.level(),
            });
            self.spawn_floating_text(
                f32::from(head.x),
                f32::from(head.y.saturating_sub(1)),
                format!(
                    "STUFFED {}/{} — GUT SLOWED",
                    swallow.gut, swallow.capacity
                ),
                crate::color::Color::Yellow,
            );
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Digestion,
                format!(
                    "Stuffed: {} meals in a gut that holds {}; peristalsis slows and chain bonuses halve until it clears",
                    swallow.gut, swallow.capacity
                ),
            );
        }
    }

    /// Digestion tick (see `digestion.rs`): peristalsis carries
    /// the gut tail-ward at the current effort; finished meals
    /// pay their chain bonus into the Food ledger, refuel
    /// stamina, charge Reflex, and pop at the tail.
    pub(crate) fn update_digestion(&mut self) {
        if self.state != GameState::Playing
            || !DigestionEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        let body_len = self.snake.body.len();
        let sprinting = self.momentum.sprinting || self.is_sprinting;
        let tier = self.momentum.tier;
        let finished = self.digestion.tick_with_thermal(
            body_len,
            sprinting,
            tier,
            self.thermal.zone.digestion_permille(),
        );
        if finished.is_empty() {
            return;
        }
        let tail = self
            .snake
            .body
            .back()
            .copied()
            .unwrap_or_else(|| self.snake.head());
        let (tx, ty) = (f32::from(tail.x), f32::from(tail.y));
        for digested in finished {
            if digested.bonus > 0 {
                self.score = self.score.saturating_add(digested.bonus);
                self.director
                    .award(super::ScoreSource::Food, digested.bonus);
            }
            if let Some(event) = self.momentum.refuel(digested.stamina) {
                self.handle_momentum_events(vec![event]);
            }
            let reflex_full = self.reflex.fill(digested.reflex);
            self.reflex_note_fill(reflex_full);
            self.emit_audio(AudioEvent::Digestion {
                moment: 1,
                detail: u8::try_from(digested.chain.min(9)).unwrap_or(9),
            });
            let color = digested.bolus.kind.term_color();
            self.spawn_particles(
                tx,
                ty,
                8 + usize::try_from(digested.chain.min(6)).unwrap_or(6) * 3,
                color,
                digested.bolus.kind.glyph(),
            );
            let label = if digested.bonus > 0 {
                format!(
                    "DIGESTED x{} +{}",
                    digested.chain, digested.bonus
                )
            } else if digested.chain >= 2 {
                format!("DIGESTED x{}", digested.chain)
            } else {
                "DIGESTED".to_string()
            };
            self.spawn_floating_text(tx, ty, label, color);
            if digested.chain >= DIGESTION_CHAIN_BONUS_AT
                && digested.bonus > 0
            {
                self.narrate(
                    self.tick_counter,
                    crate::accessibility::AnnouncementKind::Digestion,
                    format!(
                        "Digestion chain x{}: the {} finished for a {}-point bonus{}",
                        digested.chain,
                        digested.bolus.kind.label(),
                        digested.bonus,
                        if digested.stuffed {
                            " (halved: stuffed)"
                        } else {
                            ""
                        },
                    ),
                );
            }
        }
    }

    /// Coilcraft segment spends shorten the tail out from under
    /// the gut: clamp boluses to the new body and narrate any
    /// meal the spend dropped, so the gut never floats past
    /// the snake.
    pub(crate) fn clamp_gut_to_body(&mut self, old_len: usize) {
        if !DigestionEngine::mode_supported(self.mode) {
            return;
        }
        let dropped = self
            .digestion
            .clamp_to_body(old_len, self.snake.body.len());
        if dropped.is_empty() {
            return;
        }
        let tail = self
            .snake
            .body
            .back()
            .copied()
            .unwrap_or_else(|| self.snake.head());
        let value: u32 = dropped.iter().map(|bolus| bolus.value).sum();
        self.spawn_floating_text(
            f32::from(tail.x),
            f32::from(tail.y.saturating_sub(1)),
            format!(
                "GUT CLAMPED: {} MEAL(S) DROPPED",
                dropped.len()
            ),
            crate::color::Color::Yellow,
        );
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Digestion,
            format!(
                "Segment spend dropped {} undigested meal(s) worth {} points from the gut",
                dropped.len(),
                value
            ),
        );
    }

    /// Death spills the undigested gut (see `digestion.rs`):
    /// the richest spilled meals crystallise as extra remnant
    /// shards where their segments fell, when the body left a
    /// legacy at all; otherwise the lost meal is mourned in
    /// narration and the summary. Called from `handle_death`
    /// after the remnant batch exists.
    #[expect(
        clippy::too_many_lines,
        reason = "one death: spill, crystallise, mourn"
    )]
    pub(crate) fn spill_gut_on_death(&mut self, body: &[Point]) {
        if !DigestionEngine::mode_supported(self.mode) {
            return;
        }
        let spill = self.digestion.spill();
        if spill.is_empty() {
            return;
        }
        // Each spilled meal crystallises at its own segment, or
        // the nearest free cell beside it when the remnant
        // sampling already claimed every segment.
        let mut points: Vec<Point> = Vec::new();
        for bolus in spill.boluses.iter().take(DIGESTION_SPILL_MAX_SHARDS) {
            let Some(origin) = body.get(bolus.segment(body.len())).copied() else {
                continue;
            };
            let candidates = [
                origin,
                Point {
                    x: origin.x,
                    y: origin.y.saturating_sub(1),
                },
                Point {
                    x: origin.x,
                    y: origin.y.saturating_add(1),
                },
                Point {
                    x: origin.x.saturating_sub(1),
                    y: origin.y,
                },
                Point {
                    x: origin.x.saturating_add(1),
                    y: origin.y,
                },
            ];
            for point in candidates {
                if point.x == 0
                    || point.y == 0
                    || point.x >= self.width.saturating_sub(1)
                    || point.y >= self.height.saturating_sub(1)
                    || points.contains(&point)
                    || self
                        .remnant
                        .shards
                        .iter()
                        .any(|shard| shard.point == point)
                {
                    continue;
                }
                points.push(point);
                break;
            }
        }
        let shards = if points.is_empty() {
            0
        } else {
            self.remnant.add_spill_shards(&points)
        };
        self.digestion.spill_shards = self
            .digestion
            .spill_shards
            .saturating_add(u32::try_from(shards).unwrap_or(0));
        let head = self.snake.head();
        self.emit_audio(AudioEvent::Digestion {
            moment: 4,
            detail: u8::try_from(spill.boluses.len().min(9)).unwrap_or(9),
        });
        self.spawn_particles(
            f32::from(head.x),
            f32::from(head.y),
            10 + spill.boluses.len() * 4,
            crate::color::Color::Green,
            '\u{25cf}',
        );
        if shards > 0 {
            self.spawn_floating_text(
                f32::from(head.x),
                f32::from(head.y.saturating_sub(1)),
                format!(
                    "LAST MEAL SPILLED: +{shards} SHARD(S)"
                ),
                crate::color::Color::Green,
            );
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Digestion,
                format!(
                    "Death spilled {} undigested meal(s) worth {} points; {} crystallised as extra remnant shards",
                    spill.boluses.len(),
                    spill.value,
                    shards
                ),
            );
        } else {
            self.spawn_floating_text(
                f32::from(head.x),
                f32::from(head.y.saturating_sub(1)),
                "LAST MEAL LOST".to_string(),
                crate::color::Color::Green,
            );
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Digestion,
                format!(
                    "Death spilled {} undigested meal(s) worth {} points; the body was too short to leave them as shards",
                    spill.boluses.len(),
                    spill.value
                ),
            );
        }
    }
}
