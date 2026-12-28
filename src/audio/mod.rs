//! The audio engine: synthesized sound effects and adaptive music.
//!
//! Playtesting showed the game's whole soundscape was the terminal bell:
//! eating, dying, levelling up, and menu moves all fired the identical
//! `print!("\x07")`, and headless playtest runs drowned in thousands of
//! BEL bytes. There was no music at all, on either frontend.
//!
//! This subsystem replaces that with real synthesized audio, shared by
//! every frontend the same way `src/render/` shares visuals:
//!
//! - [`synth`] — oscillators, ADSR envelopes, note rendering to stereo PCM
//! - [`sfx`] — a distinct synthesized voice per [`AudioEvent`]; eating
//!   climbs a pentatonic ladder with the combo counter
//! - [`music`] — a seeded adaptive sequencer: each theme has a root,
//!   scale, and tempo; seven layers follow the Conductor Engine's
//!   arrangement (section, intensity, tension, brightness, swing)
//! - [`mixer`] — mixing and WAV export
//! - `player` (terminal) — pipes WAV to the system player on a thread;
//!   the web frontend plays the same PCM through `WebAudio`
//!
//! The game itself only queues [`AudioEvent`]s (see
//! `Game::drain_audio_events`); it never touches a device, so headless
//! runs and tests stay silent and deterministic.

pub mod mixer;
pub mod music;
#[cfg(feature = "cli")]
pub mod player;
pub mod sfx;
pub mod synth;

pub use music::{
    Arrangement, Layers, MusicSection, MusicSequencer, ThemeScore, run_intensity,
};
#[cfg(feature = "cli")]
pub use player::AudioPlayer;
pub use sfx::AudioEvent;
pub use synth::{Envelope, Note, PcmBuffer, SAMPLE_RATE, Waveform, midi_freq, render_notes};
