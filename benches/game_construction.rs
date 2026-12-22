use criterion::{Criterion, criterion_group, criterion_main};
use snake_game::game::{Difficulty, Game, Theme};

fn bench_isolated_construction(c: &mut Criterion) {
    let mut group = c.benchmark_group("game_construction/isolated");
    for (w, h) in [(20u16, 20u16), (40, 40), (80, 80), (120, 120)] {
        group.bench_with_input(format!("new_{w}x{h}"), &(w, h), |b, &(w, h)| {
            b.iter(|| {
                std::hint::black_box(Game::new(
                    w,
                    h,
                    false,
                    'x',
                    Theme::Classic,
                    Difficulty::Normal,
                ));
            });
        });
    }
    group.finish();
}

criterion_group!(benches, bench_isolated_construction);
criterion_main!(benches);
