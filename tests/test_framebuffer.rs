//! Framebuffer Engine tests: parsing, diffing, wide glyphs,
//! clipping, fallback, and the equivalence proof that replaying
//! the emitted diff stream reproduces the exact frame the
//! renderer asked for — on real game frames, not toy strings.

use snake_game::game::{Difficulty, Game, GameState, Theme};
use snake_game::render::{FrameBuffer, Presenter, char_width};

fn game_frame(game: &Game) -> Vec<u8> {
    let mut buf = Vec::new();
    snake_game::ui::draw(game, &mut buf).expect("draw");
    buf
}

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = true;
    game
}

#[test]
fn parses_cursor_moves_and_text() {
    let frame = FrameBuffer::parse(b"\x1b[2J\x1b[3;5Hhi\x1b[1;1Hab", 10, 5).expect("parse");
    assert_eq!(frame.cell(4, 2).expect("cell").text, "h");
    assert_eq!(frame.cell(5, 2).expect("cell").text, "i");
    assert_eq!(frame.text_lines()[0], "ab");
    assert_eq!(frame.non_blank_cells(), 4);
}

#[test]
fn parses_truecolor_and_ansi_styles() {
    let frame = FrameBuffer::parse(
        b"\x1b[38;2;255;170;60mX\x1b[0m\x1b[31;48;5;17mY\x1b[39;49mZ",
        10,
        2,
    )
    .expect("parse");
    let x = frame.cell(0, 0).expect("x");
    assert_eq!(x.style.sgr_params(), "38;2;255;170;60");
    let y = frame.cell(1, 0).expect("y");
    assert_eq!(y.style.sgr_params(), "31;48;5;17");
    let z = frame.cell(2, 0).expect("z");
    assert!(z.style.is_default(), "39/49 clear fg/bg: {:?}", z.style);
}

#[test]
fn clear_and_erase_sequences_blank_cells() {
    let frame = FrameBuffer::parse(b"abcdef\x1b[1;3H\x1b[K", 10, 2).expect("parse");
    assert_eq!(frame.text_lines()[0], "ab");
    let frame = FrameBuffer::parse(b"abcdef\x1b[2J\x1b[1;1Hxy", 10, 2).expect("parse");
    assert_eq!(frame.text_lines()[0], "xy");
    assert_eq!(frame.non_blank_cells(), 2);
}

#[test]
fn wide_glyphs_occupy_two_cells() {
    assert_eq!(char_width('🐍'), 2);
    assert_eq!(char_width('a'), 1);
    assert_eq!(char_width('\u{fe0f}'), 0);
    let frame = FrameBuffer::parse("a🐍b".as_bytes(), 10, 2).expect("parse");
    assert_eq!(frame.cell(1, 0).expect("lead").text, "🐍");
    assert!(frame.cell(2, 0).expect("cont").wide_continuation);
    assert_eq!(frame.cell(3, 0).expect("b").text, "b");
    assert_eq!(frame.text_lines()[0], "a🐍b");
}

#[test]
fn overwriting_half_a_wide_glyph_blanks_the_other_half() {
    // Narrow over the continuation: the lead must not survive.
    let frame = FrameBuffer::parse("🐍\x1b[1;2Hx".as_bytes(), 10, 2).expect("parse");
    assert_eq!(frame.cell(0, 0).expect("lead").text, " ");
    assert_eq!(frame.cell(1, 0).expect("x").text, "x");
    // Narrow over the lead: the continuation must not survive.
    let frame = FrameBuffer::parse("🐍\x1b[1;1Hx".as_bytes(), 10, 2).expect("parse");
    assert_eq!(frame.cell(0, 0).expect("x").text, "x");
    assert!(!frame.cell(1, 0).expect("next").wide_continuation);
    assert_eq!(frame.cell(1, 0).expect("next").text, " ");
}

#[test]
fn variation_selectors_attach_to_their_glyph() {
    let frame = FrameBuffer::parse("🏎\u{fe0f}!".as_bytes(), 10, 2).expect("parse");
    assert_eq!(frame.cell(0, 0).expect("lead").text, "🏎\u{fe0f}");
    assert_eq!(frame.cell(2, 0).expect("bang").text, "!");
}

#[test]
fn output_clips_to_the_terminal_instead_of_wrapping() {
    let long = "x".repeat(50);
    let frame = FrameBuffer::parse(long.as_bytes(), 10, 3).expect("parse");
    assert_eq!(frame.text_lines(), vec!["xxxxxxxxxx".to_string()]);
    // Rows below the terminal are dropped, not wrapped upward.
    let frame = FrameBuffer::parse(b"\x1b[99;1Hdeep", 10, 3).expect("parse");
    assert_eq!(frame.non_blank_cells(), 0);
    // A wide glyph straddling the right edge clips to a blank.
    let frame = FrameBuffer::parse("\x1b[1;10H🐍".as_bytes(), 10, 2).expect("parse");
    assert_eq!(frame.non_blank_cells(), 0);
}

#[test]
fn unmodelled_sequences_refuse_to_parse() {
    // OSC hyperlink, charset switch, and raw control bytes are
    // not modelled: the presenter must fall back to verbatim.
    assert!(FrameBuffer::parse(b"\x1b]8;;http://example.com\x07link", 10, 2).is_none());
    assert!(FrameBuffer::parse(b"\x1b(Babc", 10, 2).is_none());
    assert!(FrameBuffer::parse(b"abc\x01def", 10, 2).is_none());
    // Private modes (cursor hide/show) are cell-neutral.
    assert!(FrameBuffer::parse(b"\x1b[?25labc\x1b[?25h", 10, 2).is_some());
}

#[test]
fn identical_frame_emits_nothing() {
    let mut presenter = Presenter::new();
    let mut sink = Vec::new();
    let first = presenter
        .present(b"\x1b[2Jhello", 20, 5, &mut sink)
        .expect("present");
    assert!(first.full_redraw);
    assert!(first.emitted > 0);
    sink.clear();
    let second = presenter
        .present(b"\x1b[2Jhello", 20, 5, &mut sink)
        .expect("present");
    assert!(second.identical);
    assert_eq!(second.emitted, 0);
    assert!(sink.is_empty(), "identical frame wrote bytes");
    assert_eq!(presenter.stats.identical_frames, 1);
}

#[test]
fn one_cell_change_repaints_one_cell() {
    let mut presenter = Presenter::new();
    let mut sink = Vec::new();
    presenter
        .present(b"\x1b[2Jhello world", 20, 5, &mut sink)
        .expect("present");
    sink.clear();
    let outcome = presenter
        .present(b"\x1b[2Jhello World", 20, 5, &mut sink)
        .expect("present");
    assert_eq!(outcome.changed, 1);
    // A cursor move + reset + one glyph, not a repaint.
    assert!(outcome.emitted < 20, "emitted {}", outcome.emitted);
    assert_eq!(String::from_utf8_lossy(&sink), "\x1b[1;7H\x1b[0mW");
}

#[test]
fn fallback_emits_verbatim_and_invalidates() {
    let mut presenter = Presenter::new();
    let mut sink = Vec::new();
    presenter.present(b"hello", 20, 5, &mut sink).expect("present");
    sink.clear();
    let raw = b"\x1b]8;;http://example.com\x07link\x1b]8;;\x07";
    let outcome = presenter.present(raw, 20, 5, &mut sink).expect("present");
    assert!(outcome.fallback);
    assert_eq!(sink, raw, "fallback must be byte-for-byte");
    assert_eq!(presenter.stats.fallbacks, 1);
    // The next parseable frame is a full redraw again.
    let outcome = presenter.present(b"hello", 20, 5, &mut sink).expect("present");
    assert!(outcome.full_redraw);
}

#[test]
fn legacy_mode_is_byte_for_byte() {
    let mut presenter = Presenter::new();
    presenter.set_enabled(false);
    let mut sink = Vec::new();
    let raw = b"\x1b[2J\x1b[38;2;1;2;3mhello";
    let outcome = presenter.present(raw, 20, 5, &mut sink).expect("present");
    assert_eq!(sink, raw);
    assert_eq!(outcome.emitted, raw.len());
    assert_eq!(presenter.stats.saved_percent(), 0);
    assert_eq!(presenter.stats.rank(), "Legacy Flood");
}

#[test]
fn resize_forces_full_redraw_at_new_size() {
    let mut presenter = Presenter::new();
    let mut sink = Vec::new();
    presenter.present(b"hello", 20, 5, &mut sink).expect("present");
    let outcome = presenter.present(b"hello", 10, 5, &mut sink).expect("present");
    assert!(outcome.full_redraw);
    assert!(!outcome.identical);
}

#[test]
fn invalidate_forces_full_redraw() {
    let mut presenter = Presenter::new();
    let mut sink = Vec::new();
    presenter.present(b"hello", 20, 5, &mut sink).expect("present");
    presenter.invalidate();
    let outcome = presenter.present(b"hello", 20, 5, &mut sink).expect("present");
    assert!(outcome.full_redraw);
    assert!(outcome.emitted > 0);
}

/// The equivalence proof: over 200 real autopilot frames, the
/// diff stream the presenter emits, replayed into a fresh grid,
/// equals parsing the renderer's final frame directly — every
/// glyph, every style, every wide continuation.
#[test]
fn diff_stream_replays_to_the_exact_frame() {
    let mut game = playing_game();
    let mut presenter = Presenter::new();
    presenter.set_tolerance(0); // exact diffing for the proof
    let mut stream = Vec::new();
    let mut last_raw = Vec::new();
    for tick in 0..200 {
        if tick > 0 {
            game.update();
        }
        last_raw = game_frame(&game);
        let outcome = presenter
            .present(&last_raw, 80, 24, &mut stream)
            .expect("present");
        assert!(!outcome.fallback, "real frame fell back at tick {tick}");
    }
    let replayed = FrameBuffer::parse(&stream, 80, 24).expect("replay");
    let direct = FrameBuffer::parse(&last_raw, 80, 24).expect("direct");
    assert_eq!(
        replayed.changed_cells(&direct),
        0,
        "replayed diff stream diverges from the rendered frame"
    );
    assert_eq!(replayed, direct);
}

/// The savings proof on real frames: 300 autopilot ticks emit a
/// small fraction of the renderer's bytes, and no frame falls
/// back to verbatim.
#[test]
fn real_frames_emit_a_fraction_of_raw_bytes() {
    let mut game = playing_game();
    let mut presenter = Presenter::new();
    let mut sink = Vec::new();
    for tick in 0..300 {
        if tick > 0 {
            game.update();
        }
        let raw = game_frame(&game);
        presenter.present(&raw, 80, 24, &mut sink).expect("present");
    }
    let stats = presenter.stats;
    assert_eq!(stats.fallbacks, 0, "real frames must never fall back");
    assert!(
        stats.saved_percent() >= 50,
        "saved only {}% ({} -> {} bytes)",
        stats.saved_percent(),
        stats.raw_bytes,
        stats.emitted_bytes
    );
}

/// Menu, paused, and game-over frames are static pictures:
/// presenting the same one twice emits nothing the second time
/// (the legacy renderer redraws 7-11 KB for zero change).
#[test]
fn static_screens_emit_nothing_when_unchanged() {
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    for state in [GameState::Menu, GameState::Paused, GameState::GameOver] {
        game.state = state;
        let raw = game_frame(&game);
        let mut presenter = Presenter::new();
        let mut sink = Vec::new();
        presenter.present(&raw, 80, 24, &mut sink).expect("present");
        sink.clear();
        let outcome = presenter.present(&raw, 80, 24, &mut sink).expect("present");
        assert!(outcome.identical, "{state:?} frame was not identical");
        assert_eq!(outcome.emitted, 0, "{state:?} re-emitted bytes");
    }
}

/// Every state the terminal can draw parses without fallback —
/// the presenter must never silently degrade on a real screen.
#[test]
fn every_game_state_parses() {
    let mut game = playing_game();
    game.update();
    for state in [
        GameState::Menu,
        GameState::Playing,
        GameState::Paused,
        GameState::GameOver,
        GameState::GameWon,
        GameState::Help,
        GameState::Settings,
        GameState::Stats,
        GameState::Achievements,
        GameState::LevelUp,
        GameState::MerchantShop,
        GameState::ExpeditionMap,
        GameState::ReplayTheater,
        GameState::SeedEntry,
        GameState::Academy,
    ] {
        game.state = state;
        let raw = game_frame(&game);
        assert!(
            FrameBuffer::parse(&raw, 80, 24).is_some(),
            "{state:?} frame does not parse"
        );
    }
}

/// Sub-tolerance color drift does not repaint, but drift that
/// accumulates past the tolerance against the *painted* color
/// does — a pulsing gradient cannot drift forever unpainted.
#[test]
fn color_drift_repaints_only_when_visible() {
    let mut presenter = Presenter::new();
    presenter.set_tolerance(4);
    let mut sink = Vec::new();
    let frame = |r: u8| format!("\x1b[38;2;{r};100;100mX").into_bytes();
    presenter.present(&frame(100), 10, 2, &mut sink).expect("present");
    // +2 and +4 from painted: invisible, no repaint.
    for r in [102, 104] {
        let outcome = presenter.present(&frame(r), 10, 2, &mut sink).expect("present");
        assert_eq!(outcome.changed, 0, "r={r} repainted within tolerance");
    }
    // +6 from painted (not from last frame): repaint.
    let outcome = presenter.present(&frame(106), 10, 2, &mut sink).expect("present");
    assert_eq!(outcome.changed, 1);
    // Glyph changes always repaint, tolerance or not.
    let outcome = presenter
        .present(b"\x1b[38;2;106;100;100mY", 10, 2, &mut sink)
        .expect("present");
    assert_eq!(outcome.changed, 1);
}

#[test]
fn stats_rank_and_summary() {
    let mut presenter = Presenter::new();
    let mut sink = Vec::new();
    for _ in 0..10 {
        presenter
            .present(b"\x1b[2Jhello world, hello framebuffer", 40, 5, &mut sink)
            .expect("present");
    }
    let stats = presenter.stats;
    assert_eq!(stats.frames, 10);
    assert_eq!(stats.identical_frames, 9);
    assert!(stats.saved_percent() >= 80, "saved {}%", stats.saved_percent());
    let line = &stats.summary_lines()[0];
    assert!(line.contains("framebuffer"), "{line}");
    assert!(line.contains("[L]"), "{line}");
}
