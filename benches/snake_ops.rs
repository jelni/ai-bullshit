use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use snake_game::snake::{Point, Snake};

fn make_long_snake(len: usize) -> Snake {
    let mut snake = Snake::new(Point { x: 50, y: 50 });
    snake.body.clear();
    snake.body_map.clear();
    for i in 0..len {
        let p = Point {
            x: 50,
            y: 50 + u16::try_from(i).unwrap_or(u16::MAX),
        };
        snake.body.push_back(p);
        *snake.body_map.entry(p).or_insert(0) += 1;
    }
    snake
}

fn bench_snake(c: &mut Criterion) {
    let mut group = c.benchmark_group("snake/ops");
    group.bench_function("new", |b| b.iter(|| Snake::new(Point { x: 50, y: 50 })));

    for len in [10usize, 100, 500] {
        group.bench_with_input(format!("move_to_grow_{len}"), &len, |b, &len| {
            b.iter_batched(
                || make_long_snake(len),
                |mut s| s.move_to(Point { x: 49, y: 49 }, true),
                BatchSize::SmallInput,
            );
        });
        group.bench_with_input(format!("move_to_no_grow_{len}"), &len, |b, &len| {
            b.iter_batched(
                || make_long_snake(len),
                |mut s| s.move_to(Point { x: 49, y: 49 }, false),
                BatchSize::SmallInput,
            );
        });
        group.bench_with_input(format!("rebuild_map_{len}"), &len, |b, &len| {
            b.iter_batched(
                || {
                    let mut s = make_long_snake(len);
                    s.body_map.clear();
                    s
                },
                |mut s| s.rebuild_map(),
                BatchSize::SmallInput,
            );
        });
        group.bench_with_input(format!("shrink_tail_{len}"), &len, |b, &len| {
            b.iter_batched(
                || make_long_snake(len),
                |mut s| s.shrink_tail(),
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

criterion_group!(benches, bench_snake);
criterion_main!(benches);
