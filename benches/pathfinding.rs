use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use snake_game::game::{Difficulty, Game, GameState, Theme};
use snake_game::snake::{Direction, Point};

fn make_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.state = GameState::Playing;
    game.obstacles.clear();
    game
}

fn make_walled_game(width: u16, height: u16) -> Game {
    let mut game = make_game(width, height);
    for x in 5..(width - 5) {
        game.obstacles.insert(Point { x, y: height / 2 });
    }
    game
}

fn bench_astar(c: &mut Criterion) {
    let mut group = c.benchmark_group("pathfinding/astar");
    let game = make_game(40, 40);
    let start = Point { x: 2, y: 2 };
    let near = Point { x: 10, y: 10 };
    let far = Point { x: 38, y: 38 };
    group.bench_function("short_distance", |b| {
        b.iter(|| game.astar_pathfind(start, near, 1));
    });
    group.bench_function("long_distance", |b| {
        b.iter(|| game.astar_pathfind(start, far, 1));
    });
    group.bench_function("unreachable", |b| {
        b.iter(|| game.astar_pathfind(start, Point { x: 0, y: 0 }, 1));
    });

    let walled = make_walled_game(40, 40);
    group.bench_function("around_wall", |b| {
        b.iter(|| walled.astar_pathfind(start, far, 1));
    });
    group.finish();
}

fn bench_bot_pathfinding(c: &mut Criterion) {
    let mut group = c.benchmark_group("pathfinding/bot");
    let game = make_game(40, 40);
    let start = game.snake.head();
    let target = game.food;
    group.bench_function("bot_smart_pathfind", |b| {
        b.iter(|| game.bot_smart_pathfind(start, target, 1));
    });
    group.bench_function("astar_search_verified", |b| {
        b.iter(|| game.astar_search_verified(start, Some(Direction::Up), &[target], 1));
    });
    group.bench_function("astar_search_verified_contested", |b| {
        b.iter(|| game.astar_search_verified_contested(start, Some(Direction::Up), &[target], 1));
    });
    group.bench_function("hunting_move", |b| {
        b.iter(|| game.hunting_move(start, Some(Direction::Up), 1));
    });

    group.bench_function("calculate_autopilot_move", |b| {
        b.iter_batched(
            || {
                let mut g = make_game(40, 40);
                g.auto_pilot = true;
                g
            },
            |mut g| g.calculate_autopilot_move(),
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

fn bench_safety_checks(c: &mut Criterion) {
    let mut group = c.benchmark_group("pathfinding/safety");
    let game = make_game(40, 40);
    let start = Point { x: 2, y: 2 };
    let target = Point { x: 38, y: 38 };

    group.bench_function("get_final_p_no_portals", |b| {
        b.iter(|| game.get_final_p(target));
    });
    group.bench_function("get_final_p_lethal_border", |b| {
        b.iter(|| game.get_final_p(Point { x: 39, y: 38 }));
    });

    let mut portal_game = make_game(40, 40);
    portal_game.portals = Some((Point { x: 5, y: 5 }, Point { x: 35, y: 35 }));
    group.bench_function("get_final_p_portal", |b| {
        b.iter(|| portal_game.get_final_p(Point { x: 5, y: 5 }));
    });

    group.bench_function("is_safe_final_p", |b| {
        b.iter(|| game.is_safe_final_p(target, 0, 1));
    });

    let path: Vec<Point> = (0..20)
        .map(|i| Point {
            x: 2 + i.min(18),
            y: 2,
        })
        .collect();
    group.bench_function("path_is_safe", |b| {
        b.iter(|| game.path_is_safe(start, &path, &[target], 1));
    });
    group.bench_function("reachable_space_after_path", |b| {
        b.iter(|| game.reachable_space_after_path(start, &path, 1));
    });
    group.finish();
}

fn bench_zone_queries(c: &mut Criterion) {
    let mut group = c.benchmark_group("pathfinding/zone");
    let mut game = make_game(60, 60);
    game.mode = snake_game::game::GameMode::BattleRoyale;
    game.safe_zone_margin = 5;
    let p = Point { x: 30, y: 30 };
    group.bench_function("within_safe_zone", |b| {
        b.iter(|| game.within_safe_zone(p, 10));
    });
    group.bench_function("zone_margin_at", |b| {
        b.iter(|| game.zone_margin_at(10));
    });
    group.bench_function("travel_dist", |b| {
        b.iter(|| game.travel_dist(Point { x: 0, y: 0 }, p, false));
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_astar,
    bench_bot_pathfinding,
    bench_safety_checks,
    bench_zone_queries
);
criterion_main!(benches);
