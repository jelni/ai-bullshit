//! Decision Deck: banked offers are a hand of cards, not a pile.
//!
//! Playtesting (see `examples/playtest.rs`) showed the old banked-offer
//! queue failing at its one job: seed 1 finished `GameOver` with **nine**
//! offers banked and never opened, player level 6 with zero level-up
//! choices taken. The queue was invisible (`Offers: N (V)`), strictly
//! FIFO, and waiting cost nothing and paid nothing — so the rational
//! move was to forget it existed, and progression never shaped the run.
//!
//! This subsystem turns the queue into a hand you actually play:
//!
//! * Every banked merchant visit / level-up choice is a **card** that
//!   ages through tiers — Fresh -> Ripening -> Golden -> Stale. The HUD
//!   shows the whole hand with tier glyphs, so the decision is visible
//!   at a glance instead of being a count.
//! * Opening a card pays a **dividend** for *when* you open it: Fresh
//!   pays tempo (and builds a tempo streak), Ripening pays more, Golden
//!   pays the jackpot in points/coins/stamina, Stale pays a pittance
//!   and breaks the streak. Wait for gold, or cash tempo now — that is
//!   a real routing decision layered on the run.
//! * The hand is **selectable**: `B` cycles the highlighted card, `V`
//!   opens the selected one. A level-up you need now no longer waits
//!   behind three merchant visits you do not.
//! * The hand has a **limit** ([`DECK_HAND_LIMIT`]). Banking past it
//!   liquidates the oldest card into consolation coins/points with a
//!   loud announcement — offers can never silently pile to nine again.
//! * When the board reads safe and the hand is full-ish, the deck
//!   **prompts** (narration + chime) that this is a good moment to
//!   spend a card, instead of hoping the player remembers `V` exists.
//!
//! Pure arithmetic, no RNG: seeded runs stay seeded. The deck (hand +
//! stats) is persisted in save/history, so a saved run keeps its hand.

use serde::{Deserialize, Serialize};

use super::PendingInterrupt;

/// Maximum cards held at once. Banking past this liquidates the oldest.
pub const DECK_HAND_LIMIT: usize = 5;
/// Age (ticks) at which a Fresh card starts Ripening.
pub const DECK_RIPENING_TICKS: u32 = 120;
/// Age (ticks) at which a Ripening card turns Golden.
pub const DECK_GOLDEN_TICKS: u32 = 360;
/// Age (ticks) at which a Golden card goes Stale.
pub const DECK_STALE_TICKS: u32 = 720;
/// Hand size at which safe-moment prompts start firing.
pub const DECK_PROMPT_HAND: usize = 3;
/// Minimum ticks between safe-moment prompts.
pub const DECK_PROMPT_COOLDOWN: u32 = 300;

/// How ripe a card is. Age is the whole game: each tier pays a
/// different dividend (see [`DeckCard::dividend`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeckTier {
    /// Just banked: opening now pays tempo and builds the streak.
    Fresh,
    /// Settling in: a better dividend, no tempo.
    Ripening,
    /// Peak value: the jackpot dividend. Open it or lose it to Stale.
    Golden,
    /// Left too long: a pittance, and the tempo streak breaks.
    Stale,
}

impl DeckTier {
    #[must_use]
    pub const fn from_age(age_ticks: u32) -> Self {
        if age_ticks < DECK_RIPENING_TICKS {
            Self::Fresh
        } else if age_ticks < DECK_GOLDEN_TICKS {
            Self::Ripening
        } else if age_ticks < DECK_STALE_TICKS {
            Self::Golden
        } else {
            Self::Stale
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Fresh => "Fresh",
            Self::Ripening => "Ripening",
            Self::Golden => "Golden",
            Self::Stale => "Stale",
        }
    }

    /// One-glyph tier marker for the HUD hand.
    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Fresh => "○",
            Self::Ripening => "◐",
            Self::Golden => "✦",
            Self::Stale => "✖",
        }
    }

    /// Audio tier code (see `AudioEvent::DecisionDeck`).
    #[must_use]
    pub const fn audio_code(self) -> u8 {
        match self {
            Self::Fresh => 0,
            Self::Ripening => 1,
            Self::Golden => 2,
            Self::Stale => 3,
        }
    }
}

/// What opening (or liquidating) a card pays, beyond the offer itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeckDividend {
    pub points: u32,
    pub coins: u32,
    pub stamina: f32,
}

/// One banked offer as a card in the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckCard {
    pub kind: PendingInterrupt,
    pub age_ticks: u32,
    /// Monotonic id, so narration/tests can tell identical kinds apart.
    pub id: u32,
}

impl DeckCard {
    #[must_use]
    pub const fn tier(self) -> DeckTier {
        DeckTier::from_age(self.age_ticks)
    }

    /// Ticks until this card changes tier (`None` once Stale).
    #[must_use]
    pub const fn ticks_to_next_tier(self) -> Option<u32> {
        match self.tier() {
            DeckTier::Fresh => Some(DECK_RIPENING_TICKS - self.age_ticks),
            DeckTier::Ripening => Some(DECK_GOLDEN_TICKS - self.age_ticks),
            DeckTier::Golden => Some(DECK_STALE_TICKS - self.age_ticks),
            DeckTier::Stale => None,
        }
    }

    /// The dividend for opening this card right now. `tempo_streak` is
    /// the current Fresh-open streak; it only pays on Fresh cards.
    #[must_use]
    pub fn dividend(self, tempo_streak: u32) -> DeckDividend {
        let level_bonus = u32::from(self.kind == PendingInterrupt::LevelUpChoice) * 10;
        match self.tier() {
            DeckTier::Fresh => DeckDividend {
                points: 20 + level_bonus + 5 * tempo_streak.min(6),
                coins: 5,
                stamina: 10.0,
            },
            DeckTier::Ripening => DeckDividend {
                points: 30 + level_bonus,
                coins: 10,
                stamina: 15.0,
            },
            DeckTier::Golden => DeckDividend {
                points: 60 + level_bonus,
                coins: 25,
                stamina: 30.0,
            },
            DeckTier::Stale => DeckDividend {
                points: 10,
                coins: 3,
                stamina: 0.0,
            },
        }
    }

    /// Consolation for a card liquidated by hand pressure: half the
    /// points (rounded down), a few coins, no stamina. Always worse
    /// than opening it yourself — that is the point of the limit.
    #[must_use]
    pub fn liquidation(self) -> DeckDividend {
        let full = self.dividend(0);
        DeckDividend {
            points: full.points / 2,
            coins: (full.coins / 2).max(2),
            stamina: 0.0,
        }
    }

    /// Short HUD face, e.g. `⬆✦` for a Golden level-up card.
    #[must_use]
    pub fn face(self) -> String {
        let kind = match self.kind {
            PendingInterrupt::MerchantVisit => "🛒",
            PendingInterrupt::LevelUpChoice => "⬆",
        };
        format!("{kind}{}", self.tier().glyph())
    }
}

/// A card that was opened: what it was, how ripe, what it paid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenedCard {
    pub card: DeckCard,
    pub tier: DeckTier,
    pub dividend: DeckDividend,
    /// Tempo streak after this open (0 unless it was Fresh).
    pub tempo_streak: u32,
}

/// A card liquidated because the hand was full when a new one banked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiquidatedCard {
    pub card: DeckCard,
    pub dividend: DeckDividend,
}

/// Things the deck wants the frontend to announce after a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeckEvent {
    /// A card just turned Golden: open it before it goes Stale.
    GoldenReady { kind: PendingInterrupt },
    /// A card just went Stale: the jackpot window closed.
    WentStale { kind: PendingInterrupt },
}

/// The hand of banked-offer cards plus the run's deck statistics.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DecisionDeck {
    pub hand: Vec<DeckCard>,
    pub selected: usize,
    next_id: u32,
    prompt_cooldown: u32,
    pub banked: u32,
    pub opened: u32,
    pub liquidated: u32,
    pub golden_opened: u32,
    pub stale_opened: u32,
    pub tempo_streak: u32,
    pub best_tempo_streak: u32,
    pub points_total: u32,
    pub coins_total: u32,
    pub prompts: u32,
}

impl DecisionDeck {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Compatibility with the old queue's `clear` (reset path).
    pub fn clear(&mut self) {
        self.reset();
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.hand.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.hand.is_empty()
    }

    #[must_use]
    pub fn count(&self, kind: PendingInterrupt) -> usize {
        self.hand.iter().filter(|card| card.kind == kind).count()
    }

    #[must_use]
    pub fn selected_card(&self) -> Option<DeckCard> {
        self.hand.get(self.selected).copied()
    }

    /// Bank a new card. If the hand is full, the oldest card is
    /// liquidated first and returned so the caller can pay/announce it.
    pub fn push(&mut self, kind: PendingInterrupt) -> Option<LiquidatedCard> {
        let liquidated = if self.hand.len() >= DECK_HAND_LIMIT {
            let card = self.hand.remove(0);
            let dividend = card.liquidation();
            self.liquidated += 1;
            self.points_total += dividend.points;
            self.coins_total += dividend.coins;
            self.selected = self.selected.saturating_sub(1);
            Some(LiquidatedCard { card, dividend })
        } else {
            None
        };
        self.next_id += 1;
        self.hand.push(DeckCard {
            kind,
            age_ticks: 0,
            id: self.next_id,
        });
        self.banked += 1;
        if self.hand.len() == 1 {
            self.selected = 0;
        }
        liquidated
    }

    /// Move the selection to the next card (wraps). Returns the newly
    /// selected card, or `None` when the hand is empty.
    pub fn cycle(&mut self) -> Option<DeckCard> {
        if self.hand.is_empty() {
            return None;
        }
        self.selected = (self.selected + 1) % self.hand.len();
        self.selected_card()
    }

    /// Open the selected card, paying its dividend and updating the
    /// tempo streak. Selection clamps to the remaining hand.
    pub fn open_selected(&mut self) -> Option<OpenedCard> {
        if self.hand.is_empty() {
            return None;
        }
        let index = self.selected.min(self.hand.len() - 1);
        let card = self.hand.remove(index);
        let tier = card.tier();
        let dividend = card.dividend(self.tempo_streak);
        self.opened += 1;
        self.points_total += dividend.points;
        self.coins_total += dividend.coins;
        match tier {
            DeckTier::Fresh => {
                self.tempo_streak += 1;
                self.best_tempo_streak = self.best_tempo_streak.max(self.tempo_streak);
            }
            DeckTier::Golden => {
                self.golden_opened += 1;
                self.tempo_streak = 0;
            }
            DeckTier::Stale => {
                self.stale_opened += 1;
                self.tempo_streak = 0;
            }
            DeckTier::Ripening => {
                self.tempo_streak = 0;
            }
        }
        if self.selected >= self.hand.len() {
            self.selected = self.hand.len().saturating_sub(1);
        }
        Some(OpenedCard {
            card,
            tier,
            dividend,
            tempo_streak: self.tempo_streak,
        })
    }

    /// Age every card one tick; report Golden/Stale transitions.
    pub fn tick(&mut self) -> Vec<DeckEvent> {
        self.prompt_cooldown = self.prompt_cooldown.saturating_sub(1);
        let mut events = Vec::new();
        for card in &mut self.hand {
            let before = card.tier();
            card.age_ticks = card.age_ticks.saturating_add(1);
            let after = card.tier();
            if before != after {
                match after {
                    DeckTier::Golden => events.push(DeckEvent::GoldenReady { kind: card.kind }),
                    DeckTier::Stale => events.push(DeckEvent::WentStale { kind: card.kind }),
                    DeckTier::Fresh | DeckTier::Ripening => {}
                }
            }
        }
        events
    }

    /// Whether a safe-moment prompt should fire now. The caller checks
    /// the board actually reads safe; this owns hand size + cooldown.
    pub const fn take_safe_prompt(&mut self) -> bool {
        if self.hand.len() >= DECK_PROMPT_HAND && self.prompt_cooldown == 0 {
            self.prompt_cooldown = DECK_PROMPT_COOLDOWN;
            self.prompts += 1;
            true
        } else {
            false
        }
    }

    /// Deck rank from how the hand was played this run.
    #[must_use]
    pub fn rank(&self) -> &'static str {
        let score = self.opened + self.golden_opened * 2 + self.best_tempo_streak;
        match score {
            0 => "Undealt",
            1..=3 => "Card Sharp",
            4..=7 => "Deck Runner",
            8..=12 => "Golden Hand",
            _ => "Master of the Deck",
        }
    }

    /// HUD hand, e.g. `🃏 ▶⬆✦+70 · 🛒◐ · ⬆○ (V open · B cycle)`.
    /// The selected card leads with `▶` and shows its live dividend.
    #[must_use]
    pub fn hud_label(&self) -> Option<String> {
        if self.hand.is_empty() {
            return None;
        }
        let faces: Vec<String> = self
            .hand
            .iter()
            .enumerate()
            .map(|(i, card)| {
                if i == self.selected {
                    format!(
                        "▶{}+{}",
                        card.face(),
                        card.dividend(self.tempo_streak).points
                    )
                } else {
                    card.face()
                }
            })
            .collect();
        Some(format!("🃏 {} (V open · B cycle)", faces.join(" · ")))
    }
}
