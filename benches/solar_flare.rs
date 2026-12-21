use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme};
use snake_game::snake::Point;

fn make_game() -> Game {
    let mut game = Game::new(40, 40, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SolarFlare;
    game.reset();
    game.state = GameState::Playing;
    game.xp_to_next_level = u32::MAX;
    game.lives = u32::MAX;
    game.solar_flare.core = Some(Point {
        x: 20,
        y: 20,
    });
    game
}

fn bench_solar_queries(c: &mut Criterion) {
    let mut game = make_game();
    game.solar_flare.charge = 3;
    game.solar_flare.blast.insert(Point {
        x: 20,
        y: 25,
    });
    game.solar_flare.blast_ttl = 2;
    let core = Point {
        x: 20,
        y: 20,
    };
    let queried = Point {
        x: 20,
        y: 25,
    };
    let mut group = c.benchmark_group("solar_flare/queries");
    group.bench_function("cross_cells", |b| {
        b.iter(|| game.solar_cross_cells(core));
    });
    group.bench_function("warning_cells", |b| {
        b.iter(|| game.solar_warning_cells());
    });
    group.bench_function("blocks", |b| {
        b.iter(|| game.solar_blocks(queried));
    });
    group.bench_function("verified_safety", |b| {
        b.iter(|| game.is_safe_final_p(queried, 1, 1));
    });
    group.finish();
}

fn bench_solar_updates(c: &mut Criterion) {
    let mut group = c.benchmark_group("solar_flare/update");
    group.bench_function("autopilot_64_ticks", |b| {
        b.iter_batched(
            || {
                let mut game = make_game();
                game.auto_pilot = true;
                game
            },
            |mut game| {
                for _ in 0..64 {
                    game.update();
                    if game.state != GameState::Playing {
                        game.state = GameState::Playing;
                    }
                }
            },
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

criterion_group!(benches, bench_solar_queries, bench_solar_updates);
criterion_main!(benches);
