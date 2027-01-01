use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use snake_game::game::{
    BountyType, Boulder, Comet, DangerBoard, DangerSense, Difficulty, ForageEngine, Game,
    CoilAbility, Coilcraft, DecisionDeck, GameMode, GameState, HudFocus, HudMode, HudPriority,
    HudSegment, Meteor, Momentum,
    ObjectiveCandidate, ObjectiveKind, PendingInterrupt, QuestType, Reflex, TURF_PLAYER,
    Territory, WayBoard,
    HuntEngine, Prey, PreySpecies,
    Front, Season, SeasonEngine,
    BolusKind, DigestionEngine, MomentumTier,
    CalmEngine, CalmMode,
    ChronicleEngine, ChronicleSignals, ScentChannel, ScentEngine, ScentSource,
    Wayfinder, choose_dodge,
    RemnantEngine, Theme,
};
use snake_game::snake::{Direction, Point};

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
    group.bench_function("danger_sense_observe", |b| {
        b.iter_batched(
            || make_game(40, 20),
            |g| {
                let mut danger = DangerSense::default();
                let board = DangerBoard {
                    width: g.width,
                    height: g.height,
                    head: g.snake.head(),
                    direction: g.snake.direction,
                    body: &g.snake.body,
                    blocked: &g.obstacles,
                    wrap: false,
                };
                danger.observe(&board, 1)
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("momentum_sprint_tick", |b| {
        b.iter_batched(
            Momentum::default,
            |mut m| {
                for i in 0..100 {
                    let _ = m.on_sprint_tick(i % 17 == 0);
                    let _ = m.on_food(1);
                }
                m
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("forage_tick", |b| {
        b.iter_batched(
            || {
                let mut engine = ForageEngine::default();
                engine.reset(42);
                engine
            },
            |mut engine| {
                let occupied = std::collections::HashSet::new();
                let head = Point { x: 20, y: 10 };
                for _ in 0..100 {
                    let _ = engine.tick(40, 20, &occupied, head);
                }
                engine
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("remnant_tick", |b| {
        b.iter_batched(
            || {
                let mut engine = RemnantEngine::default();
                let body: Vec<Point> = (0..40)
                    .map(|i| Point {
                        x: 30 - (i % 30),
                        y: 5 + i / 30,
                    })
                    .collect();
                engine.on_death(&body, "You Died!", 9);
                engine
            },
            |mut engine| {
                for _ in 0..100 {
                    let _ = engine.tick();
                }
                engine
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("coilcraft_tick", |b| {
        b.iter_batched(
            || {
                let mut engine = Coilcraft::default();
                let _ = engine.cast(CoilAbility::CoilGuard, 20);
                engine.leave_husk(&[Point { x: 5, y: 5 }, Point { x: 4, y: 5 }]);
                engine
            },
            |mut engine| {
                for _ in 0..100 {
                    let _ = engine.tick();
                    let _ = engine.hud_label(12);
                }
                engine
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("decision_deck_tick", |b| {
        b.iter_batched(
            || {
                let mut deck = DecisionDeck::new();
                for _ in 0..4 {
                    let _ = deck.push(PendingInterrupt::LevelUpChoice);
                }
                deck
            },
            |mut deck| {
                for _ in 0..100 {
                    let _ = deck.tick();
                    let _ = deck.hud_label();
                }
                deck
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("hud_focus_layout", |b| {
        let segments: Vec<HudSegment> = (0..14)
            .map(|i| {
                HudSegment::new(
                    "bench",
                    format!("segment {i} with a realistic label length"),
                    match i % 4 {
                        0 => HudPriority::Urgent,
                        1 => HudPriority::High,
                        2 => HudPriority::Normal,
                        _ => HudPriority::Low,
                    },
                )
            })
            .collect();
        b.iter(|| {
            for tick in 0..100u64 {
                let _ = HudFocus::layout_pure(HudMode::Focus, &segments, 80, tick * 40);
            }
        });
    });
    group.bench_function("wayfinder_update", |b| {
        b.iter_batched(
            || {
                let mut obstacles = std::collections::HashSet::new();
                for i in 0..30u16 {
                    obstacles.insert(Point { x: 5 + i, y: 8 });
                }
                let board = WayBoard {
                    width: 40,
                    height: 20,
                    wrap: false,
                    head: Point { x: 10, y: 10 },
                    blocked: obstacles,
                };
                let candidates = vec![
                    ObjectiveCandidate::new(
                        ObjectiveKind::Food,
                        Point { x: 31, y: 5 },
                        30,
                        None,
                    ),
                    ObjectiveCandidate::new(
                        ObjectiveKind::GoldenForage,
                        Point { x: 34, y: 14 },
                        60,
                        Some(120),
                    ),
                    ObjectiveCandidate::new(
                        ObjectiveKind::RemnantHeart,
                        Point { x: 6, y: 16 },
                        80,
                        Some(300),
                    ),
                    ObjectiveCandidate::new(
                        ObjectiveKind::RipeForage,
                        Point { x: 14, y: 15 },
                        18,
                        None,
                    ),
                ];
                (Wayfinder::default(), board, candidates)
            },
            |(mut wayfinder, board, candidates)| {
                for _ in 0..100 {
                    let _ = wayfinder.update(
                        &board,
                        &candidates,
                        &[Point { x: 30, y: 12 }],
                    );
                }
                wayfinder
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("reflex_choose_dodge", |b| {
        b.iter_batched(
            || {
                let mut lethal = std::collections::HashSet::new();
                for i in 0..30u16 {
                    lethal.insert(Point { x: 5 + i, y: 8 });
                    lethal.insert(Point { x: 5 + i, y: 14 });
                }
                lethal.insert(Point { x: 21, y: 10 });
                let mut reflex = Reflex::default();
                reflex.meter = snake_game::game::REFLEX_MAX;
                (reflex, lethal)
            },
            |(reflex, lethal)| {
                let mut dodges = 0u32;
                for _ in 0..100 {
                    if reflex.ready()
                        && choose_dodge(
                            Point { x: 20, y: 10 },
                            Direction::Right,
                            40,
                            20,
                            false,
                            &lethal,
                        )
                        .is_some()
                    {
                        dodges += 1;
                    }
                }
                dodges
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("territory_paint_and_enclose", |b| {
        b.iter_batched(
            || {
                let mut territory = Territory::default();
                territory.ensure_board(40, 20);
                territory
            },
            |mut territory| {
                let blocked = std::collections::HashSet::new();
                let mut claimed = 0usize;
                for round in 0..20u16 {
                    let y = 2 + (round % 14);
                    for x in 2..38u16 {
                        territory.paint(Point { x, y }, TURF_PLAYER);
                    }
                    territory.decay_tick();
                    claimed += territory.claim_enclosed(&blocked).len();
                }
                claimed + territory.coverage_percent() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("hunt_prey_tick", |b| {
        b.iter_batched(
            || {
                let mut hunt = HuntEngine::default();
                hunt.reset(42);
                hunt.prey = vec![
                    Prey::new(Point { x: 8, y: 8 }, PreySpecies::Mouse),
                    Prey::new(Point { x: 20, y: 10 }, PreySpecies::Hare),
                    Prey::new(Point { x: 32, y: 5 }, PreySpecies::Fawn),
                ];
                hunt.seeded = true;
                hunt
            },
            |mut hunt| {
                let occupied = std::collections::HashSet::new();
                let predators = [Point { x: 18, y: 10 }, Point { x: 30, y: 8 }];
                let mut events = 0usize;
                for _ in 0..60 {
                    events += hunt
                        .tick(40, 20, &occupied, &predators, predators[0])
                        .len();
                }
                events + hunt.prey.len()
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("season_front_tick", |b| {
        b.iter_batched(
            || {
                let mut season = SeasonEngine::default();
                season.reset(42);
                season.season = Season::Winter;
                season.front = Front::Snowfall;
                season.intensity = 3;
                season.front_ticks_left = 300;
                season
            },
            |mut season| {
                let mut events = 0usize;
                let mut precip = 0usize;
                for tick in 0..60 {
                    events += season.tick().len();
                    for y in 1..19 {
                        for x in 1..39 {
                            precip += usize::from(season.precip_at(x, y, tick));
                        }
                    }
                }
                events + precip
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("digestion_gut_tick", |b| {
        b.iter_batched(
            || {
                let mut digestion = DigestionEngine::default();
                for (kind, value) in [
                    (BolusKind::Food, 4),
                    (BolusKind::Bonus, 20),
                    (BolusKind::Forage, 30),
                    (BolusKind::Golden, 60),
                    (BolusKind::Prey, 90),
                    (BolusKind::Food, 4),
                ] {
                    digestion.swallow(kind, value, 24);
                }
                digestion
            },
            |mut digestion| {
                let mut events = 0usize;
                for tick in 0..60 {
                    if tick % 12 == 0 {
                        digestion.swallow(BolusKind::Food, 4, 24);
                    }
                    events += digestion
                        .tick(24, tick % 3 == 0, MomentumTier::Surge)
                        .len();
                    events += digestion.hud_label().len();
                }
                events + digestion.boluses.len()
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("calm_arbitration", |b| {
        b.iter_batched(
            || CalmEngine::default(),
            |mut calm| {
                let mut admitted = 0usize;
                for tick in 0..600u64 {
                    calm.tick();
                    for event in [
                        snake_game::audio::AudioEvent::Eat { combo: 3 },
                        snake_game::audio::AudioEvent::GhostSplit { delta_ticks: 4 },
                        snake_game::audio::AudioEvent::Digestion { moment: 0, detail: 1 },
                        snake_game::audio::AudioEvent::NearMiss { streak: 2 },
                        snake_game::audio::AudioEvent::DangerWarning { severity: 2 },
                    ] {
                        admitted += usize::from(
                            calm.admit_audio(event, tick, CalmMode::Balanced),
                        );
                    }
                    admitted += usize::from(calm.admit_narration(
                        snake_game::accessibility::AnnouncementKind::Ghost,
                        "Ghost split: 4 ticks ahead of your best",
                        tick,
                        CalmMode::Balanced,
                    ));
                    admitted += calm.hud_label().len();
                }
                admitted + calm.hushed_total() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("chronicle_observe", |b| {
        b.iter_batched(
            ChronicleEngine::default,
            |mut chronicle| {
                let mut events = 0usize;
                for tick in 0..600u64 {
                    let signals = ChronicleSignals {
                        tick,
                        score: u32::try_from(tick * 3).unwrap_or(u32::MAX),
                        food: u32::try_from(tick / 40).unwrap_or(u32::MAX),
                        length: 12,
                        lives: 3,
                        best_chain: u32::try_from(tick / 50).unwrap_or(u32::MAX),
                        danger_severity: if tick % 180 < 20 { 3 } else { 1 },
                        golden: u32::try_from(tick / 150).unwrap_or(u32::MAX),
                        enclosures: u32::try_from(tick / 90).unwrap_or(u32::MAX),
                        ..ChronicleSignals::default()
                    };
                    events += chronicle.observe(&signals).len();
                }
                events + chronicle.beats.len() + chronicle.samples.len()
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("scent_field_tick", |b| {
        b.iter_batched(
            || {
                let mut engine = ScentEngine::default();
                let blocked = std::collections::HashSet::new();
                let sources: Vec<ScentSource> = (0..24u16)
                    .map(|i| ScentSource {
                        point: Point {
                            x: 2 + (i * 7) % 36,
                            y: 2 + (i * 5) % 16,
                        },
                        channel: ScentChannel::ALL[usize::from(i % 5)],
                        amount: 160,
                    })
                    .collect();
                for _ in 0..30 {
                    engine.tick(
                        40,
                        20,
                        &blocked,
                        &sources,
                        Point { x: 20, y: 10 },
                        Some((Direction::Right, 2)),
                        978,
                        false,
                    );
                }
                (engine, blocked, sources)
            },
            |(mut engine, blocked, sources)| {
                let mut events = 0usize;
                for tick in 0..60u16 {
                    events += engine
                        .tick(
                            40,
                            20,
                            &blocked,
                            &sources,
                            Point {
                                x: 10 + tick % 20,
                                y: 10,
                            },
                            Some((Direction::Right, 2)),
                            978,
                            tick % 12 == 0,
                        )
                        .len();
                }
                events + engine.scented_cells as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("terrain_generate_and_grade", |b| {
        b.iter_batched(
            || {
                let mut engine =
                    snake_game::game::TerrainEngine::default();
                engine.reset(42, 40, 20);
                engine
            },
            |mut engine| {
                // Regenerate from a fresh seed, then grade a
                // 60-step walk across the landscape.
                engine.reset(43, 40, 20);
                let mut events = 0usize;
                for tick in 0..60u16 {
                    events += engine
                        .on_head(
                            Point {
                                x: 5 + tick % 30,
                                y: 5 + (tick / 30) * 5,
                            },
                            tick % 17 == 0,
                        )
                        .len();
                }
                events + engine.climbed as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("water_route_and_ride", |b| {
        b.iter_batched(
            || {
                let mut terrain =
                    snake_game::game::TerrainEngine::default();
                terrain.reset(42, 40, 20);
                terrain
            },
            |terrain| {
                // Route the drainage, then grade a 60-step ride.
                let mut engine =
                    snake_game::game::WaterEngine::default();
                engine.reset(42, 40, 20, &terrain.levels);
                let mut events = 0usize;
                for tick in 0..60u16 {
                    events += engine
                        .on_head(
                            Point {
                                x: 5 + tick % 30,
                                y: 5 + (tick / 30) * 5,
                            },
                            tick % 17 == 0,
                            snake_game::game::Weather::Clear,
                        )
                        .len();
                }
                events + engine.wet_cells() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("flora_grow_and_hide", |b| {
        b.iter_batched(
            || {
                let mut terrain =
                    snake_game::game::TerrainEngine::default();
                terrain.reset(42, 40, 20);
                let mut water =
                    snake_game::game::WaterEngine::default();
                water.reset(42, 40, 20, &terrain.levels);
                (terrain, water)
            },
            |(terrain, water)| {
                // Grow the meadow, then grade a 60-step walk
                // through it (growth slice included).
                let mut engine =
                    snake_game::game::FloraEngine::default();
                engine.reset(
                    42,
                    40,
                    20,
                    &terrain.levels,
                    &water.depth,
                );
                let mut events = 0usize;
                for tick in 0..60u16 {
                    events += engine
                        .on_head(
                            Point {
                                x: 5 + tick % 30,
                                y: 5 + (tick / 30) * 5,
                            },
                            tick % 17 == 0,
                            tick % 23 == 0,
                            snake_game::game::Weather::Rain,
                        )
                        .len();
                }
                events + engine.cover_cells() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("wind_shape_and_grade", |b| {
        b.iter_batched(
            || {
                let mut terrain =
                    snake_game::game::TerrainEngine::default();
                terrain.reset(42, 40, 20);
                let mut water =
                    snake_game::game::WaterEngine::default();
                water.reset(42, 40, 20, &terrain.levels);
                let mut flora =
                    snake_game::game::FloraEngine::default();
                flora.reset(
                    42,
                    40,
                    20,
                    &terrain.levels,
                    &water.depth,
                );
                (terrain, flora)
            },
            |(terrain, flora)| {
                // Shape the air under a Gale, then grade a
                // 60-step walk against it (gust bands move,
                // so the field re-shapes every tick).
                let mut engine =
                    snake_game::game::WindEngine::default();
                engine.reset(
                    42,
                    40,
                    20,
                    &terrain.levels,
                    &flora.density,
                );
                let mut events = 0usize;
                for tick in 0..60u16 {
                    engine.shape(
                        snake_game::game::Front::Gale,
                        2,
                        snake_game::snake::Direction::Right,
                        &terrain.levels,
                        &flora.density,
                    );
                    events += engine
                        .on_head(
                            Point {
                                x: 5 + tick % 30,
                                y: 5 + (tick / 30) * 5,
                            },
                            snake_game::snake::Direction::Right,
                            tick % 17 == 0,
                        )
                        .len();
                }
                events + engine.exposed_cells() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("thermal_shape_and_body", |b| {
        b.iter_batched(
            || {
                let mut terrain =
                    snake_game::game::TerrainEngine::default();
                terrain.reset(42, 40, 20);
                let mut water =
                    snake_game::game::WaterEngine::default();
                water.reset(42, 40, 20, &terrain.levels);
                let mut flora =
                    snake_game::game::FloraEngine::default();
                flora.reset(
                    42,
                    40,
                    20,
                    &terrain.levels,
                    &water.depth,
                );
                (terrain, water, flora)
            },
            |(terrain, water, flora)| {
                // Shape the ambient field under a Heatwave,
                // then run 60 body ticks against it (sun and
                // wind move, so the field re-shapes each tick).
                let mut engine =
                    snake_game::game::ThermalEngine::default();
                engine.reset(
                    42,
                    40,
                    20,
                    &terrain.levels,
                    &flora.density,
                    &water.depth,
                );
                let mut events = 0usize;
                for tick in 0..60u16 {
                    engine.shape(
                        snake_game::game::Season::Summer,
                        snake_game::game::Front::Heatwave,
                        2,
                        &terrain.levels,
                        &flora.density,
                        &water.depth,
                        false,
                        &[],
                        &[],
                    );
                    let head = Point {
                        x: 5 + tick % 30,
                        y: 5 + (tick / 30) * 5,
                    };
                    let ambient = engine.ambient_at(head);
                    events += engine
                        .on_body(
                            ambient,
                            ambient,
                            220,
                            water.depth_at(head),
                            tick % 3 == 0,
                            12,
                            tick % 17 == 0,
                        )
                        .len();
                }
                events + engine.warm_cells() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("echo_shape_and_heard", |b| {
        b.iter_batched(
            || {
                let mut terrain =
                    snake_game::game::TerrainEngine::default();
                terrain.reset(42, 40, 20);
                let mut water =
                    snake_game::game::WaterEngine::default();
                water.reset(42, 40, 20, &terrain.levels);
                let mut flora =
                    snake_game::game::FloraEngine::default();
                flora.reset(
                    42,
                    40,
                    20,
                    &terrain.levels,
                    &water.depth,
                );
                (flora, water)
            },
            |(flora, water)| {
                // Shape the acoustic snapshots, then run 60
                // noise ticks, each read by five listeners
                // (the prey ears) across the board.
                let mut engine =
                    snake_game::game::EchoEngine::default();
                engine.reset(42, 40, 20);
                let calm = vec![0i8; 40 * 20];
                let mut events = 0usize;
                let mut heard = 0i32;
                for tick in 0..60u16 {
                    engine.shape(
                        snake_game::game::Front::Rain,
                        2,
                        &flora.density,
                        &water.depth,
                        &calm,
                        &calm,
                    );
                    let head = Point {
                        x: 5 + tick % 30,
                        y: 5 + (tick / 30) * 5,
                    };
                    events += engine
                        .on_tick(
                            head,
                            tick % 3 == 0,
                            true,
                            flora.density_at(head),
                            water.depth_at(head),
                            false,
                            0,
                            12,
                            tick % 17 == 0,
                            3,
                        )
                        .len();
                    for slot in 0..5u16 {
                        heard += engine.heard_at(Point {
                            x: (slot * 7 + tick) % 40,
                            y: (slot * 3 + tick) % 20,
                        });
                    }
                }
                events + heard.unsigned_abs() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("decay_decompose", |b| {
        b.iter_batched(
            || {
                let density = vec![8u8; 40 * 20];
                let depth = vec![0u8; 40 * 20];
                let moisture = vec![6u8; 40 * 20];
                let mut engine =
                    snake_game::game::DecayEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(
                    42, 40, 20, &density, &depth, &moisture,
                );
                for slot in 0..24u16 {
                    engine.deposit(
                        Point {
                            x: 3 + slot % 34,
                            y: 3 + slot / 34 * 5,
                        },
                        44,
                    );
                }
                (engine, density, depth)
            },
            |(mut engine, density, depth)| {
                // 480 warm-rain ticks: decomposition steps,
                // fertility spill, rich-cell accounting.
                let ambient = vec![26_000i32; 40 * 20];
                let mut events = 0usize;
                for _ in 0..480 {
                    events += engine
                        .on_tick(
                            Point { x: 20, y: 10 },
                            snake_game::game::Front::Rain,
                            2,
                            &ambient,
                            &density,
                            &depth,
                            false,
                        )
                        .len();
                }
                events
                    + engine.rich_cells() as usize
                    + engine.total_remains() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("fire_spread", |b| {
        b.iter_batched(
            || {
                let density = vec![9u8; 40 * 20];
                let moisture = vec![0u8; 40 * 20];
                let depth = vec![0u8; 40 * 20];
                let vx = vec![6i8; 40 * 20];
                let vy = vec![0i8; 40 * 20];
                let mut engine =
                    snake_game::game::FireEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                engine.ignite(Point { x: 8, y: 10 }, 7);
                (engine, density, moisture, depth, vx, vy)
            },
            |(mut engine, density, moisture, depth, vx, vy)| {
                // 480 heatwave ticks: spread, smoke drift,
                // scar aging over a dry board.
                let ambient = vec![36_000i32; 40 * 20];
                let mut events = 0usize;
                for _ in 0..480 {
                    events += engine
                        .on_tick(
                            Point { x: 2, y: 2 },
                            snake_game::game::Front::Heatwave,
                            1,
                            &ambient,
                            &density,
                            &moisture,
                            &depth,
                            &vx,
                            &vy,
                            false,
                            false,
                        )
                        .len();
                }
                events
                    + engine.burning_cells() as usize
                    + engine.scar_cells() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("mycelium_web", |b| {
        b.iter_batched(
            || {
                let density = vec![8u8; 40 * 20];
                let moisture = vec![8u8; 40 * 20];
                let fertility = vec![6u8; 40 * 20];
                let depth = vec![0u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let scar = vec![0u16; 40 * 20];
                let mut engine =
                    snake_game::game::MyceliumEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, density, moisture, fertility, depth, flame, scar)
            },
            |(mut engine, density, moisture, fertility, depth, flame, scar)| {
                // 960 rain ticks: seeding, growth, spread,
                // fruiting, feeding over a damp board.
                let mut events = 0usize;
                for _ in 0..960 {
                    events += engine
                        .on_tick(
                            Point { x: 2, y: 2 },
                            snake_game::game::Front::Rain,
                            1,
                            &density,
                            &moisture,
                            &fertility,
                            &depth,
                            &flame,
                            &scar,
                        )
                        .len();
                }
                events
                    + engine.web_cells() as usize
                    + engine.fruiting_cells() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("pollinator_colony", |b| {
        b.iter_batched(
            || {
                let density = vec![8u8; 40 * 20];
                let kind = vec![3u8; 40 * 20];
                let moisture = vec![5u8; 40 * 20];
                let depth = vec![0u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let smoke = vec![0u8; 40 * 20];
                let wind_vx = vec![0i8; 40 * 20];
                let wind_vy = vec![0i8; 40 * 20];
                let mut engine =
                    snake_game::game::PollinatorEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (
                    engine, density, kind, moisture, depth, flame,
                    smoke, wind_vx, wind_vy,
                )
            },
            |(
                mut engine,
                density,
                kind,
                moisture,
                depth,
                flame,
                smoke,
                wind_vx,
                wind_vy,
            )| {
                // 960 bloom ticks: seeding, bloom steps,
                // bee routing, pollination, honey banking
                // over a brush meadow.
                let fields = snake_game::game::PollenFields {
                    density: &density,
                    kind: &kind,
                    moisture: &moisture,
                    depth: &depth,
                    flame: &flame,
                    smoke: &smoke,
                    wind_vx: &wind_vx,
                    wind_vy: &wind_vy,
                };
                let mut events = 0usize;
                for _ in 0..960 {
                    events += engine
                        .on_tick(
                            Point { x: 2, y: 2 },
                            snake_game::game::Front::Bloom,
                            1,
                            &fields,
                        )
                        .len();
                }
                events
                    + engine.bloom_cells() as usize
                    + engine.pollinated as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("aviary_flock", |b| {
        b.iter_batched(
            || {
                let density = vec![8u8; 40 * 20];
                let kind = vec![4u8; 40 * 20];
                let moisture = vec![5u8; 40 * 20];
                let depth = vec![0u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let smoke = vec![0u8; 40 * 20];
                let wind_vx = vec![0i8; 40 * 20];
                let wind_vy = vec![0i8; 40 * 20];
                let fruit = vec![8u8; 40 * 20];
                let mut engine =
                    snake_game::game::AviaryEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (
                    engine, density, kind, moisture, depth,
                    flame, smoke, wind_vx, wind_vy, fruit,
                )
            },
            |(
                mut engine,
                density,
                kind,
                moisture,
                depth,
                flame,
                smoke,
                wind_vx,
                wind_vy,
                fruit,
            )| {
                // 960 flock ticks: roost seeding,
                // foraging routes, digestion, alarm
                // checks over a canopy meadow.
                let fields = snake_game::game::AviaryFields {
                    density: &density,
                    kind: &kind,
                    moisture: &moisture,
                    depth: &depth,
                    flame: &flame,
                    smoke: &smoke,
                    wind_vx: &wind_vx,
                    wind_vy: &wind_vy,
                    fruit: &fruit,
                };
                let mut events = 0usize;
                for _ in 0..960 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Day,
                            snake_game::game::Front::Clear,
                            None,
                            &fields,
                        )
                        .len();
                }
                events
                    + engine.meals as usize
                    + engine.seeds_dropped as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("burrow_tenants", |b| {
        b.iter_batched(
            || {
                let density = vec![4u8; 40 * 20];
                let kind = vec![1u8; 40 * 20];
                let moisture = vec![5u8; 40 * 20];
                let depth = vec![0u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let fertility = vec![5u8; 40 * 20];
                let hyphae = vec![4u8; 40 * 20];
                let level = vec![4u8; 40 * 20];
                let mut engine =
                    snake_game::game::BurrowEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (
                    engine, density, kind, moisture, depth,
                    flame, fertility, hyphae, level,
                )
            },
            |(
                mut engine,
                density,
                kind,
                moisture,
                depth,
                flame,
                fertility,
                hyphae,
                level,
            )| {
                // 960 tenant ticks: founder seeding,
                // worm field, digging routes, mound
                // raising over a damp meadow.
                let fields = snake_game::game::BurrowFields {
                    density: &density,
                    kind: &kind,
                    moisture: &moisture,
                    depth: &depth,
                    flame: &flame,
                    fertility: &fertility,
                    hyphae: &hyphae,
                    level: &level,
                };
                let mut events = 0usize;
                for _ in 0..960 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            false,
                            snake_game::game::SunPhase::Dusk,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events
                    + engine.tunnels_dug as usize
                    + engine.mounds_raised as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("dew_morning", |b| {
        b.iter_batched(
            || {
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let depth = vec![0u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let shelter = vec![7u8; 40 * 20];
                let level = vec![3u8; 40 * 20];
                let ambient = vec![9_000i32; 40 * 20];
                let mut engine =
                    snake_game::game::DewEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (
                    engine, density, moisture, depth, flame,
                    shelter, level, ambient,
                )
            },
            |(
                mut engine,
                density,
                moisture,
                depth,
                flame,
                shelter,
                level,
                ambient,
            )| {
                // 960 morning ticks: condensation,
                // fog pooling, gossamer beading over a
                // damp meadow.
                let fields = snake_game::game::DewFields {
                    density: &density,
                    moisture: &moisture,
                    depth: &depth,
                    flame: &flame,
                    shelter: &shelter,
                    level: &level,
                    ambient_milli: &ambient,
                };
                let mut events = 0usize;
                for _ in 0..960 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.heavy_cells as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("firefly_display", |b| {
        b.iter_batched(
            || {
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let depth = vec![0u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let shelter = vec![7u8; 40 * 20];
                let dew = vec![6u8; 40 * 20];
                let fog = vec![0u8; 40 * 20];
                let ambient = vec![16_000i32; 40 * 20];
                let mut engine =
                    snake_game::game::FireflyEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (
                    engine, density, moisture, depth, flame,
                    shelter, dew, fog, ambient,
                )
            },
            |(
                mut engine,
                density,
                moisture,
                depth,
                flame,
                shelter,
                dew,
                fog,
                ambient,
            )| {
                // 960 dusk ticks: emergence, drift,
                // flash synchrony, glow spill over a
                // damp meadow.
                let fields = snake_game::game::FireflyFields {
                    density: &density,
                    moisture: &moisture,
                    depth: &depth,
                    flame: &flame,
                    shelter: &shelter,
                    dew: &dew,
                    fog: &fog,
                    ambient_milli: &ambient,
                };
                let mut events = 0usize;
                for _ in 0..960 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            None,
                            &fields,
                        )
                        .len();
                }
                events + engine.flying as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("tide_cycle", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                let mut ground = vec![0u8; 40 * 20];
                let mut moisture = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        let idx = y * 40 + x;
                        let dist = x.abs_diff(5);
                        depth[idx] = match x {
                            5 => 3,
                            6 | 7 => 1,
                            _ => 0,
                        };
                        ground[idx] =
                            u8::try_from(dist.min(9)).unwrap_or(9);
                        moisture[idx] = if dist <= 3 { 8 } else { 2 };
                    }
                }
                let density = vec![3u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::TideEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, ground, moisture, density, flame)
            },
            |(mut engine, depth, ground, moisture, density, flame)| {
                // 1,200 ticks: two full tide cycles of
                // flooding, ebb, mudflat, and gifts over
                // a staged shore.
                let fields = snake_game::game::TideFields {
                    depth: &depth,
                    ground: &ground,
                    moisture: &moisture,
                    density: &density,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.flooded_cells as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("butterfly_lifecycle", |b| {
        b.iter_batched(
            || {
                let mut bloom = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        bloom[y * 40 + x] =
                            if x < 20 { 8 } else { 2 };
                    }
                }
                let density = vec![7u8; 40 * 20];
                let moisture = vec![6u8; 40 * 20];
                let depth = vec![0u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let shelter = vec![6u8; 40 * 20];
                let vx = vec![0i8; 40 * 20];
                let vy = vec![0i8; 40 * 20];
                let mut engine =
                    snake_game::game::ButterflyEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (
                    engine, density, moisture, bloom, depth,
                    flame, shelter, vx, vy,
                )
            },
            |(
                mut engine,
                density,
                moisture,
                bloom,
                depth,
                flame,
                shelter,
                vx,
                vy,
            )| {
                // 1,200 ticks: founders fly and nectar,
                // eggs hatch, caterpillars graze and
                // pupate, chrysalises emerge.
                let fields =
                    snake_game::game::ButterflyFields {
                        density: &density,
                        moisture: &moisture,
                        bloom: &bloom,
                        depth: &depth,
                        flame: &flame,
                        shelter: &shelter,
                        vx: &vx,
                        vy: &vy,
                    };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Day,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("frog_chorus", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] = if x < 14 {
                            2
                        } else if x < 17 {
                            1
                        } else {
                            0
                        };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let bloom = vec![6u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::FrogEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, bloom, flame)
            },
            |(mut engine, depth, density, moisture, bloom, flame)| {
                // 1,200 ticks: founders chorus and
                // answer, spawn hatches, tadpoles swim,
                // froglets mature, ripples spread.
                let fields = snake_game::game::FrogFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    bloom: &bloom,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Rain,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("dragonfly_patrol", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] = if x < 14 {
                            2
                        } else if x < 17 {
                            1
                        } else {
                            0
                        };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let bloom = vec![6u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::DragonflyEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, bloom, flame)
            },
            |(mut engine, depth, density, moisture, bloom, flame)| {
                // 1,200 ticks: founders chorus and
                // answer, eggs hatches, nymphs swim,
                // emergents mature, ripples spread.
                let fields = snake_game::game::DragonflyFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    bloom: &bloom,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Day,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("snail_parade", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] =
                            if x < 8 { 3 } else { 0 };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::SnailEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 rainy-night ticks: founders
                // graze, eggs hatch, juveniles mature,
                // silver trails fade.
                let fields = snake_game::game::SnailFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Rain,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("hedgehog_ramble", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] =
                            if x < 8 { 3 } else { 0 };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let worm = vec![6u8; 40 * 20];
                let mut engine =
                    snake_game::game::HedgehogEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame, worm)
            },
            |(mut engine, depth, density, moisture, flame, worm)| {
                // 1,200 rainy-night ticks: founders
                // forage, nests hatch, juveniles mature,
                // leaf-litter rustles fade.
                let fields = snake_game::game::HedgehogFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                    worm: &worm,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Season::Autumn,
                            snake_game::game::Front::LeafFall,
                            &[],
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
group.bench_function("raccoon_prowl", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] = match x {
                            0..=6 => 3,
                            7 => 1,
                            _ => 0,
                        };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::RaccoonEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 leaf-fall night ticks: founders
                // prowl, dens bear kits, juveniles
                // mature, adults wash at the shore and
                // paw prints fade.
                let fields = snake_game::game::RaccoonFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::LeafFall,
                            &fields,
                            Some(Point { x: 12, y: 10 }),
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
group.bench_function("skunk_surfeit", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] = match x {
                            0..=6 => 3,
                            7 => 1,
                            _ => 0,
                        };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::SkunkEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 leaf-fall dusk ticks: founders
                // amble, dens bear kits who trail the
                // adults, juveniles mature, adults dig
                // grubs and tracks fade.
                let fields = snake_game::game::SkunkFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Dusk,
                            snake_game::game::Front::LeafFall,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("opossum_passel", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] = match x {
                            0..=6 => 3,
                            7 => 1,
                            _ => 0,
                        };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::OpossumEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 leaf-fall night ticks: founders
                // amble, dens bear joeys who ride in
                // the pouch, juveniles mature, adults
                // snuffle fallen fruit and tracks fade.
                let fields = snake_game::game::OpossumFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::LeafFall,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("porcupine_prickle", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] = match x {
                            0..=6 => 3,
                            7 => 1,
                            _ => 0,
                        };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::PorcupineEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 leaf-fall night ticks: founders
                // lumber, dens bear porcupettes who
                // stay by the log, juveniles mature,
                // adults gnaw bark and tracks fade.
                let fields = snake_game::game::PorcupineFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::LeafFall,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("armadillo_roll", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] = match x {
                            0..=6 => 3,
                            7 => 1,
                            _ => 0,
                        };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::ArmadilloEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 leaf-fall night ticks: founders
                // shuffle, dens bear quadruplet pups
                // who stay by the burrow, juveniles
                // mature, adults dig and tracks fade.
                let fields = snake_game::game::ArmadilloFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::LeafFall,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("platypus_creek", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] = match x {
                            0..=6 => 3,
                            7 => 1,
                            _ => 0,
                        };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::PlatypusEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 leaf-fall dusk ticks: founders
                // paddle the creek, eggs hatch
                // puggles by the burrow, juveniles
                // mature, adults dive and chew.
                let fields = snake_game::game::PlatypusFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Dusk,
                            snake_game::game::Front::LeafFall,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("pangolin_night", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] = match x {
                            0..=6 => 3,
                            7 => 1,
                            _ => 0,
                        };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![7u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::PangolinEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 leaf-fall night ticks: founders
                // forage by smell, pups ride the tail
                // base, juveniles mature, adults feed
                // at mounds and deplete them.
                let fields = snake_game::game::PangolinFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::LeafFall,
                            (0, 0),
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("chameleon_canopy", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![7u8; 40 * 20];
                let moisture = vec![6u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::ChameleonEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 bloom day ticks: founders
                // perch and match the leaves, eggs
                // incubate, tongues strike swarms.
                let fields = snake_game::game::ChameleonFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Day,
                            snake_game::game::Front::Bloom,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("axolotl_pond", |b| {
        b.iter_batched(
            || {
                let depth = vec![2u8; 40 * 20];
                let density = vec![7u8; 40 * 20];
                let moisture = vec![6u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::AxolotlEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 bloom dusk ticks: founders
                // come out and regrow, jelly eggs
                // incubate, gulps thin beds.
                let fields = snake_game::game::AxolotlFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Dusk,
                            snake_game::game::Front::Bloom,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("capybara_herd", |b| {
        b.iter_batched(
            || {
                let depth = vec![1u8; 40 * 20];
                let density = vec![7u8; 40 * 20];
                let moisture = vec![6u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::CapybaraEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 bloom dusk ticks: the herd
                // grazes, soaks, holds cohesion,
                // pups trail, birds clean.
                let fields = snake_game::game::CapybaraFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Dusk,
                            snake_game::game::Front::Bloom,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("meerkat_mob", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![3u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::MeerkatEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear day ticks: the mob
                // digs under a rotating sentinel
                // watch, babysitter at the burrow.
                let fields = snake_game::game::MeerkatFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Day,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("kangaroo_mob", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![4u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::KangarooEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear dusk ticks: the mob
                // grazes, crawls, hops, and boxes
                // on the open ground.
                let fields = snake_game::game::KangarooFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Dusk,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("wombat_warren", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![4u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::WombatEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear dusk ticks: the
                // warren grazes, digs roots, and
                // stacks cube scat on its posts.
                let fields = snake_game::game::WombatFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Dusk,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("echidna_shuffle", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![4u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::EchidnaEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear night ticks: the
                // shuffle tastes its mounds,
                // tears them open, and tongue-
                // flicks them down.
                let fields = snake_game::game::EchidnaFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("koala_canopy", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![4u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::KoalaEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear dusk ticks: the
                // canopy homes to its favourite
                // gum trees, feeds, marks,
                // bellows, and sleeps the toxin
                // off.
                let fields = snake_game::game::KoalaFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Dusk,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("bilby_warren", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![4u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::BilbyEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear dusk ticks: the
                // warren homes to its home_patch
                // dune patches, digs, burrow digs,
                // grunts, and underground_rests the heat
                // off.
                let fields = snake_game::game::BilbyFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("quokka_thicket", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![4u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::QuokkaEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear dusk ticks: the
                // thicket homes to its home_shrub
                // island shrubs, browses, cover browses,
                // grins, and cover_rests the heat
                // off.
                let fields = snake_game::game::QuokkaFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("sugar_glider_canopy", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![4u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::SugarGliderEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear night ticks: the
                // colony homes to its sap trees,
                // climbs, glides, licks, and
                // torpors the heat off.
                let fields =
                    snake_game::game::SugarGliderFields {
                        depth: &depth,
                        density: &density,
                        moisture: &moisture,
                        flame: &flame,
                    };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("devil_mob", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![4u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::DevilEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear night ticks: the mob
                // scent-tracks its carcasses,
                // crunches, circles, and screeches.
                let fields = snake_game::game::DevilFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("numbat_drove", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![4u8; 40 * 20];
                let moisture = vec![1u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::NumbatEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear day ticks: the drove
                // tracks its termite mounds, digs
                // breaches, licks, and waits.
                let fields = snake_game::game::NumbatFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Day,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("quoll_hunt", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![5u8; 40 * 20];
                let moisture = vec![3u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::QuollEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear night ticks: the
                // hunters stalk prey, feed at
                // carrion, mark latrines, and
                // den-hop.
                let fields = snake_game::game::QuollFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("bandicoot_pitfield", |b| {
        b.iter_batched(
            || {
                let depth = vec![0u8; 40 * 20];
                let density = vec![5u8; 40 * 20];
                let moisture = vec![3u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::BandicootEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear night ticks: the
                // diggers stalk grubs, feed at
                // fungi, mark pits, and
                // nest-hop.
                let fields = snake_game::game::BandicootFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("hedgehog_year", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let mut depth = vec![0u8; cells];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] =
                            if x < 8 { 3 } else { 0 };
                    }
                }
                let density = vec![6u8; cells];
                let moisture = vec![7u8; cells];
                let flame = vec![0u8; cells];
                let worm = vec![6u8; cells];
                let mut engine =
                    snake_game::game::HedgehogEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame, worm)
            },
            |(mut engine, depth, density, moisture, flame, worm)| {
                // A hedgerow year in 4,800 ticks: spring
                // courtship, summer hoglet train, autumn
                // fattening, winter hibernation.
                let fields = snake_game::game::HedgehogFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                    worm: &worm,
                };
                let seasons = [
                    snake_game::game::Season::Spring,
                    snake_game::game::Season::Summer,
                    snake_game::game::Season::Autumn,
                    snake_game::game::Season::Winter,
                ];
                let mut events = 0usize;
                for (i, season) in seasons.iter().enumerate() {
                    for _ in 0..1_200 {
                        events += engine
                            .on_tick(
                                Point { x: 39, y: 19 },
                                false,
                                snake_game::game::SunPhase::Night,
                                *season,
                                if i == 3 {
                                    snake_game::game::Front::Snowfall
                                } else {
                                    snake_game::game::Front::Rain
                                },
                                &[],
                                &fields,
                            )
                            .len();
                    }
                }
                events + engine.fat as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("cricket_chorus", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] =
                            if x < 8 { 3 } else { 0 };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![4u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::CricketEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 heatwave-night ticks: founders
                // sing, eggs hatch, juveniles mature,
                // song trails fade.
                let fields = snake_game::game::CricketFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Heatwave,
                            26_000,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("owl_parliament", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] =
                            if x < 8 { 3 } else { 0 };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![4u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::OwlEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear-night ticks: founders
                // hunt, eggs hatch, fledglings mature,
                // shadow trails fade.
                let fields = snake_game::game::OwlFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            5,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("deer_herd", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] =
                            if x < 8 { 3 } else { 0 };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![4u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::DeerEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear-dawn ticks: founders
                // graze, fawns rise, yearlings join,
                // game trails fade.
                let fields = snake_game::game::DeerFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Dawn,
                            snake_game::game::Front::Clear,
                            2,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("fox_skulk", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] =
                            if x < 8 { 3 } else { 0 };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![4u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::FoxEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear-night ticks: founders
                // hunt, cubs emerge, youngsters join,
                // caches fade.
                let fields = snake_game::game::FoxFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Front::Clear,
                            4,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("rabbit_colony", |b| {
        b.iter_batched(
            || {
                let mut depth = vec![0u8; 40 * 20];
                for y in 0..20usize {
                    for x in 0..40usize {
                        depth[y * 40 + x] =
                            if x < 8 { 3 } else { 0 };
                    }
                }
                let density = vec![6u8; 40 * 20];
                let moisture = vec![4u8; 40 * 20];
                let flame = vec![0u8; 40 * 20];
                let mut engine =
                    snake_game::game::RabbitEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, density, moisture, flame)
            },
            |(mut engine, depth, density, moisture, flame)| {
                // 1,200 clear-dawn ticks: founders
                // graze, kits emerge, youngsters join,
                // lawns fade.
                let fields = snake_game::game::RabbitFields {
                    depth: &depth,
                    density: &density,
                    moisture: &moisture,
                    flame: &flame,
                };
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            snake_game::game::SunPhase::Dawn,
                            snake_game::game::Front::Clear,
                            3,
                            &fields,
                        )
                        .len();
                }
                events + engine.adults as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("trophic_census", |b| {
        b.iter_batched(
            || {
                let mut census =
                    snake_game::game::TrophicCensus::default();
                for (i, group) in
                    snake_game::game::TrophicGroup::ALL
                        .into_iter()
                        .enumerate()
                {
                    census.abundance[group.index()] =
                        4 + i as u32;
                    census.activity[group.index()] =
                        i as u32 % 5;
                }
                census.abundance[0] = 80;
                let sightings: Vec<_> =
                    snake_game::game::TrophicLevel::ALL
                        .into_iter()
                        .flat_map(|level| {
                            (0..20u16).map(move |i| {
                                snake_game::game::TrophicSighting {
                                    pos: Point {
                                        x: 2 + i,
                                        y: 2 + i % 16,
                                    },
                                    level,
                                }
                            })
                        })
                        .collect();
                let mut engine =
                    snake_game::game::TrophicEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, census, sightings)
            },
            |(mut engine, census, sightings)| {
                // 1,200 census ticks: balance,
                // keystone search over sixteen
                // groups, hotspot splat.
                let mut events = 0usize;
                for _ in 0..1_200 {
                    events += engine
                        .on_tick(
                            Point { x: 39, y: 19 },
                            false,
                            census,
                            &sightings,
                        )
                        .len();
                }
                events + engine.balance as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("frost_pond", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let depth: Vec<u8> = (0..cells)
                    .map(|i| if i % 7 == 0 { 2 } else { 0 })
                    .collect();
                let sun = vec![90u8; cells];
                let dew_frost = vec![3u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![5u8; cells];
                let mut engine =
                    snake_game::game::FrostEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, sun, dew_frost, flame, level)
            },
            |(mut engine, depth, sun, dew_frost, flame, level)| {
                // 1,200 pond ticks: skin physics,
                // rime, census, glide arcs.
                let fields = snake_game::game::FrostFields {
                    depth: &depth,
                    sun: &sun,
                    dew_frost: &dew_frost,
                    flame: &flame,
                    level: &level,
                };
                let mut events = 0usize;
                for tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point {
                                x: 2 + tick % 36,
                                y: 10,
                            },
                            snake_game::snake::Direction::Right,
                            false,
                            12,
                            snake_game::game::Season::Winter,
                            snake_game::game::Front::Frost,
                            2,
                            fields,
                        )
                        .len();
                }
                events + engine.ice_cells as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("beaver_colony", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let mut depth = vec![0u8; cells];
                for y in 6..14 {
                    for x in 8..32 {
                        depth[y * 40 + x] = 2;
                    }
                }
                let flora = vec![6u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![5u8; cells];
                let mut engine =
                    snake_game::game::BeaverEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, flora, flame, level)
            },
            |(mut engine, depth, flora, flame, level)| {
                // 1,200 colony ticks: founding,
                // gnaw/build, pond and wetland arcs.
                let fields = snake_game::game::BeaverFields {
                    depth: &depth,
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                };
                let mut events = 0usize;
                for tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point {
                                x: 2 + tick % 36,
                                y: 2,
                            },
                            false,
                            snake_game::game::Front::Clear,
                            1,
                            0,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.wetland_cells as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("aurora_curtain", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let sun = vec![40u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![5u8; cells];
                let mut depth = vec![0u8; cells];
                for y in 14..18 {
                    for x in 8..32 {
                        depth[y * 40 + x] = 2;
                    }
                }
                let mut engine =
                    snake_game::game::AuroraEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, sun, flame, level, depth)
            },
            |(mut engine, sun, flame, level, depth)| {
                // 1,200 night ticks: Kp forecast,
                // curtain painting, charge arcs.
                let fields = snake_game::game::AuroraFields {
                    sun: &sun,
                    flame: &flame,
                    level: &level,
                    depth: &depth,
                };
                let mut events = 0usize;
                for tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point {
                                x: 2 + tick % 36,
                                y: 10,
                            },
                            false,
                            snake_game::game::SunPhase::Night,
                            snake_game::game::Season::Winter,
                            snake_game::game::Front::Clear,
                            1,
                            fields,
                        )
                        .len();
                }
                events + engine.lit_cells as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("badger_clan", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let depth = vec![0u8; cells];
                let flora = vec![120u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![6u8; cells];
                let worm = vec![160u8; cells];
                let mut engine =
                    snake_game::game::BadgerEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, flora, flame, level, worm)
            },
            |(mut engine, depth, flora, flame, level, worm)| {
                // 1,200 dusk/night ticks: founding,
                // emergence, foraging, digging.
                let fields = snake_game::game::BadgerFields {
                    depth: &depth,
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    worm: &worm,
                };
                let mut events = 0usize;
                for tick in 0..1_200u16 {
                    let phase = if tick < 300 {
                        snake_game::game::SunPhase::Dusk
                    } else {
                        snake_game::game::SunPhase::Night
                    };
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            phase,
                            snake_game::game::Season::Spring,
                            snake_game::game::Front::Rain,
                            1,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.surfaced as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("bat_colony", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let mut depth = vec![0u8; cells];
                for y in 14..18usize {
                    for x in 4..36usize {
                        depth[y * 40 + x] = 3;
                    }
                }
                let flora = vec![140u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![7u8; cells];
                let song = vec![90u8; cells];
                let glow = vec![80u8; cells];
                let mut engine =
                    snake_game::game::BatEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, flora, flame, level, song, glow)
            },
            |(mut engine, depth, flora, flame, level, song, glow)| {
                // 1,200 dusk/night ticks: founding,
                // emergence, hawking, sonar pulses.
                let fields = snake_game::game::BatFields {
                    depth: &depth,
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    song: &song,
                    glow: &glow,
                };
                let mut events = 0usize;
                for tick in 0..1_200u16 {
                    let phase = if tick < 300 {
                        snake_game::game::SunPhase::Dusk
                    } else {
                        snake_game::game::SunPhase::Night
                    };
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            phase,
                            snake_game::game::Season::Summer,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.flying as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("otter_family", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let mut depth = vec![0u8; cells];
                for y in 14..18usize {
                    for x in 4..36usize {
                        depth[y * 40 + x] = 3;
                    }
                }
                let flow = vec![1i8; cells];
                let flora = vec![140u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![7u8; cells];
                let ice = vec![0u8; cells];
                let frogs = vec![1u8; cells];
                let mut engine =
                    snake_game::game::OtterEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, depth, flow, flora, flame, level, ice, frogs)
            },
            |(mut engine, depth, flow, flora, flame, level, ice, frogs)| {
                // 1,200 dawn/dusk ticks: founding,
                // romp, swimming, diving, sliding.
                let fields = snake_game::game::OtterFields {
                    depth: &depth,
                    flow: &flow,
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    frogs: &frogs,
                };
                let mut events = 0usize;
                for tick in 0..1_200u16 {
                    let phase = if tick < 600 {
                        snake_game::game::SunPhase::Dawn
                    } else {
                        snake_game::game::SunPhase::Dusk
                    };
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            phase,
                            snake_game::game::Season::Summer,
                            snake_game::game::Front::Rain,
                            1,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.out as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("wolf_pack", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![160u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![8u8; cells];
                let ice = vec![0u8; cells];
                let depth = vec![0u8; cells];
                let prey_animals = vec![1u8; cells];
                let mut engine =
                    snake_game::game::WolfEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                engine.hunger = 90;
                (engine, flora, flame, level, ice, depth, prey_animals)
            },
            |(mut engine, flora, flame, level, ice, depth, prey_animals)| {
                // 1,200 dusk/night ticks: founding,
                // chorus, gathering, hunts, chases.
                let fields = snake_game::game::WolfFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                    prey_animals: &prey_animals,
                };
                let mut events = 0usize;
                for tick in 0..1_200u16 {
                    let phase = if tick < 600 {
                        snake_game::game::SunPhase::Dusk
                    } else {
                        snake_game::game::SunPhase::Night
                    };
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            phase,
                            snake_game::game::Season::Summer,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.out as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("lynx_circuit", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![160u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![8u8; cells];
                let ice = vec![0u8; cells];
                let depth = vec![0u8; cells];
                let prey_animals = vec![1u8; cells];
                let mut engine =
                    snake_game::game::LynxEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                engine.hunger = 90;
                (engine, flora, flame, level, ice, depth, prey_animals)
            },
            |(mut engine, flora, flame, level, ice, depth, prey_animals)| {
                // 1,200 dusk/night ticks: founding,
                // circuit patrol, stalks, pounces,
                // cache feedings.
                let fields = snake_game::game::LynxFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                    prey_animals: &prey_animals,
                };
                let mut events = 0usize;
                for tick in 0..1_200u16 {
                    let phase = if tick < 600 {
                        snake_game::game::SunPhase::Dusk
                    } else {
                        snake_game::game::SunPhase::Night
                    };
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            phase,
                            snake_game::game::Season::Summer,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            &[],
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.out as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("bear_year", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![160u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![8u8; cells];
                let ice = vec![0u8; cells];
                let mut depth = vec![0u8; cells];
                for y in 0..20 {
                    for x in 34..40 {
                        depth[y * 40 + x] = 1;
                    }
                }
                let forage_animals = vec![1u8; cells];
                let mut engine =
                    snake_game::game::BearEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                engine.hunger = 90;
                (engine, flora, flame, level, ice, depth, forage_animals)
            },
            |(mut engine, flora, flame, level, ice, depth, forage_animals)| {
                // 1,200 autumn ticks: founding,
                // rub-tree round, hyperphagia
                // feeding bouts, fat packing.
                let fields = snake_game::game::BearFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                    forage_animals: &forage_animals,
                };
                let mut events = 0usize;
                for tick in 0..1_200u16 {
                    let phase = if tick < 600 {
                        snake_game::game::SunPhase::Dusk
                    } else {
                        snake_game::game::SunPhase::Night
                    };
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            phase,
                            snake_game::game::Season::Autumn,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.out as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("squirrel_year", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![8u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![8u8; cells];
                let ice = vec![0u8; cells];
                let depth = vec![0u8; cells];
                let mut engine =
                    snake_game::game::SquirrelEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, flora, flame, level, ice, depth)
            },
            |(mut engine, flora, flame, level, ice, depth)| {
                // 1,200 autumn ticks: founding,
                // mast circuit, hyper-hoarding
                // bury trips, cache field growth.
                let fields = snake_game::game::SquirrelFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                };
                let mut events = 0usize;
                for _tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            snake_game::game::SunPhase::Day,
                            snake_game::game::Season::Autumn,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.stores() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("mole_year", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![8u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![8u8; cells];
                let ice = vec![0u8; cells];
                let depth = vec![0u8; cells];
                let mut engine =
                    snake_game::game::MoleEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, flora, flame, level, ice, depth)
            },
            |(mut engine, flora, flame, level, ice, depth)| {
                // 1,200 autumn dawn ticks: founding,
                // main runs, feeding-run digging,
                // hills, worm catches and hauls.
                let fields = snake_game::game::MoleFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                };
                let mut events = 0usize;
                for _tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            snake_game::game::SunPhase::Dawn,
                            snake_game::game::Season::Autumn,
                            snake_game::game::Front::Rain,
                            1,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.stores() as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("crane_migration", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![8u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![6u8; cells];
                let ice = vec![0u8; cells];
                let mut depth = vec![0u8; cells];
                for y in 0..20usize {
                    for x in 32..40usize {
                        depth[y * 40 + x] = 1;
                    }
                }
                let wind_x = vec![0i8; cells];
                let wind_y = vec![-3i8; cells];
                let mut engine =
                    snake_game::game::CraneEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, flora, flame, level, ice, depth, wind_x, wind_y)
            },
            |(mut engine, flora, flame, level, ice, depth, wind_x, wind_y)| {
                // 1,200 autumn day ticks: founding,
                // staging, feeding circuit, gleaning,
                // bugles, and the departure circle.
                let fields = snake_game::game::CraneFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                    wind_x: &wind_x,
                    wind_y: &wind_y,
                };
                let mut events = 0usize;
                for _tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            snake_game::game::SunPhase::Day,
                            snake_game::game::Season::Autumn,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.present as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("weasel_circuit", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![8u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![6u8; cells];
                let ice = vec![0u8; cells];
                let mut depth = vec![0u8; cells];
                let mut rabbits = vec![0u8; cells];
                for y in 0..20usize {
                    for x in 0..40usize {
                        if x >= 34 {
                            depth[y * 40 + x] = 1;
                        }
                        if (8..=12).contains(&x)
                            && (3..=7).contains(&y)
                        {
                            rabbits[y * 40 + x] = 6;
                        }
                    }
                }
                let mut engine =
                    snake_game::game::WeaselEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (engine, flora, flame, level, ice, depth, rabbits)
            },
            |(mut engine, flora, flame, level, ice, depth, rabbits)| {
                // 1,200 summer dawn ticks: founding,
                // bounding circuit, hunts, burrow
                // dives, war-dance, caching.
                let fields = snake_game::game::WeaselFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                    rabbits: &rabbits,
                };
                let mut events = 0usize;
                for _tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            snake_game::game::SunPhase::Dawn,
                            snake_game::game::Season::Summer,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            0,
                            fields,
                        )
                        .len();
                }
                events + engine.present as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("boar_year", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![8u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![6u8; cells];
                let ice = vec![0u8; cells];
                let mut depth = vec![0u8; cells];
                let mut mast = vec![0u8; cells];
                let mut worms = vec![0u8; cells];
                for y in 0..20usize {
                    for x in 0..40usize {
                        if x >= 34 {
                            depth[y * 40 + x] = 1;
                        }
                        if (8..=12).contains(&x)
                            && (3..=7).contains(&y)
                        {
                            mast[y * 40 + x] = 7;
                        }
                        if (20..=25).contains(&x)
                            && (10..=14).contains(&y)
                        {
                            worms[y * 40 + x] = 7;
                        }
                    }
                }
                let moisture = vec![6u8; cells];
                let mut engine =
                    snake_game::game::BoarEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (
                    engine, flora, flame, level, ice, depth,
                    mast, worms, moisture,
                )
            },
            |(
                mut engine,
                flora,
                flame,
                level,
                ice,
                depth,
                mast,
                worms,
                moisture,
            )| {
                // 1,200 summer dusk ticks: founding,
                // travelling in file, rooting,
                // wallowing, rubbing.
                let fields = snake_game::game::BoarFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                    mast: &mast,
                    worms: &worms,
                    moisture: &moisture,
                };
                let mut events = 0usize;
                for _tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            snake_game::game::SunPhase::Dusk,
                            snake_game::game::Season::Summer,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.present as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("ant_year", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![8u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![6u8; cells];
                let ice = vec![0u8; cells];
                let mut depth = vec![0u8; cells];
                let mut mast = vec![0u8; cells];
                let mut worms = vec![0u8; cells];
                for y in 0..20usize {
                    for x in 0..40usize {
                        if x >= 34 {
                            depth[y * 40 + x] = 1;
                        }
                        if (8..=12).contains(&x)
                            && (3..=7).contains(&y)
                        {
                            mast[y * 40 + x] = 7;
                        }
                        if (20..=25).contains(&x)
                            && (10..=14).contains(&y)
                        {
                            worms[y * 40 + x] = 7;
                        }
                    }
                }
                let moisture = vec![6u8; cells];
                let mut engine =
                    snake_game::game::AntEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (
                    engine, flora, flame, level, ice, depth,
                    mast, worms, moisture,
                )
            },
            |(
                mut engine,
                flora,
                flame,
                level,
                ice,
                depth,
                mast,
                worms,
                moisture,
            )| {
                // 1,200 summer midday ticks:
                // founding, columns out, harvests,
                // laden returns, pheromone roads.
                let fields = snake_game::game::AntFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                    mast: &mast,
                    worms: &worms,
                    moisture: &moisture,
                };
                let mut events = 0usize;
                for _tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            snake_game::game::SunPhase::Day,
                            snake_game::game::Season::Summer,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.present as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("heron_year", |b| {
        b.iter_batched(
            || {
                let cells = 40 * 20;
                let flora = vec![8u8; cells];
                let flame = vec![0u8; cells];
                let level = vec![6u8; cells];
                let ice = vec![0u8; cells];
                let mut depth = vec![0u8; cells];
                let mut fish = vec![0u8; cells];
                let mut frogs = vec![0u8; cells];
                for y in 0..20usize {
                    for x in 0..40usize {
                        if x >= 30 {
                            depth[y * 40 + x] = 1;
                            fish[y * 40 + x] = 180;
                        }
                        if x >= 36 {
                            depth[y * 40 + x] = 2;
                        }
                        if (20..=25).contains(&x)
                            && (10..=14).contains(&y)
                        {
                            depth[y * 40 + x] = 1;
                            frogs[y * 40 + x] = 9;
                        }
                    }
                }
                let moisture = vec![6u8; cells];
                let mut engine =
                    snake_game::game::HeronEngine::default();
                engine.reset(42, 40, 20);
                engine.ensure(42, 40, 20);
                (
                    engine, flora, flame, level, ice, depth,
                    fish, frogs, moisture,
                )
            },
            |(
                mut engine,
                flora,
                flame,
                level,
                ice,
                depth,
                fish,
                frogs,
                moisture,
            )| {
                // 1,200 summer dawn ticks:
                // founding, flight lanes, statue
                // stalks, strikes, chick feedings.
                let fields = snake_game::game::HeronFields {
                    flora: &flora,
                    flame: &flame,
                    level: &level,
                    ice: &ice,
                    depth: &depth,
                    fish: &fish,
                    frogs: &frogs,
                    moisture: &moisture,
                };
                let mut events = 0usize;
                for _tick in 0..1_200u16 {
                    events += engine
                        .on_tick(
                            Point { x: 1, y: 18 },
                            false,
                            snake_game::game::SunPhase::Dawn,
                            snake_game::game::Season::Summer,
                            snake_game::game::Front::Clear,
                            1,
                            &[],
                            fields,
                        )
                        .len();
                }
                events + engine.present as usize
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("framebuffer_present", |b| {
        // Present 60 real drawn frames through the diff
        // presenter: parse + diff + emit, the per-frame cost
        // that replaces a 13-17 KB full repaint.
        b.iter_batched(
            || {
                let mut game = make_game(40, 20);
                game.auto_pilot = true;
                let mut frames = Vec::new();
                for _ in 0..60 {
                    game.update();
                    let mut raw = Vec::new();
                    snake_game::ui::draw(&game, &mut raw).expect("draw");
                    frames.push(raw);
                }
                frames
            },
            |frames| {
                let mut presenter = snake_game::render::Presenter::new();
                let mut sink = Vec::new();
                for raw in &frames {
                    presenter.present(raw, 80, 24, &mut sink).expect("present");
                }
                sink.len()
            },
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

criterion_group!(
    benches,
    bench_meta_systems,
    bench_history,
    bench_hazard_projections,
    bench_hazard_queries
);
criterion_main!(benches);
