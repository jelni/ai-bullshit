use criterion::{Criterion, criterion_group, criterion_main};
use snake_game::game::{Difficulty, Game, GameState, Theme, follow_flow_field, generate_flow_field};
use snake_game::snake::Point;

fn make_game(width: u16, height: u16, with_walls: bool) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.state = GameState::Playing;
    game.obstacles.clear();
    if with_walls {
        for x in 5..(width - 5) {
            game.obstacles.insert(Point { x, y: height / 2 });
        }
        for y in 5..(height / 2) {
            game.obstacles.insert(Point { x: width / 2, y });
        }
    }
    game
}

fn bench_generate(c: &mut Criterion) {
    let mut group = c.benchmark_group("flow_field/generate");
    for (w, h) in [(20u16, 20u16), (40, 40), (80, 80)] {
        let game = make_game(w, h, true);
        let single = vec![Point {
            x: w - 2,
            y: h - 2,
        }];
        group.bench_with_input(format!("single_target_{w}x{h}"), &(w, h), |b, _| {
            b.iter(|| generate_flow_field(&game, &single));
        });
        let many: Vec<Point> = (0..5)
            .map(|i| Point {
                x: 1 + i * (w / 6),
                y: 1 + i * (h / 6),
            })
            .collect();
        group.bench_with_input(format!("five_targets_{w}x{h}"), &(w, h), |b, _| {
            b.iter(|| generate_flow_field(&game, &many));
        });
    }
    group.finish();
}

fn bench_follow(c: &mut Criterion) {
    let mut group = c.benchmark_group("flow_field/follow");
    let game = make_game(40, 40, true);
    let targets = vec![Point { x: 38, y: 38 }];
    let field = generate_flow_field(&game, &targets);
    let start = Point { x: 2, y: 2 };
    group.bench_function("follow_to_target", |b| {
        b.iter(|| follow_flow_field(&game, &field, start, &targets));
    });
    group.finish();
}

criterion_group!(benches, bench_generate, bench_follow);
criterion_main!(benches);
