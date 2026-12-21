use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use snake_game::game::{Difficulty, Game, MENU_ENTRIES, Theme, menu_window_start};
use std::hint::black_box;

fn make_game() -> Game {
    Game::new(40, 40, false, 'x', Theme::Classic, Difficulty::Normal)
}

fn bench_menu_window(c: &mut Criterion) {
    let mut group = c.benchmark_group("menu/window");
    for visible_rows in [1, 8, 32] {
        group.bench_with_input(format!("rows_{visible_rows}"), &visible_rows, |b, &rows| {
            b.iter(|| {
                for selection in [0, 64, 90, 162, MENU_ENTRIES.len() - 1] {
                    black_box(menu_window_start(black_box(selection), black_box(rows)));
                }
            });
        });
    }
    group.finish();
}

fn bench_menu_navigation(c: &mut Criterion) {
    let mut group = c.benchmark_group("menu/navigation");
    group.bench_function("full_cycle", |b| {
        b.iter_batched(
            make_game,
            |mut game| {
                for _ in 0..MENU_ENTRIES.len() {
                    game.select_next_menu_entry();
                }
                for _ in 0..MENU_ENTRIES.len() {
                    game.select_previous_menu_entry();
                }
                black_box(game.menu_selection);
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("selected_entry", |b| {
        b.iter_batched(
            make_game,
            |mut game| {
                for index in [0, 64, 90, 162, MENU_ENTRIES.len() - 1] {
                    game.menu_selection = index;
                    black_box(game.selected_menu_entry());
                }
            },
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

fn bench_menu_activation(c: &mut Criterion) {
    let mut group = c.benchmark_group("menu/activation");
    group.bench_function("single_player_reset", |b| {
        b.iter_batched(make_game, |mut game| game.activate_menu_selection(), BatchSize::SmallInput);
    });
    group.bench_function("open_settings", |b| {
        b.iter_batched(
            || {
                let mut game = make_game();
                game.menu_selection =
                    MENU_ENTRIES.iter().position(|entry| entry.label == "Settings").unwrap_or(0);
                game
            },
            |mut game| game.activate_menu_selection(),
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

criterion_group!(benches, bench_menu_window, bench_menu_navigation, bench_menu_activation);
criterion_main!(benches);
