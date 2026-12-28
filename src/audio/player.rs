//! Terminal audio backend: play synthesized buffers through the system.
//!
//! No audio crate, no asset files: a background thread renders queued
//! events/music bars to WAV bytes and pipes them to the first system
//! player found (`paplay`, `aplay`, `ffplay`, `afplay`). If none exists
//! the game is simply silent — crucially, it never falls back to spraying
//! BEL characters into the terminal, which is what the old `beep()` did
//! for every event including headless playtests.
//!
//! Music is queued as whole bars: the frontend keeps one bar playing and
//! one rendered ahead, so intensity changes land on barlines. Sound
//! effects preempt nothing; they mix by playing concurrently, with a
//! small concurrency cap so a combo frenzy cannot fork-bomb the player.

use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use super::mixer::to_wav_bytes;
use super::music::{Arrangement, MusicSequencer};
use super::sfx::AudioEvent;
use super::synth::PcmBuffer;
use crate::game::Theme;

/// What the frontend asks the player thread to do.
enum PlayerMessage {
    PlaySfx(AudioEvent),
    /// Set the music state; `None` stops music after this bar.
    /// The arrangement is the Conductor's current section/energy,
    /// so form changes land on barlines like intensity used to.
    Music {
        theme: Theme,
        arrangement: Option<Arrangement>,
    },
    SetMuted(bool),
    Shutdown,
}

/// Handle to the audio thread. Dropping it shuts the thread down.
pub struct AudioPlayer {
    sender: Option<Sender<PlayerMessage>>,
    muted: bool,
}

impl AudioPlayer {
    /// Start the player thread. `enabled=false` (or `SNAKE_AUDIO=off`)
    /// makes every call a no-op and spawns nothing.
    #[must_use]
    pub fn new(enabled: bool) -> Self {
        let env_off = std::env::var("SNAKE_AUDIO")
            .is_ok_and(|value| value.eq_ignore_ascii_case("off") || value == "0");
        if !enabled || env_off {
            return Self {
                sender: None,
                muted: true,
            };
        }
        let (sender, receiver) = channel();
        std::thread::spawn(move || player_loop(&receiver));
        Self {
            sender: Some(sender),
            muted: false,
        }
    }

    #[must_use]
    pub const fn is_muted(&self) -> bool {
        self.muted
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        self.send(PlayerMessage::SetMuted(muted));
    }

    pub fn toggle_muted(&mut self) -> bool {
        self.set_muted(!self.muted);
        self.muted
    }

    pub fn play(&self, event: AudioEvent) {
        if !self.muted {
            self.send(PlayerMessage::PlaySfx(event));
        }
    }

    /// Tell the player what the music should be doing right now. Call
    /// every frame; the thread only re-renders when the bar changes.
    pub fn set_music(&self, theme: Theme, arrangement: Option<Arrangement>) {
        self.send(PlayerMessage::Music { theme, arrangement });
    }

    fn send(&self, message: PlayerMessage) {
        if let Some(sender) = &self.sender {
            let _ = sender.send(message);
        }
    }
}

impl Drop for AudioPlayer {
    fn drop(&mut self) {
        self.send(PlayerMessage::Shutdown);
    }
}

/// Candidate system players, in preference order, with the arguments that
/// make each read a WAV stream from stdin quietly.
const PLAYERS: &[(&str, &[&str])] = &[
    ("paplay", &[]),
    ("aplay", &["-q", "-"]),
    ("ffplay", &["-nodisp", "-autoexit", "-loglevel", "quiet", "-"]),
    ("afplay", &["/dev/stdin"]),
];

fn find_player() -> Option<(&'static str, &'static [&'static str])> {
    let path = std::env::var_os("PATH")?;
    for (name, args) in PLAYERS {
        for dir in std::env::split_paths(&path) {
            if dir.join(name).is_file() {
                return Some((name, args));
            }
        }
    }
    None
}

fn spawn_playback(
    player: Option<(&str, &[&str])>,
    buffer: &PcmBuffer,
) -> Option<Child> {
    let (name, args) = player?;
    let mut child = Command::new(name)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let bytes = to_wav_bytes(buffer);
        // Write on a side thread: a full pipe must not stall the loop
        // that also schedules music bars.
        std::thread::spawn(move || {
            let _ = stdin.write_all(&bytes);
        });
    }
    Some(child)
}

struct MusicState {
    sequencer: MusicSequencer,
    theme: Theme,
    arrangement: Option<Arrangement>,
    bar: u64,
    bar_ends: Option<Instant>,
    child: Option<Child>,
}

fn player_loop(receiver: &Receiver<PlayerMessage>) {
    let player = find_player();
    let mut muted = false;
    let mut sfx_children: Vec<Child> = Vec::new();
    let mut music: Option<MusicState> = None;

    loop {
        // Wake at least every 50 ms to keep bars gapless.
        let message = receiver.recv_timeout(Duration::from_millis(50));
        match message {
            Ok(PlayerMessage::Shutdown) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                break;
            }
            Ok(PlayerMessage::SetMuted(value)) => {
                muted = value;
                if muted
                    && let Some(state) = &mut music
                {
                    if let Some(mut child) = state.child.take() {
                        let _ = child.kill();
                    }
                    state.bar_ends = None;
                }
            }
            Ok(PlayerMessage::PlaySfx(event)) => {
                if !muted && player.is_some() {
                    sfx_children.retain_mut(|child| {
                        matches!(child.try_wait(), Ok(None))
                    });
                    // Cap concurrency: drop new blips rather than stack
                    // dozens of player processes during a combo frenzy.
                    if sfx_children.len() < 6
                        && let Some(child) = spawn_playback(player, &event.render())
                    {
                        sfx_children.push(child);
                    }
                }
            }
            Ok(PlayerMessage::Music { theme, arrangement }) => {
                let state = music.get_or_insert_with(|| MusicState {
                    sequencer: MusicSequencer::new(theme, 0x5EED),
                    theme,
                    arrangement: None,
                    bar: 0,
                    bar_ends: None,
                    child: None,
                });
                if state.theme != theme {
                    state.theme = theme;
                    state.sequencer = MusicSequencer::new(theme, 0x5EED);
                    state.bar = 0;
                    state.bar_ends = None;
                    if let Some(mut child) = state.child.take() {
                        let _ = child.kill();
                    }
                }
                state.arrangement = arrangement;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
        }

        if muted || player.is_none() {
            continue;
        }
        if let Some(state) = &mut music
            && let Some(arrangement) = state.arrangement
        {
            let now = Instant::now();
            let due = state.bar_ends.is_none_or(|ends| now >= ends);
            if due {
                let bar = state.sequencer.render_bar_arranged(state.bar, &arrangement);
                let bar_seconds = state.sequencer.score.bar_seconds();
                state.child = spawn_playback(player, &bar);
                state.bar += 1;
                state.bar_ends =
                    Some(now + Duration::from_secs_f32(bar_seconds.max(0.1)));
            }
        }
    }

    if let Some(mut state) = music
        && let Some(mut child) = state.child.take()
    {
        let _ = child.kill();
    }
}
