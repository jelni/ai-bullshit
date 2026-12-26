//! Legacy sound hook, now silent.
//!
//! This used to `print!("\x07")` — the terminal bell — identically for
//! eating, dying, levelling up, and dozens of other moments, including
//! during headless playtests, whose stdout drowned in BEL bytes. Real
//! sound now flows through `crate::audio`: the game queues
//! `AudioEvent`s (see `sound.rs`) and frontends synthesize and play
//! them. The remaining `beep()` call sites are moments without a
//! dedicated event yet; they stay silent rather than bell-spamming.

pub const fn beep() {}
