use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use snake_game::game::{Difficulty, Game, GameState, SaveState, Theme};

fn make_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.state = GameState::Playing;
    game
}

fn save_path(name: &str) -> String {
    std::env::temp_dir()
        .join(format!("snake_game_bench_{name}.json"))
        .to_string_lossy()
        .into_owned()
}

fn bench_save(c: &mut Criterion) {
    let mut group = c.benchmark_group("serialization/save");
    for (w, h) in [(20u16, 20u16), (40, 40), (80, 80)] {
        let game = make_game(w, h);
        let path = save_path(&format!("save_{w}x{h}"));
        group.bench_with_input(format!("save_game_to_file_{w}x{h}"), &(w, h), |b, _| {
            b.iter(|| game.save_game_to_file(&path));
        });
    }
    group.finish();
}

fn bench_serde_round_trip(c: &mut Criterion) {
    let mut group = c.benchmark_group("serialization/serde");
    let game = make_game(40, 40);
    let path = save_path("round_trip");
    game.save_game_to_file(&path);
    let json = std::fs::read_to_string(&path).expect("saved game should be readable");

    group.bench_function("deserialize_save_state", |b| {
        b.iter(|| {
            let state: SaveState = serde_json::from_str(&json).expect("should parse");
            std::hint::black_box(state);
        });
    });
    group.bench_function("round_trip", |b| {
        b.iter(|| {
            let state: SaveState = serde_json::from_str(&json).expect("should parse");
            let serialized = serde_json::to_string(&state).expect("should serialize");
            std::hint::black_box(serialized);
        });
    });
    group.finish();
}

fn bench_load(c: &mut Criterion) {
    let mut group = c.benchmark_group("serialization/load");
    let dir = std::env::temp_dir().join("snake_game_bench_load");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let game = make_game(40, 40);
    game.save_game_to_file(&dir.join("savegame.json").to_string_lossy());
    std::env::set_current_dir(&dir).expect("chdir to temp dir");

    group.bench_function("load_game_from_disk", |b| {
        b.iter_batched(
            || make_game(40, 40),
            |mut g| g.load_game(),
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

criterion_group!(benches, bench_save, bench_serde_round_trip, bench_load);
criterion_main!(benches);
