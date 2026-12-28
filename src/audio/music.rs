//! Adaptive procedural music: a seeded sequencer that scores the run.
//!
//! Each visual theme gets a musical identity — root note, scale, tempo,
//! lead timbre — and the sequencer renders loopable bars in seven layers
//! (pad, bass, arpeggio, hats, lead motif, kick, shaker).
//!
//! The Conductor Engine (see `game/conductor.rs`) decides *what the run
//! feels like* — a musical [`MusicSection`] plus intensity, harmonic
//! tension, brightness, and swing in an [`Arrangement`] — and this
//! sequencer turns that into notes: Dread bars grow a tritone in the
//! pad, Climax bars earn the lead motif and a syncopated kick, Release
//! and Nocturne bars strip back to pad and sparse bass no matter how
//! long the snake is. The legacy intensity-only path (`bar_notes`)
//! still works for menus and old callers. Rendering is deterministic
//! for a given seed, bar, and arrangement, so bars loop seamlessly
//! and tests can pin the output.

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
    const LEAD: u8 = 16;
    const KICK: u8 = 32;
    const SHAKER: u8 = 64;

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

    #[must_use]
    pub const fn lead(self) -> bool {
        self.0 & Self::LEAD != 0
    }

    #[must_use]
    pub const fn kick(self) -> bool {
        self.0 & Self::KICK != 0
    }

    #[must_use]
    pub const fn shaker(self) -> bool {
        self.0 & Self::SHAKER != 0
    }

    /// Layers for a conducted arrangement. The section is a hard
    /// arrangement decision, not just a volume knob: Release and
    /// Nocturne strip the rhythm section even at high intensity
    /// (the drop after the climax is the point), Dread keeps the
    /// pulse but kills the sparkle, and only Build/Climax earn
    /// the lead motif.
    #[must_use]
    pub fn for_arrangement(arrangement: &Arrangement) -> Self {
        let intensity = arrangement.intensity.clamp(0.0, 1.0);
        let mut mask = Self::PAD;
        match arrangement.section {
            MusicSection::Release | MusicSection::Nocturne => {
                if intensity > 0.12 {
                    mask |= Self::BASS;
                }
            }
            MusicSection::Drift => {
                if intensity > 0.08 {
                    mask |= Self::BASS;
                }
                if intensity > 0.45 {
                    mask |= Self::ARP;
                }
            }
            MusicSection::Groove => {
                mask |= Self::BASS | Self::KICK | Self::SHAKER;
                if intensity > 0.3 {
                    mask |= Self::ARP;
                }
            }
            MusicSection::Build => {
                mask |= Self::BASS | Self::ARP | Self::KICK | Self::SHAKER | Self::LEAD;
                if intensity > 0.55 {
                    mask |= Self::HATS;
                }
            }
            MusicSection::Climax => {
                mask |= Self::BASS
                    | Self::ARP
                    | Self::HATS
                    | Self::LEAD
                    | Self::KICK
                    | Self::SHAKER;
            }
            MusicSection::Dread => {
                mask |= Self::BASS | Self::KICK;
                if intensity > 0.5 {
                    mask |= Self::HATS;
                }
                if arrangement.tension > 0.65 {
                    mask |= Self::LEAD;
                }
            }
        }
        Self(mask)
    }

    /// `pad+bass+arp`-style layer list for HUDs and playtests.
    #[must_use]
    pub fn names(self) -> String {
        let mut parts = Vec::new();
        for (on, name) in [
            (self.pad(), "pad"),
            (self.bass(), "bass"),
            (self.arp(), "arp"),
            (self.hats(), "hats"),
            (self.lead(), "lead"),
            (self.kick(), "kick"),
            (self.shaker(), "shaker"),
        ] {
            if on {
                parts.push(name);
            }
        }
        parts.join("+")
    }
}

/// A musical section of the run.
///
/// Sections are arrangement decisions (which layers, which harmony),
/// not intensity bands — a Release bar after a Climax is quiet on
/// purpose, and a Dread bar is tense even at moderate intensity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MusicSection {
    /// Opening / calm cruising: pad and bass, room to breathe.
    #[default]
    Drift,
    /// The run has a pulse: kick and shaker join.
    Groove,
    /// Momentum/combo climbing: the lead motif enters.
    Build,
    /// Everything at once: full band, syncopated kick.
    Climax,
    /// Danger is close: tritone harmony, sparse dread lead.
    Dread,
    /// The drop after a climax or a near-death: stripped back.
    Release,
    /// Night / deep shade: dark, slow-feeling, pad-led.
    Nocturne,
}

impl MusicSection {
    pub const ALL: [Self; 7] = [
        Self::Drift,
        Self::Groove,
        Self::Build,
        Self::Climax,
        Self::Dread,
        Self::Release,
        Self::Nocturne,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Drift => "Drift",
            Self::Groove => "Groove",
            Self::Build => "Build",
            Self::Climax => "Climax",
            Self::Dread => "Dread",
            Self::Release => "Release",
            Self::Nocturne => "Nocturne",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Drift => '𝄽',
            Self::Groove => '♩',
            Self::Build => '♬',
            Self::Climax => '𝄞',
            Self::Dread => '♭',
            Self::Release => '𝄾',
            Self::Nocturne => '☾',
        }
    }

    /// Stable code for audio events / ledgers.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Drift => 0,
            Self::Groove => 1,
            Self::Build => 2,
            Self::Climax => 3,
            Self::Dread => 4,
            Self::Release => 5,
            Self::Nocturne => 6,
        }
    }

    #[must_use]
    pub const fn from_level(level: u8) -> Self {
        match level {
            1 => Self::Groove,
            2 => Self::Build,
            3 => Self::Climax,
            4 => Self::Dread,
            5 => Self::Release,
            6 => Self::Nocturne,
            _ => Self::Drift,
        }
    }
}

/// What the Conductor asks the sequencer for this bar. All fields
/// are 0..=1; the sequencer clamps, so callers may overshoot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrangement {
    pub section: MusicSection,
    /// Overall energy: layer density, arp density, gains.
    pub intensity: f32,
    /// Harmonic tension: tritone pad color, chromatic bass approach.
    pub tension: f32,
    /// Timbral brightness: arp/lead gain and octave sparkle.
    pub brightness: f32,
    /// Offbeat delay as a fraction of a sixteenth (groove feel).
    pub swing: f32,
}

impl Arrangement {
    #[must_use]
    pub const fn new(
        section: MusicSection,
        intensity: f32,
        tension: f32,
        brightness: f32,
        swing: f32,
    ) -> Self {
        Self {
            section,
            intensity,
            tension,
            brightness,
            swing,
        }
    }

    /// Legacy intensity-only arrangement (menus, old callers): the
    /// section is inferred from intensity, tension stays neutral.
    #[must_use]
    pub fn from_intensity(intensity: f32) -> Self {
        let intensity = intensity.clamp(0.0, 1.0);
        let section = if intensity > 0.78 {
            MusicSection::Climax
        } else if intensity > 0.5 {
            MusicSection::Build
        } else if intensity > 0.28 {
            MusicSection::Groove
        } else {
            MusicSection::Drift
        };
        Self::new(section, intensity, 0.15, 0.55, 0.12)
    }

    /// Menu idle: a slow Drift.
    #[must_use]
    pub const fn menu() -> Self {
        Self::new(MusicSection::Drift, 0.12, 0.05, 0.4, 0.1)
    }

    /// Paused: nearly still.
    #[must_use]
    pub const fn paused() -> Self {
        Self::new(MusicSection::Nocturne, 0.05, 0.05, 0.3, 0.0)
    }

    #[must_use]
    pub const fn clamped(self) -> Self {
        Self {
            section: self.section,
            intensity: self.intensity.clamp(0.0, 1.0),
            tension: self.tension.clamp(0.0, 1.0),
            brightness: self.brightness.clamp(0.0, 1.0),
            swing: self.swing.clamp(0.0, 0.6),
        }
    }

    #[must_use]
    pub fn layers(self) -> Layers {
        Layers::for_arrangement(&self)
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

    /// Notes for one bar, legacy intensity-only path.
    #[must_use]
    pub fn bar_notes(&self, bar: u64, intensity: f32) -> Vec<Note> {
        self.bar_notes_arranged(bar, &Arrangement::from_intensity(intensity))
    }

    /// Notes for one conducted bar. The section shapes the form:
    /// Release/Nocturne sit on the tonic and strip the rhythm
    /// section, Build rotates the progression, Climax turns the
    /// fourth bar around, Dread darkens the pad with a tritone
    /// whose gain follows tension. Swing delays every offbeat
    /// sixteenth; brightness lifts arp/lead gain and sparkle.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "steps and bar indices in a bar are tiny"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one layer per block, kept together like sfx phrases"
    )]
    pub fn bar_notes_arranged(&self, bar: u64, arrangement: &Arrangement) -> Vec<Note> {
        let arrangement = arrangement.clamped();
        let intensity = arrangement.intensity;
        let layers = Layers::for_arrangement(&arrangement);
        let beat = 60.0 / self.score.bpm;
        let sixteenth = beat * 0.25;
        let swing_delay = arrangement.swing * sixteenth;
        let progression_len = u64::try_from(self.score.progression.len()).unwrap_or(1);
        let chord_index = match arrangement.section {
            // The drop and the night sit on the tonic.
            MusicSection::Release | MusicSection::Nocturne => 0,
            // Build starts the progression one chord in, so the
            // climb feels like it is going somewhere.
            MusicSection::Build => {
                usize::try_from((bar + 1) % progression_len).unwrap_or(0)
            }
            _ => usize::try_from(bar % progression_len).unwrap_or(0),
        };
        let mut chord_degree =
            i32::try_from(self.score.progression[chord_index]).unwrap_or(0);
        // Climax turnaround: every fourth bar leans on the chord
        // above the progression, then falls back to the tonic.
        if arrangement.section == MusicSection::Climax && bar % 4 == 3 {
            chord_degree += 1;
        }
        let mut notes = Vec::new();
        let mut rng = BarRng::new(self.seed ^ bar.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let sparse = matches!(
            arrangement.section,
            MusicSection::Release | MusicSection::Nocturne
        );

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
                    .with_gain(match arrangement.section {
                        MusicSection::Nocturne => 0.085,
                        MusicSection::Release => 0.13,
                        _ => 0.1,
                    })
                    .with_pan(pan),
                );
            }
            // Tension color: a tritone against the chord root fades
            // in as danger rises — harmony you can hear tighten.
            if arrangement.tension > 0.45 {
                let gain = (arrangement.tension - 0.45) * 0.22;
                notes.push(
                    Note::new(
                        0.0,
                        beat * 4.0,
                        self.score.degree(chord_degree) + 6.0,
                        Waveform::Sine,
                    )
                    .with_envelope(Envelope::PAD)
                    .with_gain(gain)
                    .with_pan(0.2),
                );
            }
        }

        if layers.bass() {
            // Root pulse on beats, fifth pickup before the barline.
            // Sparse sections play half-time; tense bars approach
            // the next chord chromatically from below.
            for step in 0..8 {
                if sparse && step % 4 != 0 {
                    continue;
                }
                // Nocturne bass is a whole-note heartbeat.
                if arrangement.section == MusicSection::Nocturne && step != 0 {
                    continue;
                }
                if step % 2 == 1 && intensity < 0.5 {
                    continue;
                }
                let (degree, chromatic) = if step == 7 && arrangement.tension > 0.55 {
                    (chord_degree, -1.0)
                } else if step == 7 {
                    (chord_degree + 4, 0.0)
                } else {
                    (chord_degree, 0.0)
                };
                let start = step as f32 * beat * 0.5;
                notes.push(
                    Note::new(
                        start,
                        beat * 0.45,
                        self.score.degree(degree) - 12.0 + chromatic,
                        Waveform::Triangle,
                    )
                    .with_envelope(Envelope::BASS)
                    .with_gain(0.5),
                );
            }
        }

        if layers.kick() {
            // Four-on-the-floor in Climax, half-time pulse in
            // Groove/Dread, plus a syncopated push before the
            // Climax barline.
            let hits: &[f32] = match arrangement.section {
                MusicSection::Climax => &[0.0, 1.0, 2.0, 3.0, 3.5],
                MusicSection::Build => &[0.0, 1.0, 2.0, 3.0],
                _ => &[0.0, 2.0],
            };
            for &hit in hits {
                notes.push(
                    Note::new(hit * beat, beat * 0.32, 84.0, Waveform::Sine)
                        .gliding_to(40.0)
                        .with_envelope(Envelope::BASS)
                        .with_gain(0.55),
                );
            }
        }

        if layers.arp() {
            // Sixteenth-note arpeggio walking the chord tones, density
            // and octave sparkle rising with intensity/brightness.
            let density = intensity.mul_add(0.5, 0.45);
            let gain = arrangement.brightness.mul_add(0.2, 0.16);
            for step in 0..16 {
                if rng.next_f32() > density {
                    continue;
                }
                let tone = [0, 2, 4, 7, 4, 2][step % 6];
                let octave = if intensity > 0.8
                    && arrangement.brightness > 0.6
                    && step % 8 == 6
                {
                    12.0
                } else {
                    0.0
                };
                let mut start = step as f32 * sixteenth;
                if step % 2 == 1 {
                    start += swing_delay;
                }
                let pan = if step % 2 == 0 { -0.35 } else { 0.35 };
                notes.push(
                    Note::new(
                        start,
                        beat * 0.22,
                        self.score.degree(chord_degree + tone) + 12.0 + octave,
                        self.score.lead,
                    )
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(gain)
                    .with_pan(pan),
                );
            }
        }

        if layers.lead() {
            // The motif: a seeded five-note phrase, recognizably the
            // same every bar, varied by the chord underneath and a
            // fourth-bar answer. Dread plays it sparse and low.
            let dread = arrangement.section == MusicSection::Dread;
            let mut motif_rng = BarRng::new(self.seed ^ 0x4D4F_5449_4600_0001);
            let motif: [i32; 5] = [
                [0, 2, 4, 7, 9][(motif_rng.next_u64() % 5) as usize],
                [4, 7, 9, 11][(motif_rng.next_u64() % 4) as usize],
                [2, 4, 7][(motif_rng.next_u64() % 3) as usize],
                [7, 9, 11, 14][(motif_rng.next_u64() % 4) as usize],
                if bar % 4 == 3 { 0 } else { 4 },
            ];
            let steps: [usize; 5] = if dread {
                [0, 6, 8, 14, 15]
            } else {
                [0, 3, 6, 10, 12]
            };
            for (i, &step) in steps.iter().enumerate() {
                if dread && i % 2 == 1 {
                    continue;
                }
                let mut start = step as f32 * sixteenth;
                if step % 2 == 1 {
                    start += swing_delay;
                }
                let octave = if dread { 0.0 } else { 12.0 };
                notes.push(
                    Note::new(
                        start,
                        beat * if dread { 0.9 } else { 0.42 },
                        self.score.degree(chord_degree + motif[i]) + octave,
                        self.score.lead,
                    )
                    .with_envelope(Envelope::PLUCK)
                    .with_gain(arrangement.brightness.mul_add(0.22, 0.14))
                    .with_pan(if i % 2 == 0 { -0.15 } else { 0.15 }),
                );
            }
        }

        if layers.hats() {
            for step in 0..16 {
                if step % 2 == 0 && intensity < 0.85 {
                    continue;
                }
                let mut start = step as f32 * sixteenth;
                if step % 2 == 1 {
                    start += swing_delay;
                }
                let gain = if step % 4 == 2 { 0.14 } else { 0.07 };
                notes.push(
                    Note::new(start, 0.03, 96.0, Waveform::Noise)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(gain)
                        .with_pan(0.15),
                );
            }
        }

        if layers.shaker() {
            // Offbeat shaker: the groove's breathing, swung.
            for step in (1..16).step_by(2) {
                let start = (step as f32).mul_add(sixteenth, swing_delay);
                notes.push(
                    Note::new(start, 0.05, 88.0, Waveform::Noise)
                        .with_envelope(Envelope::BLIP)
                        .with_gain(0.045)
                        .with_pan(-0.2),
                );
            }
        }

        notes
    }

    /// Render one loopable bar. The buffer is exactly one bar long;
    /// release tails are clipped at the barline so bars tile cleanly.
    #[must_use]
    pub fn render_bar(&self, bar: u64, intensity: f32) -> PcmBuffer {
        self.render_bar_arranged(bar, &Arrangement::from_intensity(intensity))
    }

    /// Render one conducted bar (see [`Self::bar_notes_arranged`]).
    #[must_use]
    pub fn render_bar_arranged(&self, bar: u64, arrangement: &Arrangement) -> PcmBuffer {
        let bar_seconds = self.score.bar_seconds();
        let mut buffer =
            render_notes(&self.bar_notes_arranged(bar, arrangement), bar_seconds);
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
        self.render_bars_arranged(
            start_bar,
            bars,
            &Arrangement::from_intensity(intensity),
        )
    }

    /// Render several consecutive conducted bars.
    #[must_use]
    pub fn render_bars_arranged(
        &self,
        start_bar: u64,
        bars: u64,
        arrangement: &Arrangement,
    ) -> PcmBuffer {
        let mut out = PcmBuffer::default();
        for bar in start_bar..start_bar + bars {
            let rendered = self.render_bar_arranged(bar, arrangement);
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
