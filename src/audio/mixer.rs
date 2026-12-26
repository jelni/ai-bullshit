//! Mixing and WAV export: how rendered buffers become files and streams.
//!
//! The terminal player pipes these WAV bytes to whatever system player
//! exists (`paplay`, `aplay`, `ffplay`, `afplay`); the soundtrack example
//! writes them to disk so a run's audio can be inspected headlessly.

use super::synth::{PcmBuffer, SAMPLE_RATE};

/// Encode a stereo buffer as 16-bit PCM WAV bytes.
#[must_use]
pub fn to_wav_bytes(buffer: &PcmBuffer) -> Vec<u8> {
    let frames = buffer.frames();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "game audio buffers are seconds long"
    )]
    let data_bytes = (frames * 4) as u32;
    let mut out = Vec::with_capacity(44 + frames * 4);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2u16.to_le_bytes()); // stereo
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 4).to_le_bytes()); // byte rate
    out.extend_from_slice(&4u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in &buffer.samples {
        let clamped = sample.clamp(-1.0, 1.0);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "clamped to i16 range by construction"
        )]
        let value = (clamped * f32::from(i16::MAX)) as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

/// Mix several buffers that all start at time zero into one, soft-clipped.
#[must_use]
pub fn mix(buffers: &[PcmBuffer], gains: &[f32]) -> PcmBuffer {
    let mut out = PcmBuffer::default();
    for (buffer, gain) in buffers.iter().zip(gains.iter().chain(std::iter::repeat(&1.0))) {
        out.mix_in(buffer, 0.0, *gain);
    }
    out
}

/// A one-line level report (`2.14s peak=0.83 rms=0.21`), used by the
/// soundtrack example and playtest evidence so "it sounds like something"
/// is a measurement, not a claim.
#[must_use]
pub fn describe(buffer: &PcmBuffer) -> String {
    format!(
        "{:.2}s peak={:.3} rms={:.3}",
        buffer.duration_seconds(),
        buffer.peak(),
        buffer.rms()
    )
}
