//! Headless soundtrack renderer: hear what a run sounds like, as a WAV.
//!
//! Renders the Conductor Engine's section form (Drift -> Groove ->
//! Build -> Climax -> Dread -> Release -> Nocturne) with the main sound
//! effects mixed in at the moments they would fire, writes a WAV file,
//! and prints level measurements per section so audio changes can be
//! judged on evidence instead of vibes — the audio counterpart of
//! `examples/screenshot.rs`.
//!
//! Usage: `cargo run --release --example soundtrack -- [out.wav] [theme]`
//! Themes: classic dark retro neon ocean matrix galactic premium
//! cyberpunk rainbow hacker blockchain esports solar metaverse

use snake_game::audio::mixer::{describe, to_wav_bytes};
use snake_game::audio::{Arrangement, AudioEvent, MusicSection, MusicSequencer, PcmBuffer};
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

    // Section form: the arc a conducted run actually takes.
    let sections: [(&str, Arrangement, u64); 7] = [
        ("drift", Arrangement::new(MusicSection::Drift, 0.18, 0.05, 0.6, 0.14), 2),
        ("groove", Arrangement::new(MusicSection::Groove, 0.42, 0.12, 0.65, 0.3), 2),
        ("build", Arrangement::new(MusicSection::Build, 0.62, 0.25, 0.75, 0.22), 2),
        ("climax", Arrangement::new(MusicSection::Climax, 0.92, 0.4, 0.85, 0.12), 2),
        ("dread", Arrangement::new(MusicSection::Dread, 0.65, 0.95, 0.3, 0.04), 2),
        ("release", Arrangement::new(MusicSection::Release, 0.85, 0.05, 0.6, 0.18), 2),
        ("nocturne", Arrangement::new(MusicSection::Nocturne, 0.25, 0.1, 0.25, 0.2), 2),
    ];
    let mut mix = PcmBuffer::default();
    let mut bar = 0u64;
    let mut offset = 0.0f32;
    for (label, arrangement, bars) in sections {
        let section = sequencer.render_bars_arranged(bar, bars, &arrangement);
        println!(
            "{label} int={:.2} tension={:.2} layers={}: {}",
            arrangement.intensity,
            arrangement.tension,
            arrangement.layers().names(),
            describe(&section)
        );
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
    for moment in 0..=6u8 {
        #[expect(clippy::cast_precision_loss, reason = "small moment")]
        let at = (f32::from(moment) * bar_seconds).mul_add(2.0, bar_seconds * 0.5);
        mix.mix_in(
            &AudioEvent::Conductor { moment, detail: 2 }.render(),
            at.min(offset - 1.0),
            0.8,
        );
    }
    mix.mix_in(&AudioEvent::Died.render(), offset - 0.8, 0.95);

    println!("full mix: {}", describe(&mix));
    let bytes = to_wav_bytes(&mix);
    std::fs::write(out_path, &bytes).expect("write soundtrack wav");
    println!("wrote {} bytes to {out_path}", bytes.len());
}
