//! Adaptive procedural music: a seeded sequencer that scores the run.
//!
//! Each visual theme gets a musical identity — root note, scale, tempo,
//! lead timbre — and the sequencer renders loopable bars in four layers
//! (pad chords, bass line, arpeggio, hat ticks) whose presence follows an
//! `intensity` value the frontend derives from the run (snake length,
//! speed, danger). Menus idle on pad+bass; a long fast snake earns the
//! full arrangement. Rendering is deterministic for a given seed and bar
//! index, so bars loop seamlessly and tests can pin the output.

use super::synth::{Envelope, Note, PcmBuffer, Waveform, render_notes};
use crate::game::Theme;

/// Musical identity of one visual theme.
#[derive(Clone, Copy, Debug)]
pub struct ThemeScore {
    /// MIDI root note of the scale.
    pub root: f32,
    /// Scale degrees in semitones from the root.
    pub scale: &'static [f32],
    /// Tempo in beats per minute (4/4, one chord per bar).
    pub bpm: f32,
    /// Lead/arp timbre.
    pub lead: Waveform,
    /// Chord progression as scale-degree indices, one per bar.
    pub progression: &'static [usize],
}

const MINOR: &[f32] = &[0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 10.0];
const MAJOR: &[f32] = &[0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0];
const DORIAN: &[f32] = &[0.0, 2.0, 3.0, 5.0, 7.0, 9.0, 10.0];
const PENTA_MINOR: &[f32] = &[0.0, 3.0, 5.0, 7.0, 10.0];
const WHOLE_TONE: &[f32] = &[0.0, 2.0, 4.0, 6.0, 8.0, 10.0];

impl ThemeScore {
    /// The score for a visual theme: neon themes run fast and bright,
    /// dark themes slow and minor, galactic drifts in whole tones.
    #[must_use]
    pub const fn for_theme(theme: Theme) -> Self {
        match theme {
            Theme::Classic => Self { root: 57.0, scale: MINOR, bpm: 112.0, lead: Waveform::Triangle, progression: &[0, 5, 2, 6] },
            Theme::Dark => Self { root: 50.0, scale: MINOR, bpm: 84.0, lead: Waveform::Sine, progression: &[0, 0, 5, 3] },
            Theme::Retro => Self { root: 60.0, scale: MAJOR, bpm: 132.0, lead: Waveform::Square, progression: &[0, 4, 5, 3] },
            Theme::Neon => Self { root: 62.0, scale: DORIAN, bpm: 128.0, lead: Waveform::Sawtooth, progression: &[0, 3, 5, 4] },
            Theme::Ocean => Self { root: 55.0, scale: MAJOR, bpm: 96.0, lead: Waveform::Sine, progression: &[0, 5, 3, 4] },
            Theme::Matrix => Self { root: 52.0, scale: PENTA_MINOR, bpm: 120.0, lead: Waveform::Square, progression: &[0, 0, 3, 2] },
            Theme::Galactic => Self { root: 59.0, scale: WHOLE_TONE, bpm: 92.0, lead: Waveform::Sine, progression: &[0, 2, 4, 3] },
            Theme::Premium => Self { root: 58.0, scale: DORIAN, bpm: 104.0, lead: Waveform::Triangle, progression: &[0, 3, 4, 5] },
            Theme::Cyberpunk => Self { root: 51.0, scale: MINOR, bpm: 140.0, lead: Waveform::Sawtooth, progression: &[0, 0, 6, 5] },
            Theme::Rainbow => Self { root: 65.0, scale: MAJOR, bpm: 138.0, lead: Waveform::Triangle, progression: &[0, 4, 5, 3] },
            Theme::Hacker => Self { root: 53.0, scale: PENTA_MINOR, bpm: 126.0, lead: Waveform::Square, progression: &[0, 2, 0, 3] },
            Theme::Blockchain => Self { root: 56.0, scale: DORIAN, bpm: 116.0, lead: Waveform::Triangle, progression: &[0, 4, 3, 5] },
            Theme::Esports => Self { root: 64.0, scale: MINOR, bpm: 144.0, lead: Waveform::Sawtooth, progression: &[0, 5, 6, 4] },
            Theme::Solar => Self { root: 62.0, scale: MAJOR, bpm: 108.0, lead: Waveform::Triangle, progression: &[0, 3, 4, 4] },
            Theme::Metaverse => Self { root: 60.0, scale: WHOLE_TONE, bpm: 118.0, lead: Waveform::Sawtooth, progression: &[0, 3, 2, 5] },
        }
    }

    /// Seconds per 4/4 bar at this tempo.
    #[must_use]
    pub fn bar_seconds(self) -> f32 {
        240.0 / self.bpm
    }

    /// MIDI note for a scale degree (degrees wrap into higher octaves,
    /// negative degrees into lower ones).
    #[must_use]
    pub fn degree(self, degree: i32) -> f32 {
        let len = i32::try_from(self.scale.len()).unwrap_or(7);
        let octave = degree.div_euclid(len);
        let index = usize::try_from(degree.rem_euclid(len)).unwrap_or(0);
        #[expect(clippy::cast_precision_loss, reason = "small octave count")]
        let octave_semitones = octave as f32 * 12.0;
        self.root + octave_semitones + self.scale[index]
    }
}

/// Which arrangement layers are playing at a given intensity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layers(u8);

impl Layers {
    const PAD: u8 = 1;
    const BASS: u8 = 2;
    const ARP: u8 = 4;
    const HATS: u8 = 8;

    /// Pad always; bass joins early, arp mid-run, hats when it is frantic.
    #[must_use]
    pub fn at_intensity(intensity: f32) -> Self {
        let intensity = intensity.clamp(0.0, 1.0);
        let mut mask = Self::PAD;
        if intensity > 0.08 {
            mask |= Self::BASS;
        }
        if intensity > 0.35 {
            mask |= Self::ARP;
        }
        if intensity > 0.62 {
            mask |= Self::HATS;
        }
        Self(mask)
    }

    #[must_use]
    pub const fn pad(self) -> bool {
        self.0 & Self::PAD != 0
    }

    #[must_use]
    pub const fn bass(self) -> bool {
        self.0 & Self::BASS != 0
    }

    #[must_use]
    pub const fn arp(self) -> bool {
        self.0 & Self::ARP != 0
    }

    #[must_use]
    pub const fn hats(self) -> bool {
        self.0 & Self::HATS != 0
    }

    #[must_use]
    pub const fn count(self) -> u32 {
        self.0.count_ones()
    }
}

/// Seeded bar sequencer. Same seed + bar + intensity = same bar, always.
#[derive(Clone, Copy, Debug)]
pub struct MusicSequencer {
    pub score: ThemeScore,
    pub seed: u64,
}

impl MusicSequencer {
    #[must_use]
    pub const fn new(theme: Theme, seed: u64) -> Self {
        Self {
            score: ThemeScore::for_theme(theme),
            seed,
        }
    }

    /// Notes for one bar. `intensity` 0..=1 selects layers and arp density.
    #[must_use]
    pub fn bar_notes(&self, bar: u64, intensity: f32) -> Vec<Note> {
        let intensity = intensity.clamp(0.0, 1.0);
        let layers = Layers::at_intensity(intensity);
        let beat = 60.0 / self.score.bpm;
        let progression_len = u64::try_from(self.score.progression.len()).unwrap_or(1);
        let chord_index = usize::try_from(bar % progression_len).unwrap_or(0);
        let chord_degree = i32::try_from(self.score.progression[chord_index]).unwrap_or(0);
        let mut notes = Vec::new();
        let mut rng = BarRng::new(self.seed ^ bar.wrapping_mul(0x9E37_79B9_7F4A_7C15));

        if layers.pad() {
            // Triad from the chord degree, held the whole bar, wide.
            for (i, offset) in [0, 2, 4].iter().enumerate() {
                let pan = [-0.45, 0.0, 0.45][i];
                notes.push(
                    Note::new(
                        0.0,
                        beat * 4.0,
                        self.score.degree(chord_degree + offset),
                        Waveform::Sine,
                    )
                    .with_envelope(Envelope::PAD)
                    .with_gain(0.1)
                    .with_pan(pan),
                );
            }
        }

        if layers.bass() {
            // Root pulse on beats, fifth pickup before the barline.
            for step in 0..8 {
                if step % 2 == 1 && intensity < 0.5 {
                    continue;
                }
                let degree = if step == 7 {
                    chord_degree + 4
                } else {
                    chord_degree
                };
                #[expect(clippy::cast_precision_loss, reason = "tiny step")]
                let start = step as f32 * beat * 0.5;
                notes.push(
                    Note::new(start, beat * 0.45, self.score.degree(degree) - 12.0, Waveform::Triangle)
                        .with_envelope(Envelope::BASS)
                        .with_gain(0.5),
                );
            }
        }

        if layers.arp() {
            // Sixteenth-note arpeggio walking the chord tones, density
            // and octave sparkle rising with intensity.
            let density = intensity.mul_add(0.5, 0.45);
            for step in 0..16 {
                if rng.next_f32() > density {
                    continue;
                }
                let tone = [0, 2, 4, 7, 4, 2][step % 6];
                let octave = if intensity > 0.8 && step % 8 == 6 { 12.0 } else { 0.0 };
                #[expect(clippy::cast_precision_loss, reason = "tiny step")]
                let start = step as f32 * beat * 0.25;
                let pan = if step % 2 == 0 { -0.35 } else { 0.35 };
                notes.push(
                    Note::new(
                        start,
                        beat * 0.22,
                        self.score.degree(chord_degree + tone) + 12.0 + octave,
                        self.score.lead,
                    )
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(0.27)
                    .with_pan(pan),
                );
            }
        }

        if layers.hats() {
            for step in 0..16 {
                if step % 2 == 0 && intensity < 0.85 {
                    continue;
                }
                #[expect(clippy::cast_precision_loss, reason = "tiny step")]
                let start = step as f32 * beat * 0.25;
                let gain = if step % 4 == 2 { 0.14 } else { 0.07 };
                notes.push(
                    Note::new(start, 0.03, 96.0, Waveform::Noise)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(gain)
                        .with_pan(0.15),
                );
            }
        }

        notes
    }

    /// Render one loopable bar. The buffer is exactly one bar long;
    /// release tails are clipped at the barline so bars tile cleanly.
    #[must_use]
    pub fn render_bar(&self, bar: u64, intensity: f32) -> PcmBuffer {
        let bar_seconds = self.score.bar_seconds();
        let mut buffer = render_notes(&self.bar_notes(bar, intensity), bar_seconds);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "bar length is small and positive"
        )]
        let frames = (bar_seconds * super::synth::SAMPLE_RATE_F32) as usize;
        buffer.samples.truncate(frames * 2);
        buffer
    }

    /// Render several consecutive bars (the soundtrack example and the
    /// terminal player use this; the web backend loops single bars).
    #[must_use]
    pub fn render_bars(&self, start_bar: u64, bars: u64, intensity: f32) -> PcmBuffer {
        let mut out = PcmBuffer::default();
        for bar in start_bar..start_bar + bars {
            let rendered = self.render_bar(bar, intensity);
            out.samples.extend_from_slice(&rendered.samples);
        }
        out
    }
}

/// Intensity for a run in progress: grows with snake length and combo,
/// capped so the arrangement tops out instead of clipping.
#[must_use]
pub fn run_intensity(snake_len: usize, combo: u32, lives: u32) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "snake lengths are small")]
    let length_term = (snake_len as f32 / 60.0).min(0.65);
    let combo_term = (f32::from(u8::try_from(combo.min(20)).unwrap_or(20)) / 20.0) * 0.2;
    // Last life: the music knows.
    let danger_term = if lives <= 1 { 0.15 } else { 0.0 };
    (0.18 + length_term + combo_term + danger_term).clamp(0.0, 1.0)
}

/// Small deterministic PRNG for bar patterns (splitmix64).
struct BarRng(u64);

impl BarRng {
    const fn new(seed: u64) -> Self {
        Self(seed)
    }

    const fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_f32(&mut self) -> f32 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "24-bit value is exact in f32"
        )]
        let unit = (self.next_u64() >> 40) as f32 / 16_777_216.0;
        unit
    }
}
