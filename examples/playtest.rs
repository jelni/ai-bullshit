//! Headless playtest harness: drives the autopilot through real games and
//! reports how a run actually goes (score, food, survival, deaths, stalls),
//! so balance/feel changes can be judged on evidence instead of vibes.
//!
//! Usage: `cargo run --example playtest [ticks] [seeds]`
//! Defaults: 20000 ticks, seeds 1..=5, default board 40x20, Normal.

use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme};

fn play(mode: GameMode, seed: u64, max_ticks: u32) {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(seed);
    game.mode = mode;
    game.reset();
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.state = GameState::Playing;

    let start_lives = game.lives;
    let mut deaths = 0u32;
    let mut level_ups = 0u32;
    let mut last_food_tick = 0u32;
    let mut longest_food_gap = 0u32;
    let mut prev_food = game.food_eaten_session;
    let mut prev_just_died = false;
    let mut end = "tick cap".to_string();
    let mut audio_events = 0u32;
    let mut popup_peak = 0usize;
    let mut trauma_peak = 0.0f32;
    let mut eat_events = 0u32;
    let mut ticks_run = 0u32;

    for tick in 1..=max_ticks {
        ticks_run = tick;
        match game.state {
            GameState::Playing => game.update(),
            GameState::LevelUp => {
                level_ups += 1;
                if let Some(&chosen) = game.level_up_options.first() {
                    *game.in_game_upgrades.entry(chosen).or_insert(0) += 1;
                }
                game.state = GameState::Playing;
            }
            other => {
                end = format!("{other:?}");
                break;
            }
        }
        game.anim.advance(0.15);
        popup_peak = popup_peak.max(game.anim.juice.popups.len());
        trauma_peak = trauma_peak.max(game.anim.juice.trauma());
        for event in game.drain_audio_events() {
            audio_events += 1;
            if matches!(event, snake_game::audio::AudioEvent::Eat { .. }) {
                eat_events += 1;
            }
        }
        if game.just_died && !prev_just_died {
            deaths += 1;
        }
        prev_just_died = game.just_died;
        if game.food_eaten_session != prev_food {
            prev_food = game.food_eaten_session;
            longest_food_gap = longest_food_gap.max(tick - last_food_tick);
            last_food_tick = tick;
        }
    }
    longest_food_gap = longest_food_gap.max(ticks_run - last_food_tick);

    println!(
        "{mode:?} seed={seed} end={end} ticks={ticks_run} score={} food={} len={} lives={start_lives}->{} deaths={deaths} director_deaths={} best_chain={} grade={} ledger_food={} ledger_bonus={} ledger_pickup={} ledger_other={} grace_saves={} level_ups={level_ups} player_level={} longest_food_gap={longest_food_gap} banked_offers={} arena_phase={} arena_shifts={} arena_walls={} popup_peak={popup_peak} trauma_peak={trauma_peak:.2} audio_events={audio_events} eat_sounds={eat_events} death_msg={:?}",
        game.score,
        game.food_eaten_session,
        game.snake.body.len(),
        game.lives,
        game.director.deaths,
        game.director.combo.best_chain,
        game.director.grade(),
        game.director.ledger.food,
        game.director.ledger.bonus,
        game.director.ledger.pickup,
        game.director.ledger.other,
        game.director.grace_saves,
        game.player_level,
        game.pending_interrupts.len(),
        game.arena.phase,
        game.arena.shifts,
        game.arena.walls.len(),
        game.death_message,
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ticks: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(20_000);
    let seeds: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(5);
    for mode in [
        GameMode::SinglePlayer,
        GameMode::CrackSealer,
        GameMode::PotholePatcher,
        GameMode::GuardrailInstaller,
    ] {
        for seed in 1..=seeds {
            play(mode, seed, ticks);
        }
    }
}
