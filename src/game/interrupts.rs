//! Non-blocking run interrupts.
//!
//! Playtesting (see `examples/playtest.rs`) showed that every autopilot run,
//! in every mode and seed tried, was hijacked into the merchant shop within
//! 29-758 ticks: merchants spawn roughly every 200 ticks and stepping on one
//! immediately replaced the game with a shop screen. Level-ups did the same
//! thing mid-run. The core loop never got to breathe.
//!
//! This subsystem turns those hijacks into *banked offers*: touching a
//! merchant or levelling up deals a [`PendingInterrupt`] card into the
//! Decision Deck hand (see `decision_deck.rs`) and play continues
//! uninterrupted. Cards age Fresh -> Ripening -> Golden -> Stale and pay
//! a dividend for when they are opened; `B` cycles the selection, `V`
//! opens the selected card whenever a breather actually suits the player.

use serde::{Deserialize, Serialize};

use super::decision_deck::{DeckDividend, DeckEvent};
use super::{Game, GameState};
use crate::audio::AudioEvent;
use crate::color::Color;

/// An offer banked during a run, to be opened when the player chooses.
/// In the Decision Deck (see `decision_deck.rs`) each of these is a
/// card that ages Fresh -> Ripening -> Golden -> Stale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PendingInterrupt {
    /// A merchant visit, banked by stepping on a merchant.
    MerchantVisit,
    /// A level-up upgrade choice, banked by gaining a level.
    LevelUpChoice,
}

impl PendingInterrupt {
    /// Short label used in the HUD and chat log.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::MerchantVisit => "Merchant visit",
            Self::LevelUpChoice => "Level-up choice",
        }
    }
}

/// The banked-offer hand. Kept under its old name so existing call
/// sites (`game.pending_interrupts.len()`, `.count(..)`, `.hud_label()`)
/// keep working; the type itself is the Decision Deck.
pub type InterruptQueue = super::DecisionDeck;

impl Game {
    /// Bank an offer as a Decision Deck card instead of interrupting
    /// the run. Banking past the hand limit liquidates the oldest
    /// card into consolation points/coins, announced loudly.
    pub fn queue_interrupt(&mut self, interrupt: PendingInterrupt) {
        if let Some(liquidated) = self.pending_interrupts.push(interrupt) {
            self.pay_deck_dividend(liquidated.dividend);
            self.emit_audio(AudioEvent::DecisionDeck { tier: 4 });
            self.chat_log.push_back((
                format!(
                    "Hand full! Oldest {} liquidated for +{} pts / +{} coins. Spend cards with V (B cycles).",
                    liquidated.card.kind.label(),
                    liquidated.dividend.points,
                    liquidated.dividend.coins
                ),
                Color::Magenta,
            ));
            self.announcer.push(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::DecisionDeck,
                format!(
                    "Decision Deck hand full: oldest {} liquidated for {} points and {} coins",
                    liquidated.card.kind.label(),
                    liquidated.dividend.points,
                    liquidated.dividend.coins
                ),
            );
        }
        self.emit_audio(match interrupt {
            PendingInterrupt::MerchantVisit => AudioEvent::OfferBanked,
            PendingInterrupt::LevelUpChoice => AudioEvent::LevelUp,
        });
        self.chat_log.push_back((
            format!(
                "{} dealt to your hand! V opens, B cycles ({} in hand).",
                interrupt.label(),
                self.pending_interrupts.len()
            ),
            Color::Yellow,
        ));
    }

    /// Cycle the selected Decision Deck card (`B`). Returns false when
    /// the hand is empty.
    pub fn cycle_decision_deck(&mut self) -> bool {
        let Some(card) = self.pending_interrupts.cycle() else {
            return false;
        };
        self.emit_audio(AudioEvent::UiMove);
        self.chat_log.push_back((
            format!(
                "Selected {} card: {} (+{} pts if opened now).",
                card.kind.label(),
                card.tier().name(),
                card.dividend(self.pending_interrupts.tempo_streak).points
            ),
            Color::Cyan,
        ));
        true
    }

    /// Open the selected Decision Deck card, paying its dividend and
    /// switching to its screen. Returns false when the hand is empty.
    pub fn open_next_interrupt(&mut self) -> bool {
        let Some(opened) = self.pending_interrupts.open_selected() else {
            return false;
        };
        self.note_offer_opened();
        self.pay_deck_dividend(opened.dividend);
        self.emit_audio(AudioEvent::DecisionDeck {
            tier: opened.tier.audio_code(),
        });
        self.emit_audio(AudioEvent::OfferOpened);
        let tempo = if opened.tempo_streak > 1 {
            format!(" Tempo streak x{}!", opened.tempo_streak)
        } else {
            String::new()
        };
        self.chat_log.push_back((
            format!(
                "{} {} card opened: +{} pts, +{} coins, +{:.0} stamina.{tempo}",
                opened.tier.name(),
                opened.card.kind.label(),
                opened.dividend.points,
                opened.dividend.coins,
                opened.dividend.stamina
            ),
            Color::Yellow,
        ));
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::DecisionDeck,
            format!(
                "{} {} card opened for {} points and {} coins",
                opened.tier.name(),
                opened.card.kind.label(),
                opened.dividend.points,
                opened.dividend.coins
            ),
        );
        match opened.card.kind {
            PendingInterrupt::MerchantVisit => {
                self.state = GameState::MerchantShop;
                true
            }
            PendingInterrupt::LevelUpChoice => {
                self.generate_level_up_options();
                self.level_up_selection = 0;
                self.state = GameState::LevelUp;
                true
            }
        }
    }

    /// Pay a deck dividend into score ledger, coins, and stamina.
    fn pay_deck_dividend(&mut self, dividend: DeckDividend) {
        if dividend.points > 0 {
            self.score = self.score.saturating_add(dividend.points);
            self.director
                .award(crate::game::ScoreSource::Bonus, dividend.points);
        }
        self.stats.coins = self.stats.coins.saturating_add(dividend.coins);
        if dividend.stamina > 0.0 {
            let _ = self.momentum.refuel(dividend.stamina);
        }
    }

    /// Decision Deck tick (see `decision_deck.rs`): cards age, Golden
    /// and Stale transitions are announced, and a full-ish hand on a
    /// safe board prompts the player to spend a card.
    pub fn update_decision_deck(&mut self) {
        for event in self.pending_interrupts.tick() {
            match event {
                DeckEvent::GoldenReady { kind } => {
                    self.emit_audio(AudioEvent::DecisionDeck { tier: 2 });
                    self.chat_log.push_back((
                        format!(
                            "✦ {} card is GOLDEN — open it with V before it goes stale!",
                            kind.label()
                        ),
                        Color::Yellow,
                    ));
                    self.announcer.push(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::DecisionDeck,
                        format!("{} card turned golden: open it before it goes stale", kind.label()),
                    );
                }
                DeckEvent::WentStale { kind } => {
                    self.emit_audio(AudioEvent::DecisionDeck { tier: 3 });
                    self.chat_log.push_back((
                        format!("✖ {} card went stale. The jackpot window closed.", kind.label()),
                        Color::Red,
                    ));
                    self.announcer.push(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::DecisionDeck,
                        format!("{} card went stale", kind.label()),
                    );
                }
            }
        }
        // Safe-moment prompt: the board reads calm and the hand is
        // worth spending. This is the nudge the old queue never gave.
        if self.danger.assessment.level.severity() <= 1
            && self.pending_interrupts.take_safe_prompt()
        {
            self.emit_audio(AudioEvent::DecisionDeck { tier: 5 });
            let label = self
                .pending_interrupts
                .hud_label()
                .unwrap_or_default();
            self.chat_log.push_back((
                format!("Board is calm — good moment to spend a card. {label}"),
                Color::Cyan,
            ));
            self.announcer.push(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::DecisionDeck,
                format!(
                    "Board is calm and you hold {} cards: good moment to open one with V, cycle with B",
                    self.pending_interrupts.len()
                ),
            );
        }
    }
}
