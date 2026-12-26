//! The synthesizer core: oscillators, envelopes, and note rendering.
//!
//! Everything the game sounds like is synthesized from these primitives at
//! runtime — there are no audio asset files. A [`Note`] is a pitch, a
//! waveform, an ADSR envelope, and a stereo position; [`render_notes`]
//! mixes a list of scheduled notes into interleaved stereo PCM that the
//! terminal player, the web `WebAudio` backend, and the WAV exporter all
//! consume identically.

/// Sample rate used by every backend (Hz).
pub const SAMPLE_RATE: u32 = 44_100;
/// [`SAMPLE_RATE`] as `f32` (exact), for sample math without casts.
pub const SAMPLE_RATE_F32: f32 = 44_100.0;

/// Oscillator shapes, from mellow to harsh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waveform {
    Sine,
    Triangle,
    Square,
    Sawtooth,
    /// Deterministic white noise (seeded per note, so renders repeat).
    Noise,
}

impl Waveform {
    /// Sample the waveform at `phase` (in cycles, any real value).
    /// `noise_state` advances only for [`Waveform::Noise`].
    #[must_use]
    pub fn sample(self, phase: f32, noise_state: &mut u32) -> f32 {
        let frac = phase - phase.floor();
        match self {
            Self::Sine => (frac * std::f32::consts::TAU).sin(),
            Self::Triangle => {
                if frac < 0.5 {
                    frac.mul_add(4.0, -1.0)
                } else {
                    frac.mul_add(-4.0, 3.0)
                }
            }
            Self::Square => {
                if frac < 0.5 {
                    0.6
                } else {
                    -0.6
                }
            }
            Self::Sawtooth => frac.mul_add(2.0, -1.0) * 0.7,
            Self::Noise => {
                // xorshift32: cheap, deterministic, good enough for hats
                // and impact bursts.
                let mut x = *noise_state;
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                *noise_state = x;
                // Top 24 bits -> [-1, 1).
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "24-bit value is exact in f32"
                )]
                let unit = (x >> 8) as f32 / 16_777_216.0;
                unit.mul_add(2.0, -1.0)
            }
        }
    }
}

/// ADSR amplitude envelope, times in seconds, `sustain` as a level 0..=1.
#[derive(Clone, Copy, Debug)]
pub struct Envelope {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

impl Envelope {
    /// Short pluck: fast attack, quick decay to silence-ish sustain.
    pub const PLUCK: Self = Self {
        attack: 0.003,
        decay: 0.09,
        sustain: 0.25,
        release: 0.06,
    };
    /// Soft pad swell.
    pub const PAD: Self = Self {
        attack: 0.25,
        decay: 0.4,
        sustain: 0.7,
        release: 0.5,
    };
    /// Percussive blip.
    pub const BLIP: Self = Self {
        attack: 0.002,
        decay: 0.05,
        sustain: 0.0,
        release: 0.03,
    };
    /// Bass thump.
    pub const BASS: Self = Self {
        attack: 0.004,
        decay: 0.16,
        sustain: 0.35,
        release: 0.08,
    };

    /// Amplitude at `t` seconds into a note held for `duration` seconds.
    #[must_use]
    pub fn level(self, t: f32, duration: f32) -> f32 {
        if t < 0.0 || t >= duration + self.release {
            return 0.0;
        }
        if t < self.attack {
            if self.attack <= 0.0 {
                1.0
            } else {
                t / self.attack
            }
        } else if t < self.attack + self.decay {
            let k = (t - self.attack) / self.decay.max(f32::EPSILON);
            (1.0 - self.sustain).mul_add(-k, 1.0)
        } else if t < duration {
            self.sustain
        } else {
            let k = (t - duration) / self.release.max(f32::EPSILON);
            self.sustain * (1.0 - k).max(0.0)
        }
    }

    /// Total sounding length of a note held for `duration` seconds.
    #[must_use]
    pub fn total(self, duration: f32) -> f32 {
        duration + self.release
    }
}

/// Frequency in Hz of a MIDI note number (69 = A4 = 440 Hz).
#[must_use]
pub fn midi_freq(midi: f32) -> f32 {
    440.0 * ((midi - 69.0) / 12.0).exp2()
}

/// One scheduled note in a rendered buffer.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    /// Start time within the buffer, seconds.
    pub start: f32,
    /// Held duration, seconds (the release tail extends past it).
    pub duration: f32,
    /// MIDI note number; fractional values bend pitch.
    pub midi: f32,
    /// Optional glide target: pitch slides to this MIDI note over the
    /// held duration (eat blips and death falls use this).
    pub glide_to: Option<f32>,
    pub waveform: Waveform,
    pub envelope: Envelope,
    /// Peak amplitude 0..=1 before mixing.
    pub gain: f32,
    /// Stereo position -1 (left) ..= 1 (right).
    pub pan: f32,
}

impl Note {
    #[must_use]
    pub const fn new(start: f32, duration: f32, midi: f32, waveform: Waveform) -> Self {
        Self {
            start,
            duration,
            midi,
            glide_to: None,
            waveform,
            envelope: Envelope::PLUCK,
            gain: 0.5,
            pan: 0.0,
        }
    }

    #[must_use]
    pub const fn with_envelope(mut self, envelope: Envelope) -> Self {
        self.envelope = envelope;
        self
    }

    #[must_use]
    pub const fn with_gain(mut self, gain: f32) -> Self {
        self.gain = gain;
        self
    }

    #[must_use]
    pub const fn with_pan(mut self, pan: f32) -> Self {
        self.pan = pan;
        self
    }

    #[must_use]
    pub const fn gliding_to(mut self, midi: f32) -> Self {
        self.glide_to = Some(midi);
        self
    }

    /// End time of the note including its release tail.
    #[must_use]
    pub fn end(self) -> f32 {
        self.start + self.envelope.total(self.duration)
    }
}

/// Interleaved stereo PCM buffer (`[L, R, L, R, ...]`), samples in -1..=1
/// after soft clipping.
#[derive(Clone, Debug, Default)]
pub struct PcmBuffer {
    pub samples: Vec<f32>,
}

impl PcmBuffer {
    #[must_use]
    pub fn silent(seconds: f32) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "buffer lengths are small and non-negative"
        )]
        let frames = (seconds.max(0.0) * SAMPLE_RATE_F32) as usize;
        Self {
            samples: vec![0.0; frames * 2],
        }
    }

    #[must_use]
    pub const fn frames(&self) -> usize {
        self.samples.len() / 2
    }

    #[must_use]
    pub fn duration_seconds(&self) -> f32 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "frame counts here are far below f32 exact range"
        )]
        let frames = self.frames() as f32;
        frames / SAMPLE_RATE_F32
    }

    /// Loudest absolute sample, 0..=1 for a well-behaved mix.
    #[must_use]
    pub fn peak(&self) -> f32 {
        self.samples.iter().fold(0.0f32, |acc, s| acc.max(s.abs()))
    }

    /// Root-mean-square level; 0 for silence.
    #[must_use]
    pub fn rms(&self) -> f32 {
        if self.samples.is_empty() {
            return 0.0;
        }
        let sum: f32 = self.samples.iter().map(|s| s * s).sum();
        #[expect(
            clippy::cast_precision_loss,
            reason = "sample counts here are far below f32 exact range"
        )]
        let count = self.samples.len() as f32;
        (sum / count).sqrt()
    }

    /// Mix `other` into this buffer starting at `offset_seconds`,
    /// growing the buffer if needed, then soft-clip.
    pub fn mix_in(&mut self, other: &Self, offset_seconds: f32, gain: f32) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "offsets are small and non-negative"
        )]
        let offset = (offset_seconds.max(0.0) * SAMPLE_RATE_F32) as usize * 2;
        let needed = offset + other.samples.len();
        if self.samples.len() < needed {
            self.samples.resize(needed, 0.0);
        }
        for (dst, src) in self.samples[offset..].iter_mut().zip(&other.samples) {
            *dst += src * gain;
        }
        self.soft_clip();
    }

    /// tanh soft clipping: loud mixes saturate instead of crackling.
    pub fn soft_clip(&mut self) {
        for sample in &mut self.samples {
            *sample = sample.tanh();
        }
    }

    pub fn scale(&mut self, gain: f32) {
        for sample in &mut self.samples {
            *sample *= gain;
        }
    }
}

/// Render scheduled notes into a stereo buffer long enough for the last
/// release tail (or `min_seconds`, whichever is longer).
#[must_use]
pub fn render_notes(notes: &[Note], min_seconds: f32) -> PcmBuffer {
    let end = notes.iter().fold(min_seconds, |acc, n| acc.max(n.end()));
    let mut buffer = PcmBuffer::silent(end);
    let rate = SAMPLE_RATE_F32;

    for (index, note) in notes.iter().enumerate() {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "note times are small and non-negative"
        )]
        let start_frame = (note.start.max(0.0) * rate) as usize;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "note lengths are small and non-negative"
        )]
        let note_frames = (note.envelope.total(note.duration) * rate) as usize;
        // Equal-power panning.
        let pan_angle = (note.pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        let (left_gain, right_gain) = (pan_angle.cos(), pan_angle.sin());
        // Deterministic per-note noise seed.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "seed only needs to differ per note"
        )]
        let mut noise_state = 0x9E37_79B9u32 ^ (index as u32).wrapping_mul(0x85EB_CA6B);
        if noise_state == 0 {
            noise_state = 1;
        }
        let mut phase = 0.0f32;
        for frame in 0..note_frames {
            #[expect(clippy::cast_precision_loss, reason = "frame counts are small")]
            let t = frame as f32 / rate;
            let level = note.envelope.level(t, note.duration);
            if level <= 0.0 {
                // Still advance phase/noise so tails stay consistent.
                let midi = note_pitch(note, t);
                phase += midi_freq(midi) / rate;
                let _ = note.waveform.sample(phase, &mut noise_state);
                continue;
            }
            let midi = note_pitch(note, t);
            phase += midi_freq(midi) / rate;
            let value = note.waveform.sample(phase, &mut noise_state) * level * note.gain;
            let base = (start_frame + frame) * 2;
            if base + 1 < buffer.samples.len() {
                buffer.samples[base] = value.mul_add(left_gain, buffer.samples[base]);
                buffer.samples[base + 1] = value.mul_add(right_gain, buffer.samples[base + 1]);
            }
        }
    }
    buffer.soft_clip();
    buffer
}

fn note_pitch(note: &Note, t: f32) -> f32 {
    match note.glide_to {
        Some(target) if note.duration > 0.0 => {
            let k = (t / note.duration).clamp(0.0, 1.0);
            (target - note.midi).mul_add(k, note.midi)
        }
        _ => note.midi,
    }
}
