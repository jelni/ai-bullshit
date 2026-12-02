use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use rand::SeedableRng;
use rand::rngs::StdRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme};

fn make_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.state = GameState::Playing;
    game
}

fn bench_obstacle_generators(c: &mut Criterion) {
    let mut group = c.benchmark_group("map_generation/obstacles");
    for (w, h) in [(40u16, 40u16), (80, 80), (120, 120)] {
        group.bench_with_input(format!("maze_{w}x{h}"), &(w, h), |b, &(w, h)| {
            b.iter_batched(
                || StdRng::seed_from_u64(42),
                |mut rng| Game::generate_maze_obstacles(w, h, &mut rng),
                BatchSize::SmallInput,
            );
        });
        group.bench_with_input(format!("cave_{w}x{h}"), &(w, h), |b, &(w, h)| {
            b.iter_batched(
                || StdRng::seed_from_u64(42),
                |mut rng| Game::generate_cave_obstacles(w, h, &mut rng),
                BatchSize::SmallInput,
            );
        });
        group.bench_with_input(format!("dungeon_{w}x{h}"), &(w, h), |b, &(w, h)| {
            b.iter_batched(
                || StdRng::seed_from_u64(42),
                |mut rng| Game::generate_dungeon_obstacles(w, h, &mut rng),
                BatchSize::SmallInput,
            );
        });
    }
    let game = make_game(40, 40);
    group.bench_function("campaign_map_level_1", |b| {
        b.iter(|| game.generate_campaign_obstacles());
    });
    group.finish();
}

fn bench_mode_evolution(c: &mut Criterion) {
    let mut group = c.benchmark_group("map_generation/mode_evolution");
    for (w, h) in [(40u16, 40u16), (80, 80)] {
        group.bench_with_input(format!("game_of_life_{w}x{h}"), &(w, h), |b, &(w, h)| {
            b.iter_batched(
                || {
                    let mut game = make_game(w, h);
                    game.mode = GameMode::Evolution;
                    game.obstacles = Game::generate_cave_obstacles(w, h, &mut StdRng::seed_from_u64(7));
                    game
                },
                |mut game| game.evolve_game_of_life(),
                BatchSize::SmallInput,
            );
        });
        group.bench_with_input(format!("rise_flood_{w}x{h}"), &(w, h), |b, &(w, h)| {
            b.iter_batched(
                || {
                    let mut game = make_game(w, h);
                    game.mode = GameMode::Flood;
                    game
                },
                |mut game| game.rise_flood(),
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

fn bench_campaign_maps(c: &mut Criterion) {
    let mut group = c.benchmark_group("map_generation/campaign");
    for level in [1u32, 5, 10, 25, 50] {
        group.bench_with_input(format!("campaign_obstacles_level_{level}"), &level, |b, &level| {
            b.iter_batched(
                || {
                    let mut g = make_game(40, 40);
                    g.campaign_level = level;
                    g
                },
                |g| g.generate_campaign_obstacles(),
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_obstacle_generators,
    bench_mode_evolution,
    bench_campaign_maps
);
criterion_main!(benches);
