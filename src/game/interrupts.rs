//! Non-blocking run interrupts.
//!
//! Playtesting (see `examples/playtest.rs`) showed that every autopilot run,
//! in every mode and seed tried, was hijacked into the merchant shop within
//! 29-758 ticks: merchants spawn roughly every 200 ticks and stepping on one
//! immediately replaced the game with a shop screen. Level-ups did the same
//! thing mid-run. The core loop never got to breathe.
//!
//! This subsystem turns those hijacks into *banked offers*: touching a
//! merchant or levelling up queues a [`PendingInterrupt`] and play continues
//! uninterrupted. The player opens the oldest queued offer on demand (the
//! `v` key in the terminal UI) whenever a breather actually suits them, and
//! the status bar shows how many offers are waiting.

use std::collections::VecDeque;

use super::{Game, GameState};
use crate::audio::AudioEvent;
use crate::color::Color;

/// An offer banked during a run, to be opened when the player chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// FIFO queue of banked offers for the current run.
///
/// Session state only: it is cleared on [`Game::reset`] and deliberately not
/// persisted, so a saved game never resurrects stale offers.
#[derive(Clone, Debug, Default)]
pub struct InterruptQueue {
    queue: VecDeque<PendingInterrupt>,
}

impl InterruptQueue {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, interrupt: PendingInterrupt) {
        self.queue.push_back(interrupt);
    }

    pub fn pop_next(&mut self) -> Option<PendingInterrupt> {
        self.queue.pop_front()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.queue.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    #[must_use]
    pub fn count(&self, interrupt: PendingInterrupt) -> usize {
        self.queue.iter().filter(|&&queued| queued == interrupt).count()
    }

    /// HUD text such as `Offers: 2 (V)`, or `None` when nothing is banked.
    #[must_use]
    pub fn hud_label(&self) -> Option<String> {
        if self.queue.is_empty() {
            None
        } else {
            Some(format!("Offers: {} (V)", self.queue.len()))
        }
    }
}

impl Game {
    /// Bank an offer instead of interrupting the run, and tell the player.
    pub fn queue_interrupt(&mut self, interrupt: PendingInterrupt) {
        self.pending_interrupts.push(interrupt);
        self.emit_audio(match interrupt {
            PendingInterrupt::MerchantVisit => AudioEvent::OfferBanked,
            PendingInterrupt::LevelUpChoice => AudioEvent::LevelUp,
        });
        self.chat_log.push_back((
            format!(
                "{} banked! Press V when you want it ({} waiting).",
                interrupt.label(),
                self.pending_interrupts.len()
            ),
            Color::Yellow,
        ));
    }

    /// Open the oldest banked offer, switching to its screen.
    ///
    /// Returns `false` (and changes nothing) when no offer is waiting.
    pub fn open_next_interrupt(&mut self) -> bool {
        let opened = self.pending_interrupts.pop_next();
        if opened.is_some() {
            self.note_offer_opened();
            self.emit_audio(AudioEvent::OfferOpened);
        }
        match opened {
            Some(PendingInterrupt::MerchantVisit) => {
                self.state = GameState::MerchantShop;
                true
            }
            Some(PendingInterrupt::LevelUpChoice) => {
                self.generate_level_up_options();
                self.level_up_selection = 0;
                self.state = GameState::LevelUp;
                true
            }
            None => false,
        }
    }
}
