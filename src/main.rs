use snake_game::audio::{self, AudioEvent, AudioPlayer};
use snake_game::render::Presenter;
use snake_game::{color, game, ui};

use std::{
    io::{self, Stdout},
    time::{Duration, Instant},
};

use clap::Parser;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{self},
};
use game::{Game, GameState};
use snake_game::keys::{KeyAction, handle_key_event};

#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long, default_value_t = 40)]
    width: u16,

    #[arg(long, default_value_t = 20)]
    height: u16,

    #[arg(long, default_value_t = false)]
    wrap: bool,

    #[arg(long, default_value_t = '█')]
    skin: char,

    #[arg(long, value_enum, default_value_t = game::Theme::Classic)]
    theme: game::Theme,

    #[arg(long, value_enum, default_value_t = game::Difficulty::Normal)]
    difficulty: game::Difficulty,

    #[arg(long, default_value_t = false)]
    bot: bool,

    /// Disable synthesized sound effects and adaptive music
    #[arg(long, default_value_t = false)]
    no_audio: bool,

    /// Legacy full-repaint renderer instead of the Framebuffer
    /// Engine's diff presentation (L toggles live in game)
    #[arg(long, default_value_t = false)]
    legacy_render: bool,

    /// Color-vision adaptation: standard, deuteranopia, protanopia,
    /// tritanopia, monochrome, or high-contrast
    #[arg(long)]
    vision: Option<String>,
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    // Validate args
    if args.width < 10 || args.height < 10 {
        eprintln!("Error: Width and height must be at least 10.");
        std::process::exit(1);
    }

    // Check terminal size
    if let Ok((term_width, term_height)) = terminal::size() {
        // Use match or combinators to avoid collapsible_if lint in strict mode
        if term_width < args.width || term_height <= args.height {
            eprintln!(
                "Error: Terminal size ({term_width}x{term_height}) is smaller than game board \
                 ({0}x{1}). Resize terminal or use smaller board.",
                args.width,
                args.height + 1
            );
            std::process::exit(1);
        }
    }

    // Panic Hook
    let default_panic = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(io::stdout(), cursor::Show, terminal::LeaveAlternateScreen);
        default_panic(info);
    }));

    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;

    // We wrap the game loop in a result to ensure we can cleanup on error
    let res = run_game(&mut stdout, &args);

    // Cleanup
    execute!(stdout, cursor::Show, terminal::LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;

    match res {
        Ok(stats) if stats.frames > 0 => {
            eprintln!("{}", stats.summary_lines()[0]);
        },
        Ok(_) => {},
        Err(e) => eprintln!("Error: {e:?}"),
    }

    Ok(())
}

#[expect(
    clippy::too_many_lines,
    reason = "Game loop inherently requires handling multiple states and events"
)]
fn run_game(
    stdout: &mut Stdout,
    args: &Args,
) -> io::Result<snake_game::render::PresentStats> {
    let diff = args.difficulty;
    let mut game = Game::new_with_persistence(
        args.width,
        args.height,
        args.wrap,
        args.skin,
        args.theme,
        diff,
    );

    let mut audio = AudioPlayer::new(!args.no_audio);
    game.stats
        .accessibility
        .apply_env(|key| std::env::var(key).ok());
    if let Some(raw) = &args.vision {
        match snake_game::accessibility::VisionMode::from_env_str(raw) {
            Some(vision) => game.stats.accessibility.vision = vision,
            None => eprintln!("Unknown --vision value: {raw} (keeping saved setting)"),
        }
    }
    game.anim.reduced_motion = game.stats.accessibility.reduced_motion;

    if args.bot {
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.state = GameState::Playing;
    }

    let mut last_tick = Instant::now();
    let mut last_draw = Instant::now();

    // Framebuffer Engine: diff presentation by default, legacy
    // full repaint on request (--legacy-render, L in game).
    let mut presenter = Presenter::new();
    presenter.set_enabled(!args.legacy_render);

    // Initial draw
    present_frame(&game, stdout, &mut presenter)?;

    let mut last_frame = Instant::now();

    'mainloop: loop {
        for event in game.drain_audio_events() {
            audio.play(event);
        }
        // Conductor Engine: the arrangement (section, intensity,
        // tension, brightness, swing) is conducted from the whole
        // game state, not just length/combo/lives.
        let arrangement = match game.state {
            GameState::Playing => Some(game.conductor.arrangement()),
            GameState::Menu => Some(audio::Arrangement::menu()),
            GameState::Paused => Some(audio::Arrangement::paused()),
            _ => None,
        };
        audio.set_music(game.theme, arrangement);

        let delta = last_frame.elapsed();
        last_frame = Instant::now();

        if game.state != GameState::Playing {
            game.shift_timers(delta);
        }

        if game.state == GameState::Playing && game.just_died {
            // We just died (lost a life), show countdown before resuming
            game.just_died = false; // Reset flag so we don't loop here
            let start = Instant::now();
            for i in (1..=3).rev() {
                ui::draw_countdown(&game, stdout, i)?;
                std::thread::sleep(Duration::from_secs(1));
            }
            // The countdown drew directly; the next presented
            // frame repaints from blank.
            presenter.invalidate();
            game.shift_timers(start.elapsed());
            last_frame = Instant::now();
            last_tick = Instant::now();
        }
        // Shared with the web frontend: difficulty, planet,
        // faction, food, skin, gear, vehicle, power-up and
        // accessibility assist all bend the same tick rate.
        let current_tick_rate = Duration::from_secs_f64(game.tick_rate_ms() / 1000.0);

        let mut timeout = current_tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));
        if game.state == GameState::Playing && !game.anim.reduced_motion {
            // Wake up between ticks to draw interpolated frames.
            timeout = timeout.min(Duration::from_millis(33));
        }

        while event::poll(timeout)? {
            // Use match to avoid collapsible_if lint without unstable features
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if matches!(key.code, KeyCode::Char('j' | 'J'))
                        && matches!(game.state, GameState::Playing | GameState::Paused)
                    {
                        game.anim.reduced_motion = !game.anim.reduced_motion;
                        game.stats.accessibility.reduced_motion = game.anim.reduced_motion;
                        game.save_stats();
                        game.chat_log.push_back((
                            if game.anim.reduced_motion {
                                "Reduced motion on (J to re-enable juice).".to_string()
                            } else {
                                "Animation & juice on (J for reduced motion).".to_string()
                            },
                            color::Color::Cyan,
                        ));
                    } else if matches!(key.code, KeyCode::Char('m' | 'M'))
                        && matches!(game.state, GameState::Playing | GameState::Paused)
                    {
                        let muted = audio.toggle_muted();
                        game.chat_log.push_back((
                            if muted {
                                "Audio muted (M to unmute).".to_string()
                            } else {
                                "Audio on (M to mute).".to_string()
                            },
                            color::Color::Cyan,
                        ));
                    } else if matches!(key.code, KeyCode::Char('l' | 'L'))
                        && matches!(game.state, GameState::Playing | GameState::Paused)
                    {
                        // Framebuffer Engine dial: diff presentation
                        // vs the legacy full-repaint renderer.
                        presenter.set_enabled(!presenter.enabled());
                        game.chat_log.push_back((
                            if presenter.enabled() {
                                format!(
                                    "Framebuffer diff rendering on (L for legacy). {}",
                                    presenter.stats.summary_lines()[0]
                                )
                            } else {
                                "Legacy full-repaint rendering (L for framebuffer diff)."
                                    .to_string()
                            },
                            color::Color::Cyan,
                        ));
                    } else if game.state == GameState::Menu && !game.menu_search_active {
                        match key.code {
                            KeyCode::Up | KeyCode::Down | KeyCode::Char('w' | 'W' | 's' | 'S') => {
                                audio.play(AudioEvent::UiMove);
                            }
                            KeyCode::Enter | KeyCode::Char(' ') => {
                                audio.play(AudioEvent::UiSelect);
                            }
                            KeyCode::Esc => audio.play(AudioEvent::UiBack),
                            _ => {}
                        }
                    }
                    let action = to_shared_key(key.code)
                        .map_or(KeyAction::Continue, |code| handle_key_event(code, &mut game));
                    match action {
                        KeyAction::Quit => {
                            game.save_game();
                            game.save_stats();
                            break 'mainloop;
                        },
                        KeyAction::BossKey => {
                            let boss_key_start = Instant::now();
                            handle_boss_key(&game, stdout);
                            presenter.invalidate();
                            game.shift_timers(boss_key_start.elapsed());
                            last_frame = Instant::now();
                            last_tick = Instant::now();
                        },
                        KeyAction::Continue => {},
                    }
                },
                Event::Resize(_, _) => {
                    // The grid is sized to the terminal; a resize
                    // repaints from blank at the new size, now,
                    // instead of leaving a torn frame until the
                    // next tick.
                    presenter.invalidate();
                    present_frame(&game, stdout, &mut presenter)?;
                    last_draw = Instant::now();
                },
                _ => {},
            }

            timeout = current_tick_rate
                .checked_sub(last_tick.elapsed())
                .unwrap_or_else(|| Duration::from_secs(0));
            if game.state == GameState::Playing && !game.anim.reduced_motion {
                timeout = timeout.min(Duration::from_millis(33));
            }
            if timeout.is_zero() {
                break;
            }
        }

        if last_tick.elapsed() >= current_tick_rate {
            if game.state == GameState::Playing {
                game.update();
            }
            if game.state == GameState::ReplayTheater {
                game.tick_replay();
                for event in game.drain_audio_events() {
                    audio.play(event);
                }
            }
            game.anim.advance(last_draw.elapsed().as_secs_f32());
            present_frame(&game, stdout, &mut presenter)?;
            last_tick = Instant::now();
            last_draw = Instant::now();
        } else if game.state == GameState::Playing
            && !game.anim.reduced_motion
            && last_draw.elapsed() >= Duration::from_millis(33)
        {
            // Sub-tick frame: alpha is how far between ticks we are;
            // renderers glide the snake and advance juice from it.
            game.anim.alpha =
                (last_tick.elapsed().as_secs_f32() / current_tick_rate.as_secs_f32()).min(1.0);
            game.anim.advance(last_draw.elapsed().as_secs_f32());
            if game.anim.needs_frame() {
                present_frame(&game, stdout, &mut presenter)?;
            }
            last_draw = Instant::now();
        }
    }

    Ok(presenter.stats)
}

/// Draw one frame through the Framebuffer Engine: the renderer
/// produces its usual full ANSI frame into a buffer, and the
/// presenter emits only the cells that changed (or the raw
/// frame verbatim in legacy mode / on parser fallback). The
/// grid is the terminal's size, so over-long lines clip at the
/// edge instead of wrapping and corrupting the rows below.
fn present_frame(
    game: &Game,
    stdout: &mut Stdout,
    presenter: &mut Presenter,
) -> io::Result<()> {
    let mut raw = Vec::new();
    ui::draw(game, &mut raw)?;
    let (width, height) =
        terminal::size().unwrap_or((game.width, game.height.saturating_add(10)));
    presenter.present(&raw, width, height, stdout)?;
    Ok(())
}


/// Convert a crossterm key code into the shared frontend-neutral
/// key the library's input handlers consume.
fn to_shared_key(code: KeyCode) -> Option<snake_game::keys::Key> {
    use snake_game::keys::Key;
    match code {
        KeyCode::Char(c) => Some(Key::Char(c)),
        KeyCode::Up => Some(Key::Up),
        KeyCode::Down => Some(Key::Down),
        KeyCode::Left => Some(Key::Left),
        KeyCode::Right => Some(Key::Right),
        KeyCode::Enter => Some(Key::Enter),
        KeyCode::Esc => Some(Key::Esc),
        KeyCode::Backspace => Some(Key::Backspace),
        KeyCode::Tab => Some(Key::Tab),
        KeyCode::F(n) => Some(Key::F(n)),
        _ => None,
    }
}


fn handle_boss_key(game: &Game, stdout: &mut Stdout) {
    // Boss Key: Fake terminal mode
    let _ = execute!(stdout, cursor::Show, terminal::LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();

    println!("user@workstation:~/projects/reports$ ");
    println!("user@workstation:~/projects/reports$ ./compile_report.sh");
    println!("Compiling report... [=================>         ] 65%");

    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);

    let _ = terminal::enable_raw_mode();
    let _ = execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide);
    let _ = ui::draw(game, stdout);
}
