//! Web audio backend: the same synthesized PCM, through `WebAudio`.
//!
//! The browser game was completely silent. This backend drains the
//! game's queued [`AudioEvent`]s into `AudioBufferSourceNode`s and
//! schedules adaptive music bars from the shared sequencer, exactly
//! like the terminal player — one soundscape, two frontends. The
//! context is created/resumed on the first key press, per browser
//! autoplay policy.

use crate::audio::{Arrangement, AudioEvent, MusicSequencer, PcmBuffer, SAMPLE_RATE};
use crate::game::{Game, GameState, Theme};
use wasm_bindgen::JsValue;
use web_sys::{AudioBuffer, AudioContext, GainNode};

pub struct WebAudio {
    context: Option<AudioContext>,
    master: Option<GainNode>,
    sequencer: MusicSequencer,
    theme: Theme,
    bar: u64,
    next_bar_at: f64,
    muted: bool,
}

impl Default for WebAudio {
    fn default() -> Self {
        Self::new()
    }
}

impl WebAudio {
    #[must_use]
    pub fn new() -> Self {
        Self {
            context: None,
            master: None,
            sequencer: MusicSequencer::new(Theme::Classic, 0x5EED),
            theme: Theme::Classic,
            bar: 0,
            next_bar_at: 0.0,
            muted: false,
        }
    }

    /// Create/resume the context. Call from a user-gesture handler.
    pub fn unlock(&mut self) {
        if self.context.is_none() {
            if let Ok(context) = AudioContext::new() {
                if let Ok(gain) = context.create_gain() {
                    gain.gain().set_value(0.9);
                    let _ = gain.connect_with_audio_node(&context.destination());
                    self.master = Some(gain);
                }
                self.context = Some(context);
            }
        }
        if let Some(context) = &self.context {
            let _ = context.resume();
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if let Some(master) = &self.master {
            master.gain().set_value(if self.muted { 0.0 } else { 0.9 });
        }
    }

    pub fn toggle_muted(&mut self) -> bool {
        self.muted = !self.muted;
        if let Some(master) = &self.master {
            master.gain().set_value(if self.muted { 0.0 } else { 0.9 });
        }
        self.muted
    }

    /// Play every queued game event and keep the music bars scheduled.
    /// Called once per animation frame.
    pub fn pump(&mut self, game: &mut Game) {
        let events = game.drain_audio_events();
        if self.context.is_none() {
            return;
        }
        for event in events {
            self.play_event(event);
        }
        self.schedule_music(game);
    }

    pub fn play_event(&self, event: AudioEvent) {
        if let Some(context) = &self.context
            && let Ok(buffer) = self.to_audio_buffer(context, &event.render())
        {
            self.start_buffer(context, &buffer, context.current_time());
        }
    }

    fn schedule_music(&mut self, game: &Game) {
        let Some(context) = &self.context else {
            return;
        };
        if game.theme != self.theme {
            self.theme = game.theme;
            self.sequencer = MusicSequencer::new(game.theme, 0x5EED);
            self.bar = 0;
            self.next_bar_at = 0.0;
        }
        // Conductor Engine arrangement, same as the terminal.
        let arrangement = match game.state {
            GameState::Playing => game.conductor.arrangement(),
            GameState::Menu => Arrangement::menu(),
            GameState::Paused => Arrangement::paused(),
            _ => return,
        };
        let now = context.current_time();
        if self.next_bar_at < now {
            self.next_bar_at = now + 0.05;
        }
        // Keep one bar scheduled ahead so barlines are gapless.
        while self.next_bar_at < now + f64::from(self.sequencer.score.bar_seconds()) {
            let bar = self.sequencer.render_bar_arranged(self.bar, &arrangement);
            if let Ok(buffer) = self.to_audio_buffer(context, &bar) {
                self.start_buffer(context, &buffer, self.next_bar_at);
            }
            self.bar += 1;
            self.next_bar_at += f64::from(self.sequencer.score.bar_seconds());
        }
    }

    fn to_audio_buffer(
        &self,
        context: &AudioContext,
        pcm: &PcmBuffer,
    ) -> Result<AudioBuffer, JsValue> {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "audio buffers are seconds long"
        )]
        let frames = pcm.frames() as u32;
        #[expect(
            clippy::cast_precision_loss,
            reason = "sample rate is exact in f32"
        )]
        let buffer = context.create_buffer(2, frames, SAMPLE_RATE as f32)?;
        let left: Vec<f32> = pcm.samples.iter().step_by(2).copied().collect();
        let right: Vec<f32> = pcm.samples.iter().skip(1).step_by(2).copied().collect();
        buffer.copy_to_channel(&left, 0)?;
        buffer.copy_to_channel(&right, 1)?;
        Ok(buffer)
    }

    fn start_buffer(&self, context: &AudioContext, buffer: &AudioBuffer, when: f64) {
        if let Ok(source) = context.create_buffer_source() {
            source.set_buffer(Some(buffer));
            let destination = match &self.master {
                Some(master) => source.connect_with_audio_node(master),
                None => source.connect_with_audio_node(&context.destination()),
            };
            if destination.is_ok() {
                let _ = source.start_with_when(when);
            }
        }
    }
}
