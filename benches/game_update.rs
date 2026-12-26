use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme};
use snake_game::snake::Snake;

fn make_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.state = GameState::Playing;
    game
}

fn bench_update_board_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("game_update/board_size");
    for (w, h) in [(20u16, 20u16), (40, 40), (80, 80), (120, 120)] {
        group.bench_with_input(format!("single_player_{w}x{h}"), &(w, h), |b, &(w, h)| {
            b.iter_batched(
                || make_game(w, h),
                |mut game| game.update(),
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

fn bench_update_modes(c: &mut Criterion) {
    let modes = [
        ("single_player", GameMode::SinglePlayer),
        ("campaign", GameMode::Campaign),
        ("battle_royale", GameMode::BattleRoyale),
        ("asteroids", GameMode::Asteroids),
        ("zombie", GameMode::Zombie),
        ("flood", GameMode::Flood),
        ("evolution", GameMode::Evolution),
        ("meteor_shower", GameMode::MeteorShower),
        ("storm", GameMode::Storm),
        ("conveyor", GameMode::Conveyor),
        ("hornet_nest", GameMode::HornetNest),
        ("locust_swarm", GameMode::LocustSwarm),
        ("overgrowth", GameMode::Overgrowth),
        ("knightfall", GameMode::Knightfall),
        ("express_train", GameMode::ExpressTrain),
        ("roomba", GameMode::Roomba),
        ("lawnmower", GameMode::Lawnmower),
        ("forklift", GameMode::Forklift),
        ("zamboni", GameMode::Zamboni),
        ("harvester", GameMode::Harvester),
        ("bulldozer", GameMode::Bulldozer),
        ("cement_mixer", GameMode::CementMixer),
        ("garbage_truck", GameMode::GarbageTruck),
        ("street_sweeper", GameMode::StreetSweeper),
        ("fire_truck", GameMode::FireTruck),
        ("ambulance", GameMode::Ambulance),
        ("police_car", GameMode::PoliceCar),
        ("ice_cream_truck", GameMode::IceCreamTruck),
        ("mail_truck", GameMode::MailTruck),
        ("tow_truck", GameMode::TowTruck),
        ("snowplow", GameMode::Snowplow),
        ("excavator", GameMode::Excavator),
        ("crane", GameMode::Crane),
        ("dump_truck", GameMode::DumpTruck),
        ("asphalt_paver", GameMode::AsphaltPaver),
        ("wheel_loader", GameMode::WheelLoader),
        ("skid_steer_loader", GameMode::SkidSteerLoader),
        ("backhoe_loader", GameMode::BackhoeLoader),
        ("motor_grader", GameMode::MotorGrader),
        ("water_truck", GameMode::WaterTruck),
        ("fuel_tanker", GameMode::FuelTanker),
        ("vacuum_truck", GameMode::VacuumTruck),
        ("concrete_pump", GameMode::ConcretePump),
        ("pile_driver", GameMode::PileDriver),
        ("trencher", GameMode::Trencher),
        ("scraper", GameMode::Scraper),
        ("telehandler", GameMode::Telehandler),
        ("scissor_lift", GameMode::ScissorLift),
        ("boom_lift", GameMode::BoomLift),
        ("sewer_jetter", GameMode::SewerJetter),
        ("directional_drill", GameMode::DirectionalDrill),
        ("hydro_excavator", GameMode::HydroExcavator),
        ("cold_planer", GameMode::ColdPlaner),
        ("slipform_paver", GameMode::SlipformPaver),
        ("line_striper", GameMode::LineStriper),
        ("guardrail_installer", GameMode::GuardrailInstaller),
        ("pothole_patcher", GameMode::PotholePatcher),
        ("crack_sealer", GameMode::CrackSealer),
        ("turf_war", GameMode::TurfWar),
        ("capture_the_flag", GameMode::CaptureTheFlag),
        ("miner", GameMode::Miner),
        ("quake", GameMode::Quake),
        ("chaos", GameMode::Chaos),
        ("pacman", GameMode::PacMan),
        ("dungeon_crawler", GameMode::DungeonCrawler),
        ("hailstorm", GameMode::Hailstorm),
    ];
    let mut group = c.benchmark_group("game_update/mode");
    for (name, mode) in modes {
        group.bench_function(name, |b| {
            b.iter_batched(
                || {
                    let mut game = make_game(40, 40);
                    game.mode = mode;
                    game.reset();
                    game
                },
                |mut game| game.update(),
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

fn bench_update_with_bots(c: &mut Criterion) {
    let mut group = c.benchmark_group("game_update/bots");
    for bot_count in [1usize, 4, 8, 16] {
        group.bench_with_input(
            format!("bot_vs_bot_{bot_count}_bots"),
            &bot_count,
            |b, &bot_count| {
                b.iter_batched(
                    || {
                        let mut game = make_game(60, 60);
                        game.mode = GameMode::BotVsBot;
                        game.reset();
                        for i in 0..bot_count {
                            let i = u16::try_from(i).unwrap_or(u16::MAX);
                            game.bots.push(Snake::new(snake_game::snake::Point {
                                x: 5 + (i % 10) * 5,
                                y: 5 + (i / 10) * 5,
                            }));
                            game.bots_autopilot_paths.push(Vec::new());
                        }
                        game
                    },
                    |mut game| game.update(),
                    BatchSize::SmallInput,
                );
            },
        );
    }
    group.finish();
}

fn bench_update_tick_streaks(c: &mut Criterion) {
    let mut group = c.benchmark_group("game_update/tick_streak");
    for ticks in [10u32, 50, 200] {
        group.bench_with_input(format!("ticks_{ticks}"), &ticks, |b, &ticks| {
            b.iter_batched(
                || make_game(40, 40),
                |mut game| {
                    for _ in 0..ticks {
                        game.update();
                    }
                },
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_update_board_sizes,
    bench_update_modes,
    bench_update_with_bots,
    bench_update_tick_streaks
);
criterion_main!(benches);
