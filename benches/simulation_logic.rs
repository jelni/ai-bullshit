use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use snake_game::game::{
    BountyType, Boulder, Comet, Difficulty, Game, GameMode, GameState, Meteor, QuestType, Theme,
};
use snake_game::snake::{Direction, Point, Snake};

fn make_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.state = GameState::Playing;
    game
}

fn bench_meta_systems(c: &mut Criterion) {
    let mut group = c.benchmark_group("simulation/meta");
    group.bench_function("update_stock_market", |b| {
        b.iter_batched(
            || make_game(40, 40),
            |mut g| g.update_stock_market(),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("check_achievements", |b| {
        b.iter_batched(
            || make_game(40, 40),
            |mut g| g.check_achievements(),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("update_elo_win", |b| {
        b.iter_batched(
            || make_game(40, 40),
            |mut g| g.update_elo(true, false),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("update_high_scores", |b| {
        b.iter_batched(
            || make_game(40, 40),
            |mut g| g.update_high_scores(),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("gain_xp", |b| {
        b.iter_batched(
            || make_game(40, 40),
            |mut g| g.gain_xp(100),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("update_quest_progress", |b| {
        b.iter_batched(
            || make_game(40, 40),
            |mut g| g.update_quest_progress(QuestType::ReachScore, 10),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("update_bounty_progress", |b| {
        b.iter_batched(
            || make_game(40, 40),
            |mut g| g.update_bounty_progress(BountyType::SurviveTime(0), 1),
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

fn bench_history(c: &mut Criterion) {
    let mut group = c.benchmark_group("simulation/history");
    group.bench_function("save_history_state", |b| {
        b.iter_batched(
            || make_game(40, 40),
            |mut g| g.save_history_state(),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("rewind_time", |b| {
        b.iter_batched(
            || {
                let mut g = make_game(40, 40);
                for _ in 0..10 {
                    g.save_history_state();
                }
                g
            },
            |mut g| g.rewind_time(),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("handle_autopilot_moves", |b| {
        b.iter_batched(
            || {
                let mut g = make_game(40, 40);
                g.auto_pilot = true;
                g
            },
            |mut g| g.handle_autopilot_moves(),
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

fn bench_hazard_projections(c: &mut Criterion) {
    let mut group = c.benchmark_group("simulation/hazard_projection");
    let game = make_game(40, 40);
    let meteor = Meteor {
        position: Point { x: 20, y: 20 },
        timer: 5,
        vx: 1,
    };
    let boulder = Boulder {
        position: Point { x: 10, y: 10 },
        dir: Direction::Right,
    };
    let comet = Comet {
        position: Point { x: 5, y: 5 },
        dx: 1,
        dy: 1,
    };
    group.bench_function("meteor_impact_cells", |b| {
        b.iter(|| game.meteor_impact_cells());
    });
    group.bench_function("meteor_position_after", |b| {
        b.iter(|| game.meteor_position_after(meteor, 10));
    });
    group.bench_function("boulder_position_after", |b| {
        b.iter(|| game.boulder_position_after(boulder, 10));
    });
    group.bench_function("comet_position_after", |b| {
        b.iter(|| game.comet_position_after(comet, 10));
    });
    group.finish();
}

fn bench_hazard_queries(c: &mut Criterion) {
    let mut group = c.benchmark_group("simulation/hazard_queries");
    let mut game = make_game(40, 40);
    game.mode = GameMode::Thornfield;
    for x in 10..30 {
        game.thorn_tiles.insert(Point { x, y: 20 });
    }
    game.lighthouse_cells = (0..40)
        .map(|i| Point { x: i, y: i })
        .collect();
    game.resonance_blast = (0..40)
        .map(|i| Point { x: i, y: 39 - i })
        .collect();
    let p = Point { x: 20, y: 20 };
    group.bench_function("thorn_lashes", |b| b.iter(|| game.thorn_lashes(p)));
    group.bench_function("crossfire_beam_cell", |b| {
        b.iter(|| game.crossfire_beam_cell(p));
    });
    group.bench_function("crossfire_danger_cell", |b| {
        b.iter(|| game.crossfire_danger_cell(p));
    });
    group.bench_function("lighthouse_beam_cell", |b| {
        b.iter(|| game.lighthouse_beam_cell(p));
    });
    group.bench_function("lighthouse_danger_cell", |b| {
        b.iter(|| game.lighthouse_danger_cell(p));
    });
    group.bench_function("resonance_ring_cell", |b| {
        b.iter(|| game.resonance_ring_cell(p));
    });
    group.bench_function("resonance_blast_cell", |b| {
        b.iter(|| game.resonance_blast_cell(p));
    });
    group.bench_function("resonance_danger_cell", |b| {
        b.iter(|| game.resonance_danger_cell(p));
    });
    group.bench_function("is_door", |b| b.iter(|| game.is_door(p)));
    group.finish();
}

fn meteor_safety_game() -> Game {
    let mut game = make_game(30, 30);
    game.mode = GameMode::BattleRoyale;
    game.safe_zone_margin = 3;
    game.obstacles.clear();
    game.bosses.clear();
    game.lasers.clear();
    game.mines.clear();
    game.player2 = None;
    game.bots.clear();
    game.snake = Snake::new(Point { x: 18, y: 13 });
    game.snake.direction = Direction::Up;
    game.snake.body = [
        Point { x: 18, y: 13 },
        Point { x: 18, y: 14 },
        Point { x: 18, y: 15 },
        Point { x: 18, y: 16 },
    ]
    .into_iter()
    .collect();
    game.snake.rebuild_map();
    game.food = Point { x: 10, y: 10 };
    game.meteors.push(Meteor {
        position: Point { x: 18, y: 8 },
        timer: 1,
        vx: 0,
    });
    game
}

fn bench_autopilot_meteor_safety(c: &mut Criterion) {
    let mut group = c.benchmark_group("simulation/autopilot_meteor_safety");
    let game = meteor_safety_game();
    let start = game.snake.head();
    let path: Vec<Point> = (0..6)
        .map(|offset| Point {
            x: 17 - offset,
            y: 13,
        })
        .collect();
    group.bench_function("vertical_meteor_body_replay", |b| {
        b.iter(|| game.path_is_safe(start, &path, &[], 1));
    });
    group.bench_function("battle_royale_escape_selection", |b| {
        b.iter_batched(
            meteor_safety_game,
            |mut game| game.calculate_autopilot_move(),
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_meta_systems,
    bench_history,
    bench_hazard_projections,
    bench_hazard_queries,
    bench_autopilot_meteor_safety
);
criterion_main!(benches);
