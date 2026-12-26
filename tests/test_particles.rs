//! Particle engine: bursts, trails, ambient motes, physics.
//! Regression target: the year-old stub sprayed uniform dots with
//! no gravity/drag/fade, an unbounded vec, and — worst — spawning
//! consumed `Game::rng`, so visuals perturbed seeded gameplay.

use rand::SeedableRng;
use snake_game::color::Color;
use snake_game::game::{
    Difficulty, Game, GameMode, GameState, Particle, ParticleEngine, ParticleKind, Theme,
    MAX_PARTICLES, REDUCED_MOTION_DENSITY,
};
use snake_game::snake::Point;

#[test]
fn legacy_burst_spawns_requested_count_with_symbol() {
    let mut fx = ParticleEngine::default();
    fx.burst_legacy(10.0, 10.0, 20, Color::Red, 'x');
    assert_eq!(fx.len(), 20);
    assert!(fx.iter().all(|p| p.symbol == 'x' && p.color == Color::Red));
    assert_eq!(fx.spawned_total, 20);
    assert_eq!(fx.peak, 20);
}

#[test]
fn spawning_never_consumes_gameplay_rng() {
    // Two identical seeded games; one sprays particles every tick,
    // the other does not. Food placement must stay identical.
    let mut quiet = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    let mut loud = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    for game in [&mut quiet, &mut loud] {
        game.rng = rand::rngs::StdRng::seed_from_u64(42);
        game.mode = GameMode::SinglePlayer;
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.state = GameState::Playing;
    }
    for _ in 0..300 {
        loud.spawn_particles(20.0, 10.0, 30, Color::Yellow, '*');
        quiet.update();
        loud.update();
        assert_eq!(quiet.food, loud.food, "visuals shifted food spawn");
        assert_eq!(quiet.score, loud.score);
        if quiet.state != GameState::Playing {
            break;
        }
    }
}

#[test]
fn gravity_pulls_sparks_down_and_drag_slows_them() {
    let mut fx = ParticleEngine::default();
    let mut p = Particle::new(20.0, 5.0, 1.0, 0.0, 100.0, ParticleKind::Spark, Color::Red);
    p.symbol = '*';
    fx.push(p);
    for _ in 0..10 {
        fx.step(40, 20);
    }
    let p = fx.iter().next().expect("still alive");
    assert!(p.y > 5.0, "gravity should pull down, y={}", p.y);
    assert!(p.vx < 1.0 && p.vx > 0.0, "drag should slow, vx={}", p.vx);
}

#[test]
fn particles_bounce_off_floor_and_stay_in_board() {
    let mut fx = ParticleEngine::default();
    fx.push(Particle::new(
        20.0,
        17.5,
        0.0,
        2.0,
        100.0,
        ParticleKind::Shatter,
        Color::Green,
    ));
    let mut bounced = false;
    for _ in 0..30 {
        fx.step(40, 20);
        let p = fx.iter().next().expect("still alive");
        assert!(p.x >= 1.0 && p.x <= 38.0 && p.y >= 1.0 && p.y <= 18.0);
        if p.vy < 0.0 {
            bounced = true;
        }
    }
    assert!(bounced, "shatter fragment should bounce off the floor");
}

#[test]
fn glyphs_shrink_as_particles_age() {
    let mut fx = ParticleEngine::default();
    fx.push(Particle::new(
        20.0,
        10.0,
        0.0,
        0.0,
        10.0,
        ParticleKind::Spark,
        Color::Yellow,
    ));
    assert_eq!(fx.iter().next().unwrap().symbol, '✦');
    for _ in 0..8 {
        fx.step(40, 20);
    }
    let p = fx.iter().next().expect("still alive");
    assert_eq!(p.symbol, '•', "aged spark should shrink, got {}", p.symbol);
    for _ in 0..3 {
        fx.step(40, 20);
    }
    assert!(fx.is_empty(), "expired particles are culled");
}

#[test]
fn cap_evicts_oldest_and_never_exceeds_max() {
    let mut fx = ParticleEngine::default();
    for _ in 0..40 {
        fx.burst_legacy(20.0, 10.0, 100, Color::White, '*');
        assert!(fx.len() <= MAX_PARTICLES);
    }
    assert_eq!(fx.spawned_total, 4000);
    assert!(fx.peak <= MAX_PARTICLES);
}

#[test]
fn eat_burst_scales_with_chain_and_includes_ring() {
    let mut cold = ParticleEngine::default();
    cold.eat_burst(20.0, 10.0, 0);
    let mut hot = ParticleEngine::default();
    hot.eat_burst(20.0, 10.0, 20);
    assert!(hot.len() > cold.len() + 15, "hot {} vs cold {}", hot.len(), cold.len());
    assert!(cold.iter().any(|p| p.kind == ParticleKind::Ring));
    assert!(cold.iter().any(|p| p.kind == ParticleKind::Spark));
}

#[test]
fn death_shatter_sprays_along_body() {
    let body: Vec<Point> = (5..35).map(|x| Point { x, y: 10 }).collect();
    let mut fx = ParticleEngine::default();
    fx.death_shatter(&body, Color::Green);
    assert!(fx.len() >= 40, "shatter too small: {}", fx.len());
    let min_x = fx.iter().map(|p| p.x).fold(f32::MAX, f32::min);
    let max_x = fx.iter().map(|p| p.x).fold(f32::MIN, f32::max);
    assert!(max_x - min_x > 20.0, "fragments should span the body");
    assert!(fx.iter().any(|p| p.kind == ParticleKind::Ring));
}

#[test]
fn confetti_launches_upward_and_flutters() {
    let mut fx = ParticleEngine::default();
    fx.contract_confetti(20.0, 10.0, 5);
    assert!(fx.len() >= 30);
    assert!(fx.iter().all(|p| p.kind == ParticleKind::Confetti));
    assert!(fx.iter().all(|p| p.vy < 0.0), "confetti launches up");
    let colors: std::collections::HashSet<String> =
        fx.iter().map(|p| format!("{:?}", p.color)).collect();
    assert!(colors.len() >= 3, "confetti should be multicolored");
}

#[test]
fn reduced_motion_thins_bursts_and_stands_down_trail_and_ambient() {
    let mut fx = ParticleEngine::default();
    fx.density = REDUCED_MOTION_DENSITY;
    fx.burst_legacy(20.0, 10.0, 40, Color::Red, '*');
    assert_eq!(fx.len(), 10);
    fx.trail_ember(20.0, 10.0, 12);
    assert_eq!(fx.len(), 10, "no trail under reduced motion");
    for _ in 0..100 {
        fx.ambient(40, 20);
    }
    assert_eq!(fx.len(), 10, "no ambient motes under reduced motion");
    // But feedback never fully vanishes.
    let mut tiny = ParticleEngine::default();
    tiny.density = REDUCED_MOTION_DENSITY;
    tiny.burst_legacy(20.0, 10.0, 1, Color::Red, '*');
    assert_eq!(tiny.len(), 1);
}

#[test]
fn ambient_motes_trickle_and_drift() {
    let mut fx = ParticleEngine::default();
    for _ in 0..200 {
        fx.ambient(40, 20);
        fx.step(40, 20);
    }
    assert!(!fx.is_empty(), "motes should accumulate");
    assert!(fx.iter().all(|p| p.kind == ParticleKind::Mote));
    assert!(fx.len() < 120, "trickle stays sparse: {}", fx.len());
}

#[test]
fn arena_dust_samples_walls() {
    let walls: Vec<Point> = (2..38).map(|x| Point { x, y: 3 }).collect();
    let mut fx = ParticleEngine::default();
    fx.arena_dust(&walls);
    assert!(fx.len() >= 20);
    assert!(fx.iter().all(|p| p.kind == ParticleKind::Dust));
}

#[test]
fn engine_is_deterministic() {
    let mut a = ParticleEngine::default();
    let mut b = ParticleEngine::default();
    for fx in [&mut a, &mut b] {
        fx.eat_burst(10.0, 10.0, 7);
        fx.contract_confetti(20.0, 8.0, 3);
        for _ in 0..5 {
            fx.step(40, 20);
        }
    }
    let pa: Vec<(i32, i32)> = a
        .iter()
        .map(|p| ((p.x * 100.0) as i32, (p.y * 100.0) as i32))
        .collect();
    let pb: Vec<(i32, i32)> = b
        .iter()
        .map(|p| ((p.x * 100.0) as i32, (p.y * 100.0) as i32))
        .collect();
    assert_eq!(pa, pb);
}

#[test]
fn reset_clears_particles_and_counters() {
    let mut fx = ParticleEngine::default();
    fx.eat_burst(10.0, 10.0, 5);
    assert!(!fx.is_empty());
    fx.reset();
    assert!(fx.is_empty());
    assert_eq!(fx.spawned_total, 0);
    assert_eq!(fx.peak, 0);
}

#[test]
fn live_game_emits_fx_while_playing() {
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.mode = GameMode::CrackSealer;
    game.reset();
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.state = GameState::Playing;
    for _ in 0..600 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
    }
    assert!(
        game.particles.spawned_total > 200,
        "expected ambient+trail+eat fx, spawned={}",
        game.particles.spawned_total
    );
    assert!(game.particles.peak > 10);
    assert!(game.particles.len() <= MAX_PARTICLES);
}
