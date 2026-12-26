//! Headless soundtrack renderer: hear what a run sounds like, as a WAV.
//!
//! Renders the adaptive music sequencer through a rising intensity arc
//! (menu idle -> mid-run -> frantic last life) with the main sound
//! effects mixed in at the moments they would fire, writes a WAV file,
//! and prints level measurements per section so audio changes can be
//! judged on evidence instead of vibes — the audio counterpart of
//! `examples/screenshot.rs`.
//!
//! Usage: `cargo run --release --example soundtrack -- [out.wav] [theme]`
//! Themes: classic dark retro neon ocean matrix galactic premium
//! cyberpunk rainbow hacker blockchain esports solar metaverse

use snake_game::audio::mixer::{describe, to_wav_bytes};
use snake_game::audio::{AudioEvent, MusicSequencer, PcmBuffer};
use snake_game::game::Theme;

fn theme_by_name(name: &str) -> Theme {
    match name.to_ascii_lowercase().as_str() {
        "dark" => Theme::Dark,
        "retro" => Theme::Retro,
        "neon" => Theme::Neon,
        "ocean" => Theme::Ocean,
        "matrix" => Theme::Matrix,
        "galactic" => Theme::Galactic,
        "premium" => Theme::Premium,
        "cyberpunk" => Theme::Cyberpunk,
        "rainbow" => Theme::Rainbow,
        "hacker" => Theme::Hacker,
        "blockchain" => Theme::Blockchain,
        "esports" => Theme::Esports,
        "solar" => Theme::Solar,
        "metaverse" => Theme::Metaverse,
        _ => Theme::Classic,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out_path = args.get(1).map_or("/tmp/soundtrack.wav", String::as_str);
    let theme = theme_by_name(args.get(2).map_or("classic", String::as_str));
    let sequencer = MusicSequencer::new(theme, 0x5EED);
    let bar_seconds = sequencer.score.bar_seconds();
    println!(
        "theme={theme:?} root={:.0} bpm={:.0} bar={bar_seconds:.2}s",
        sequencer.score.root, sequencer.score.bpm
    );

    // Intensity arc: 2 bars menu idle, 4 bars building, 4 bars frantic.
    let sections: [(&str, f32, u64); 3] = [
        ("menu idle", 0.12, 2),
        ("mid-run", 0.5, 4),
        ("frantic", 0.95, 4),
    ];
    let mut mix = PcmBuffer::default();
    let mut bar = 0u64;
    let mut offset = 0.0f32;
    for (label, intensity, bars) in sections {
        let section = sequencer.render_bars(bar, bars, intensity);
        println!("{label} intensity={intensity}: {}", describe(&section));
        mix.mix_in(&section, offset, 0.85);
        bar += bars;
        #[expect(clippy::cast_precision_loss, reason = "few bars")]
        let section_seconds = bars as f32 * bar_seconds;
        offset += section_seconds;
    }

    // Effects at the moments they fire in a run: eat ladder climbing
    // through the building section, offer chime, level-up, death sting.
    let eat_start = bar_seconds * 2.0;
    for combo in 0..10u32 {
        #[expect(clippy::cast_precision_loss, reason = "small combo")]
        let at = (combo as f32 * bar_seconds).mul_add(0.4, eat_start);
        mix.mix_in(&AudioEvent::Eat { combo }.render(), at, 0.9);
    }
    mix.mix_in(&AudioEvent::OfferBanked.render(), bar_seconds * 5.0, 0.9);
    mix.mix_in(&AudioEvent::LevelUp.render(), bar_seconds * 6.0, 0.9);
    mix.mix_in(&AudioEvent::PowerUp.render(), bar_seconds * 8.0, 0.9);
    mix.mix_in(&AudioEvent::Died.render(), offset - 0.8, 0.95);

    println!("full mix: {}", describe(&mix));
    let bytes = to_wav_bytes(&mix);
    std::fs::write(out_path, &bytes).expect("write soundtrack wav");
    println!("wrote {} bytes to {out_path}", bytes.len());
}
