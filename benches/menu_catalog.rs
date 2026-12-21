use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use snake_game::game::{filtered_menu_items, menu_page};

fn bench_menu_catalog(c: &mut Criterion) {
    let mut group = c.benchmark_group("menu_catalog");
    for query in ["", "hazard", "hornet", "no matching entry"] {
        group.bench_with_input(BenchmarkId::new("filter", query), &query, |b, query| {
            b.iter(|| filtered_menu_items(black_box(*query), false));
        });
    }
    group.bench_function("playable_filter", |b| {
        b.iter(|| filtered_menu_items(black_box("multiplayer"), true));
    });
    group.bench_function("page", |b| {
        b.iter(|| menu_page(black_box("hazard"), black_box(40), false, black_box(12)));
    });
    group.finish();
}

criterion_group!(benches, bench_menu_catalog);
criterion_main!(benches);
