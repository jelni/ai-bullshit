//! Game-side sound events: what happened, queued for the frontend.
//!
//! The game never touches an audio device. It records [`AudioEvent`]s in
//! a small bounded queue; the terminal and web frontends drain the queue
//! each frame and hand events to the audio engine (`crate::audio`).
//! Headless playtests and unit tests simply never drain (the queue caps
//! itself), so runs stay silent — unlike the old `beep()`, which sprayed
//! BEL bytes into stdout for every event.
//!
//! Most events are derived by diffing run state around `Game::update`
//! (food eaten, lives lost, state transitions), which keeps the
//! 57k-line game struct free of scattered sound calls. Banked offers
//! emit directly from `interrupts.rs`, where the moment is known.

use super::{Game, GameState};
use crate::audio::AudioEvent;

/// Queue cap: a frontend that stops draining (headless run, paused tab)
/// must not accumulate events forever. Oldest events drop first.
const MAX_QUEUED_EVENTS: usize = 64;

/// Run-state snapshot taken before an update tick, diffed after it.
#[derive(Clone, Copy)]
pub(crate) struct SoundSnapshot {
    food_eaten: u32,
    score: u32,
    lives: u32,
    just_died: bool,
    state: GameState,
    player_level: u32,
}

impl Game {
    /// Queue a sound for the frontend to play.
    ///
    /// Calm Engine choke point (see `calm.rs`): the arbiter may
    /// coalesce or hush routine repeats before they sound. A
    /// hushed event also skips its juice side-effect below, so
    /// sight and sound stay in lockstep — the arbiter quiets a
    /// moment, never just one sense of it. Critical and High
    /// events (death, eating, golden moments, refusals) are
    /// never hushed.
    pub fn emit_audio(&mut self, event: AudioEvent) {
        let effective = self.calm_effective_mode();
        if !self.calm.admit_audio(event, self.sim_tick, effective) {
            return;
        }
        if self.audio_events.len() >= MAX_QUEUED_EVENTS {
            self.audio_events.remove(0);
        }
        self.audio_events.push(event);
        // The same event drives the juice layer (shake/flash/popups),
        // so sight and sound can never drift apart.
        if let Some(&head) = self.snake.body.front() {
            self.anim.on_event(event, head, 0);
        }
    }

    /// Take every queued sound event, oldest first.
    pub fn drain_audio_events(&mut self) -> Vec<AudioEvent> {
        std::mem::take(&mut self.audio_events)
    }

    pub(crate) const fn sound_snapshot(&self) -> SoundSnapshot {
        SoundSnapshot {
            food_eaten: self.food_eaten_session,
            score: self.score,
            lives: self.lives,
            just_died: self.just_died,
            state: self.state,
            player_level: self.player_level,
        }
    }

    /// Emit events for everything that changed since `before`.
    pub(crate) fn emit_sound_changes(&mut self, before: SoundSnapshot) {
        if self.food_eaten_session > before.food_eaten {
            // One blip per tick even if several foods went down; the
            // combo counter carries the excitement in pitch.
            self.emit_audio(AudioEvent::Eat { combo: self.combo });
            if let Some(&head) = self.snake.body.front() {
                self.anim
                    .juice
                    .score_popup(self.score.saturating_sub(before.score), crate::anim::FPos::of(head));
            }
        }
        if self.player_level > before.player_level {
            self.emit_audio(AudioEvent::LevelUp);
        }
        let died = (self.just_died && !before.just_died) || self.lives < before.lives;
        if self.state == GameState::GameOver && before.state != GameState::GameOver {
            self.emit_audio(AudioEvent::GameOver);
        } else if died {
            self.emit_audio(AudioEvent::Died);
        }
        if self.state == GameState::GameWon && before.state != GameState::GameWon {
            self.emit_audio(AudioEvent::Victory);
        }
    }
}
