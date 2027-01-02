//! Headless screenshot harness: stages a deterministic mid-game scene and
//! renders it to a PPM image, so visual changes can be judged on evidence.
//!
//! Usage: `cargo run --example screenshot -- <out.ppm> [legacy|new|motion|arena|ghost|contract|fx|vision|rivals|expedition|replay|seed|academy|biome|biome-frost|biome-ember|biome-crystal|biome-meadow|danger|momentum|forage|remnant|coilcraft|deck|hud|wayfinder|reflex|territory|hunt|season|digestion|calm|frame|input|shadow|serpent|chronicle|scent|terrain|water|flora|wind|thermal|echo|decay|fire|mycelium|pollinator|aviary|burrow|dew|firefly|tide|butterfly|frog|dragonfly|snail|hedgehog|raccoon|skunk|opossum|porcupine|armadillo|platypus|pangolin|chameleon|axolotl|capybara|meerkat|kangaroo|wombat|echidna|koala|bilby|quokka|sugar_glider|devil|numbat|quoll|cricket|owl|deer|fox|rabbit|trophic|frost|beaver|aurora|badger|bat|otter|wolf|lynx|bear|squirrel|mole|crane|weasel|boar|ant|heron] [theme]`
//! `danger` stages Danger Sense: the snake threaded into a pocket
//! smaller than its body, warning HUD up, head light gone red.
//! `academy` stages the Snake Academy lesson select: early lessons
//! cleared with stars, the next lesson's coach card selected.
//! `seed` stages the Seeded Run entry screen: a typed share code,
//! today's daily seed on offer, and best-per-seed records.
//! `replay` stages the Replay Theater mid-playback: a recorded
//! autopilot run rewound to a highlight, timeline and share code.
//! `expedition` stages the Campaign route map mid-expedition:
//! start cleared, three lanes open, a relic already banked.
//! `rivals` stages the live-rival race: Vex, Moss, and Rook on the
//! board at once, racing the player for the same food.
//! `vision` stages the accessibility engine: deuteranopia-adapted
//! palette (blue snake, orange food), skull-glyph poison, narration on.
//! `ghost` stages a ghost-rival race: the translucent spectral snake
//! of a recorded best run replaying under the player.
//! `arena` stages a phase-4 Fort living-arena layout with the next
//! pattern telegraphed, so arena escalation can be judged on evidence.
//! `contract` stages a live Beacon contract: golden diamond across
//! the board, HUD tracker showing distance and deadline.
//! `fx` stages the particle engine mid-celebration: eat burst +
//! ring at the head, contract confetti, ember trail, ambient motes.
//! `motion` stages a mid-glide frame (alpha=0.5, eat popup + squash +
//! shake) so the animation engine can be judged on evidence too.
//! `wayfinder` stages the Wayfinder trail: a golden truffle across
//! the board with the breadcrumb route, chevrons, and pulsing ring
//! routed around the snake's own body.
//! `reflex` stages the Reflex dodge: a wall one cell ahead of the
//! head, a full meter, and the cyan afterimage on the fatal cell.
//! `territory` stages the Territory ink: a closed loop claiming
//! its fortified inside, a rival trail crossing the board, and
//! coverage on the HUD.
//! `hunt` stages the Hunt prey: a fattened fawn grazing with its
//! scent ring up, a hare bolting from the head, and a winded
//! mouse cornered near the wall.
//! `season` stages the Season sky: winter snowfall at full
//! intensity over the board, exposure banked, attune ready,
//! frost forecast on the HUD.
//! `digestion` stages the Digestion gut: a long snake carrying
//! a golden meal, a prey catch, and plain food at swollen
//! segments, gut view on, chain live.
//! `calm` stages the Calm Engine: a busy board flooded with
//! routine popups, where a critical golden-card popup evicts
//! noise and survives under the Balanced budget.
//! `frame` stages the Framebuffer Engine: 120 autopilot frames
//! through the diff presenter, byte totals versus the legacy
//! full repaint, replay-equivalence, and the parsed cell grid.
//! `chronicle` stages the Chronicle Engine: a finished run's
//! Daily Coil front page in a bounded panel, where the game-over
//! summary wall used to run past the bottom of the board.
//! `scent` stages the Scent Engine: food, prey, poison, and
//! golden forage plumes diffusing across the floor in channel
//! colors, the snake's own trail behind it, sample on the HUD.
//! `legacy` reproduces the old flat web rendering (black board, white square
//! snake, green square food); `new` renders through the render engine.
//! Also prints the terminal frame (ANSI stripped) to stdout.

use std::collections::VecDeque;
use std::io::Write as _;

use snake_game::game::{Difficulty, Game, GameState, Particle, Theme};
use snake_game::snake::{Direction, Point};

fn staged_game(theme: Theme) -> Game {
    let mut game = Game::new(40, 20, false, 'o', theme, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game.score = 12_480;
    // A long S-curve snake so gradients and light pools are visible.
    let mut body = VecDeque::new();
    for x in (8..=26).rev() {
        body.push_back(Point { x, y: 6 });
    }
    for y in 7..=10 {
        body.push_back(Point { x: 8, y });
    }
    for x in 9..=20 {
        body.push_back(Point { x, y: 10 });
    }
    game.snake.body = body;
    game.snake.direction = Direction::Right;
    game.food = Point { x: 31, y: 5 };
    for p in [
        Point { x: 5, y: 14 },
        Point { x: 6, y: 14 },
        Point { x: 33, y: 13 },
        Point { x: 33, y: 14 },
        Point { x: 18, y: 15 },
    ] {
        game.obstacles.insert(p);
    }
    // A few mid-burst particles near the head, as after eating.
    for i in 0..14u16 {
        let angle = f32::from(i) * 0.45;
        let mut p = Particle::new(
            26.0 + angle.cos() * 2.2,
            6.0 + angle.sin() * 1.6,
            angle.cos(),
            angle.sin(),
            10.0,
            snake_game::game::ParticleKind::Spark,
            snake_game::color::Color::Yellow,
        );
        p.lifetime = 6.0;
        game.particles.push(p);
    }
    game
}

fn write_ppm(path: &str, width: usize, height: usize, pixels: &[(u8, u8, u8)]) {
    let mut out = Vec::with_capacity(width * height * 3 + 32);
    out.extend_from_slice(format!("P6\n{width} {height}\n255\n").as_bytes());
    for &(r, g, b) in pixels {
        out.extend_from_slice(&[r, g, b]);
    }
    std::fs::write(path, out).expect("write ppm");
}

fn legacy_pixels(game: &Game, cell: usize) -> (usize, usize, Vec<(u8, u8, u8)>) {
    let w = usize::from(game.width) * cell;
    let h = usize::from(game.height) * cell;
    let mut px = vec![(0u8, 0u8, 0u8); w * h];
    let mut fill = |cx: u16, cy: u16, color: (u8, u8, u8)| {
        for y in usize::from(cy) * cell..(usize::from(cy) + 1) * cell {
            for x in usize::from(cx) * cell..(usize::from(cx) + 1) * cell {
                px[y * w + x] = color;
            }
        }
    };
    for y in 0..game.height {
        for x in 0..game.width {
            if x == 0 || x == game.width - 1 || y == 0 || y == game.height - 1 {
                fill(x, y, (0x55, 0x55, 0x55));
            }
        }
    }
    fill(game.food.x, game.food.y, (0x00, 0xFF, 0x00));
    for obs in &game.obstacles {
        fill(obs.x, obs.y, (0xFF, 0x00, 0x00));
    }
    for part in &game.snake.body {
        fill(part.x, part.y, (0xFF, 0xFF, 0xFF));
    }
    (w, h, px)
}

fn print_terminal_frame(game: &Game) {
    let mut buf: Vec<u8> = Vec::new();
    snake_game::ui::draw(game, &mut buf).expect("draw terminal frame");
    let text = String::from_utf8_lossy(&buf);
    // Strip CSI escape sequences, keep the glyphs and cursor moves as spaces.
    let mut clean = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            let _ = chars.next(); // '['
            for n in chars.by_ref() {
                if ('@'..='~').contains(&n) {
                    break;
                }
            }
            clean.push(' ');
        } else {
            clean.push(c);
        }
    }
    let _ = writeln!(std::io::stdout(), "{clean}");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args.get(1).map_or("screenshot.ppm", String::as_str);
    let mode = args.get(2).map_or("new", String::as_str);
    let theme = match args.get(3).map_or("classic", String::as_str) {
        "neon" => Theme::Neon,
        "ocean" => Theme::Ocean,
        "galactic" => Theme::Galactic,
        "cyberpunk" => Theme::Cyberpunk,
        "solar" => Theme::Solar,
        "matrix" => Theme::Matrix,
        "retro" => Theme::Retro,
        "dark" => Theme::Dark,
        _ => Theme::Classic,
    };
    let mut game = staged_game(theme);
    if mode == "motion" {
        // Previous tick: the whole body one cell left of where it is
        // now, so alpha=0.5 catches the snake mid-glide. An eat event
        // adds the score popup, squash, and a touch of shake.
        let mut prev = game.snake.body.clone();
        for cell in &mut prev {
            cell.x = cell.x.saturating_sub(1);
        }
        game.anim.track.commit(&prev);
        let curr = game.snake.body.clone();
        game.anim.track.commit(&curr);
        game.anim.alpha = 0.5;
        game.anim.on_event(
            snake_game::audio::AudioEvent::Eat { combo: 8 },
            game.snake.head(),
            24,
        );
        game.anim.juice.add_trauma(0.5);
        game.anim.advance(0.06);
        let head = game.anim.body_positions()[0];
        eprintln!(
            "motion frame: alpha=0.5 head at ({:.2}, {:.2}) discrete {:?}, popups={}, shake={:?}",
            head.x,
            head.y,
            game.snake.head(),
            game.anim.juice.popups.len(),
            game.anim.juice.shake_offset()
        );
    }
    if mode == "arena" {
        // Stage a mid-run living arena: Fort walls raised (phase 4),
        // Spiral telegraphed as the incoming phase.
        use rand::SeedableRng as _;
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        game.arena.phase = 4;
        game.arena.pattern = Some(snake_game::game::ArenaPattern::Fort);
        for cell in snake_game::game::arena::generate_pattern(
            snake_game::game::ArenaPattern::Fort,
            game.width,
            game.height,
            4,
            &mut rng,
        ) {
            if !game.snake.body_map.contains_key(&cell) && cell != game.food {
                game.obstacles.insert(cell);
                game.arena.walls.insert(cell);
            }
        }
        game.arena.telegraph = snake_game::game::arena::generate_pattern(
            snake_game::game::ArenaPattern::Spiral,
            game.width,
            game.height,
            5,
            &mut rng,
        )
        .into_iter()
        .filter(|c| !game.obstacles.contains(c) && !game.snake.body_map.contains_key(c))
        .collect();
        game.arena.telegraph_ticks = 15;
        eprintln!(
            "arena frame: phase={} walls={} telegraph={}",
            game.arena.phase,
            game.arena.walls.len(),
            game.arena.telegraph.len()
        );
    }
    if mode == "ghost" {
        // Stage a ghost race: a recorded best run sweeping the lower
        // board, replayed to mid-run under the player's snake.
        use snake_game::game::{GameMode, GhostFrame, GhostRun};
        let mut frames = Vec::new();
        let mut x = 4u16;
        let mut y = 15u16;
        for tick in 0..60u32 {
            if tick < 26 {
                x += 1;
            } else if tick < 34 {
                y -= 1;
            } else {
                x -= 1;
            }
            frames.push(GhostFrame(
                x,
                y,
                u16::try_from(5 + tick / 3).unwrap_or(25),
                tick * 40,
                tick / 6,
            ));
        }
        let best = GhostRun {
            mode: GameMode::SinglePlayer,
            width: game.width,
            height: game.height,
            score: 2400,
            food: 10,
            ticks: 60,
            frames,
            splits: (1..=10).map(|i| i * 6).collect(),
        };
        game.ghost
            .begin(GameMode::SinglePlayer, game.width, game.height, Some(best));
        for _ in 0..42 {
            game.ghost
                .record(game.snake.head(), game.snake.body.len(), 1500, 7);
        }
        eprintln!(
            "ghost frame: tick={} ghost_body={} pace={:?} hud={:?}",
            game.ghost.tick,
            game.ghost.ghost_body().len(),
            game.ghost.pace(1500, 7),
            game.ghost.hud_label(1500, 7)
        );
    }
    if mode == "contract" {
        // Stage a Beacon contract mid-run: beacon far from the head,
        // a couple of contracts already banked for the streak.
        use snake_game::game::{ContractKind, ContractSnapshot};
        game.contracts.completed = 2;
        game.contracts.streak = 2;
        game.contracts.best_streak = 2;
        let snapshot = ContractSnapshot {
            food: 14,
            chain: 3,
            length: u32::try_from(game.snake.body.len()).unwrap_or(0),
            arena_phase: game.arena.phase,
            deaths: 0,
            head: game.snake.head(),
        };
        game.contracts
            .issue(ContractKind::Beacon, snapshot, Some(Point { x: 34, y: 16 }));
        eprintln!(
            "contract frame: beacon={:?} hud={:?}",
            game.contracts.beacon(),
            game.contracts.hud_label(game.snake.head())
        );
    }
    if mode == "fx" {
        // Stage the particle engine mid-celebration: eat burst +
        // ring at the head, contract confetti volley, ember trail
        // along the body, ambient motes — stepped a few ticks so
        // gravity, flutter, and glyph aging are all visible.
        let head = game.snake.head();
        game.particles
            .eat_burst(f32::from(head.x), f32::from(head.y), 14);
        game.particles
            .contract_confetti(f32::from(head.x), f32::from(head.y), 6);
        game.particles
            .level_up_fountain(f32::from(head.x) - 8.0, f32::from(head.y) + 4.0);
        for segment in game.snake.body.iter().step_by(2) {
            game.particles
                .trail_ember(f32::from(segment.x), f32::from(segment.y), 12);
        }
        for _ in 0..30 {
            game.particles.ambient(game.width, game.height);
        }
        for _ in 0..4 {
            game.particles.step(game.width, game.height);
        }
        eprintln!(
            "fx frame: live={} peak={} spawned={}",
            game.particles.len(),
            game.particles.peak,
            game.particles.spawned_total
        );
    }
    if mode == "vision" {
        use snake_game::accessibility::VisionMode;
        use snake_game::render::ThemePalette;
        game.stats.accessibility.vision = VisionMode::Deuteranopia;
        game.stats.accessibility.narration = true;
        game.poison_food = Some((Point { x: 30, y: 12 }, game.sim_tick));
        game.bonus_food = Some((Point { x: 14, y: 15 }, game.sim_tick));
        game.announcer.push(
            0,
            snake_game::accessibility::AnnouncementKind::System,
            "Vision: Deuteranopia — blue snake, orange food, skull poison".to_string(),
        );
        let authored = ThemePalette::for_theme(theme);
        let adapted = VisionMode::Deuteranopia.adapt_palette(authored);
        eprintln!(
            "vision frame: mode=Deuteranopia theme={theme:?} critical_min_distance authored={:.0} adapted={:.0}",
            VisionMode::Deuteranopia.critical_min_distance(&authored),
            VisionMode::Deuteranopia.critical_min_distance(&adapted),
        );
    }
    if mode == "rivals" {
        // Stage all three live rivals mid-race: enter them through
        // the real director (food thresholds crossed at once), then
        // let them route for a few dozen ticks toward the food.
        game.food_eaten_session = 45;
        game.update();
        // Pose the three racers mid-board at racing lengths so the
        // frame shows identity colors/glyphs, not spawn corners.
        let poses: [(Vec<Point>, Direction, u32); 3] = [
            (
                (24..=32).rev().map(|x| Point { x, y: 14 }).collect(),
                Direction::Right,
                7,
            ),
            (
                (6..=12).rev().map(|x| Point { x, y: 16 }).collect(),
                Direction::Right,
                5,
            ),
            (
                (8..=13).map(|y| Point { x: 35, y }).collect(),
                Direction::Up,
                3,
            ),
        ];
        for (rival, (body, direction, food)) in game.rivals.rivals.iter_mut().zip(poses) {
            rival.body = body.into_iter().collect();
            rival.direction = direction;
            rival.food_eaten = food;
            rival.alive = true;
            rival.respawn_ticks = 0;
        }
        eprintln!(
            "rivals frame: entered={} alive={} stolen={} hud={:?} standings={:?}",
            game.rivals.entered_total,
            game.rivals.alive_count(),
            game.rivals.food_stolen,
            game.rivals.hud_label(game.food_eaten_session),
            game.rivals
                .rivals
                .iter()
                .map(|r| format!(
                    "{} head={:?} len={} food={}",
                    r.personality.name(),
                    r.head(),
                    r.body.len(),
                    r.food_eaten
                ))
                .collect::<Vec<_>>(),
        );
    }
    if mode == "expedition" {
        // Stage the route map after the first clear: current position
        // marked, three lanes reachable, carried state and a relic
        // in the header, selected node detailed below the map.
        use snake_game::game::ExpeditionRelic;
        game.stats.expedition.start_new(42);
        let start = game.stats.expedition.map().start().clone();
        game.stats.expedition.carried_score = 1240;
        game.stats.expedition.carried_lives = 2;
        game.stats.expedition.carried_length = 14;
        game.stats.expedition.carried_player_level = 4;
        game.stats.expedition.relics = vec![ExpeditionRelic::CoinCompass];
        game.stats.expedition.complete_node(&start, 45);
        let _ = game.stats.expedition.selected_node();
        game.mode = snake_game::game::GameMode::Campaign;
        game.state = GameState::ExpeditionMap;
        eprintln!(
            "expedition frame: act={} reachable={:?} selected={:?} carried={:?}",
            game.stats.expedition.act,
            game.stats.expedition.reachable_ids(),
            game.stats.expedition.selected,
            game.stats.expedition.carried_label(),
        );
        for line in game.stats.expedition.map_lines() {
            eprintln!("{line}");
        }
    }
    if mode == "replay" {
        // Record a real autopilot run, finish the film, open the
        // theater and jump to a highlight so the frame shows the
        // recorded board, timeline, and transport state.
        use snake_game::game::ReplayInput;
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                break;
            }
            game.update();
        }
        if game.replay.last.is_none() {
            game.replay
                .finish(game.score, game.food_eaten_session, "screenshot", true);
        }
        game.open_replay_theater(GameState::Menu);
        game.handle_replay_input(ReplayInput::NextHighlight);
        game.handle_replay_input(ReplayInput::NextHighlight);
        if let Some(recording) = game.replay.current().cloned() {
            let index = game.replay.cursor_index();
            // Pose the live board at the film frame so the PPM
            // render matches the theater's recorded moment.
            game.snake.body = recording.body_at(index).into_iter().collect();
            if let Some(frame) = recording.frame_at(index) {
                game.food = frame.food;
                game.score = frame.score;
            }
            eprintln!(
                "replay frame: frames={} highlights={} cursor={} speed={}x share_code_chars={}",
                recording.frames.len(),
                recording.highlights.len(),
                index,
                game.replay.speed(),
                game.replay.share_code().map_or(0, |code| code.len()),
            );
            eprintln!("{}", recording.timeline(index, 64));
            for line in recording.board_lines(index) {
                eprintln!("{line}");
            }
        }
    }
    if mode == "seed" {
        // Stage the entry screen with a typed code and a small
        // best-per-seed table, as a returning seed racer sees it.
        use snake_game::game::{Difficulty as Diff, GameMode, SeedCode};
        let code = SeedCode {
            seed: 4242,
            mode: GameMode::SinglePlayer,
            difficulty: Diff::Normal,
            width: 40,
            height: 20,
        };
        let fingerprint = game.fingerprint;
        game.seed_store.record(&code, 1230, 38, &fingerprint);
        game.seed_store.record(
            &SeedCode { seed: 7, ..code },
            860,
            25,
            &fingerprint,
        );
        game.open_seed_entry();
        game.seed_entry.buffer = code.encode();
        eprintln!("seed frame: code={} daily={}", code.encode(), game.seed_entry.daily_seed);
        for line in game.seed_entry.lines(&game.seed_store) {
            eprintln!("{line}");
        }
    }
    if mode == "academy" {
        // Stage the lesson select mid-curriculum: three lessons
        // cleared with stars, Banked Offers up next.
        use snake_game::game::Lesson;
        for (lesson, stars, ticks) in [
            (Lesson::FirstBites, 3, 210),
            (Lesson::TurnQueue, 2, 520),
            (Lesson::ComboChain, 3, 430),
        ] {
            game.stats.academy.record_clear(lesson, stars, ticks);
        }
        game.stats.academy.attempts = 5;
        game.open_academy();
        game.academy.last_result =
            Some("Combo Chain cleared ★★★ in 430t — +45 coins. Next lesson unlocked.".to_string());
        eprintln!(
            "academy frame: cleared={} stars={} selection={}",
            game.stats.academy.cleared_count(),
            game.stats.academy.total_stars(),
            game.academy.selection
        );
        for line in game.academy.screen_lines(&game.stats.academy) {
            eprintln!("{line}");
        }
    }
    if mode.starts_with("biome") {
        // Stage a migrated world: biome identity palette, terrain
        // tiles, and the place's ambient air mid-drift.
        use snake_game::game::Biome;
        let biome = match mode {
            "biome-frost" => Biome::Frostfall,
            "biome-ember" => Biome::EmberWastes,
            "biome-crystal" => Biome::CrystalCavern,
            "biome-meadow" => Biome::Meadow,
            _ => Biome::AbyssalDeep,
        };
        game.biome.reset(42);
        game.biome.previous = biome;
        game.biome.current = biome;
        game.biome.shifts = biome.index() as u32;
        let mut occupied = game.obstacles.clone();
        occupied.extend(game.snake.body.iter().copied());
        occupied.insert(game.food);
        game.biome.scatter(game.width, game.height, &occupied);
        // Stagger vent phases so dormant/warning/erupting all show.
        for (i, tile) in game.biome.tiles.iter_mut().enumerate() {
            tile.phase_seed = (i as u32 * 47) % 260;
        }
        for _ in 0..90 {
            game.particles
                .biome_ambient(game.width, game.height, biome.ambient_spec());
            game.particles.step(game.width, game.height);
        }
        eprintln!(
            "biome frame: {} tiles={} hud={:?}",
            biome.name(),
            game.biome.tiles.len(),
            game.biome.hud_label(game.food_eaten_session)
        );
    }
    if mode == "danger" {
        // Stage a pocket: walls above/below/ahead of the head, body
        // longer than the escape space, one real update so the
        // assessment, warning, and HUD are the game's own.
        game.snake.body = [(14, 10), (13, 10), (12, 10), (11, 10), (10, 10), (9, 10), (8, 10), (7, 10)]
            .iter()
            .map(|&(x, y)| Point { x, y })
            .collect();
        game.snake.rebuild_map();
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.clear();
        game.obstacles.clear();
        for x in 13..=19 {
            game.obstacles.insert(Point { x, y: 9 });
            game.obstacles.insert(Point { x, y: 11 });
        }
        game.obstacles.insert(Point { x: 19, y: 10 });
        game.food = Point { x: 17, y: 10 };
        game.update();
        eprintln!(
            "danger frame: level={} score={:.2} reachable={} exits={} warnings={} hud={:?}",
            game.danger.assessment.level.name(),
            game.danger.assessment.score,
            game.danger.assessment.reachable,
            game.danger.assessment.safe_moves,
            game.danger.warnings,
            game.danger.hud_label()
        );
    }
    if mode == "momentum" {
        // Stage Overdrive: a long straight sprint across open
        // floor, driven through real updates so the tier, streaks,
        // light pool, and HUD are the game's own.
        game.snake.body = [(6, 10), (5, 10), (4, 10), (3, 10), (2, 10)]
            .iter()
            .map(|&(x, y)| Point { x, y })
            .collect();
        game.snake.rebuild_map();
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.clear();
        game.obstacles.clear();
        game.food = Point { x: 36, y: 10 };
        game.is_sprinting = true;
        for _ in 0..11 {
            game.update();
            game.particles.step(game.width, game.height);
        }
        eprintln!(
            "momentum frame: tier={} stamina={:.0} straight={} hud={:?}",
            game.momentum.tier.name(),
            game.momentum.stamina,
            game.momentum.straight,
            game.momentum.hud_label(game.is_sprinting)
        );
    }
    if mode == "forage" {
        // Stage the whole life cycle at once: sprout, ripe berry,
        // golden truffle, rotten pepper, driven through real
        // updates so glyphs, glow, and HUD are the game's own.
        use snake_game::game::{ForagePatch, ForageSpecies};
        game.forage.seeded = true;
        game.forage.spawn_cooldown = u32::MAX;
        game.forage.patches = vec![
            ForagePatch {
                point: Point { x: 8, y: 5 },
                species: ForageSpecies::Berry,
                age_ticks: 10,
            },
            ForagePatch {
                point: Point { x: 16, y: 5 },
                species: ForageSpecies::Berry,
                age_ticks: 200,
            },
            ForagePatch {
                point: Point { x: 24, y: 5 },
                species: ForageSpecies::Truffle,
                age_ticks: 700,
            },
            ForagePatch {
                point: Point { x: 32, y: 5 },
                species: ForageSpecies::Pepper,
                age_ticks: 420,
            },
            ForagePatch {
                point: Point { x: 20, y: 15 },
                species: ForageSpecies::Pepper,
                age_ticks: 150,
            },
        ];
        game.update();
        eprintln!(
            "forage frame: patches={} hud={:?}",
            game.forage.patches.len(),
            game.forage.hud_label()
        );
    }
    if mode == "remnant" {
        // Stage a death legacy mid-reclaim: a fresh heart and soul
        // trail where the old body fell, a fading batch, a ghost
        // echo, and the grave — driven through a real update so
        // glyphs, glow, and HUD are the game's own.
        use snake_game::game::{RemnantKind, RemnantShard};
        let dead_body: Vec<Point> = (0..14)
            .map(|i| Point { x: 26 - i, y: 6 })
            .collect();
        game.remnant.on_death(&dead_body, "You Died!", 9);
        for shard in &mut game.remnant.shards {
            shard.age_ticks = 60;
        }
        // One fading soul and one ghost echo from an older death.
        game.remnant.shards.push(RemnantShard {
            point: Point { x: 10, y: 14 },
            kind: RemnantKind::Soul,
            batch: 0,
            body_len: 12,
            age_ticks: 320,
        });
        game.remnant.shards.push(RemnantShard {
            point: Point { x: 14, y: 14 },
            kind: RemnantKind::Echo,
            batch: 0,
            body_len: 12,
            age_ticks: 560,
        });
        game.update();
        eprintln!(
            "remnant frame: shards={} graves={} hud={:?}",
            game.remnant.shards.len(),
            game.remnant.graves.len(),
            game.remnant.hud_label()
        );
    }
    if mode == "coilcraft" {
        // Stage the body verbs mid-run: a long snake with the Coil
        // Guard armed (ringed segments, cyan head light) and its
        // shed husk lying pale behind it — driven through real casts
        // and an update so glyphs, glow, and HUD are the game's own.
        use snake_game::game::CoilAbility;
        use snake_game::snake::Point;
        game.snake.body = (0..16)
            .map(|i| Point { x: 28 - i, y: 8 })
            .collect();
        game.snake.rebuild_map();
        game.snake.direction = snake_game::snake::Direction::Right;
        let shed_body: Vec<Point> = (0..12)
            .map(|i| Point { x: 24 - i, y: 13 })
            .collect();
        game.coilcraft.leave_husk(&shed_body);
        game.cast_coilcraft(CoilAbility::CoilGuard);
        game.update();
        eprintln!(
            "coilcraft frame: guard={} husk={} len={} hud={:?}",
            game.coilcraft.guard_ticks,
            game.coilcraft.husk.len(),
            game.snake.body.len(),
            game.coilcraft.hud_label(game.snake.body.len())
        );
    }
    if mode == "deck" {
        // Stage a full Decision Deck hand mid-run: a Golden level-up
        // card selected, a Ripening merchant, a Fresh level-up —
        // dealt through the real queue path, aged by hand, then a
        // real update so HUD glyphs are the game's own.
        use snake_game::game::PendingInterrupt;
        game.queue_interrupt(PendingInterrupt::LevelUpChoice);
        game.queue_interrupt(PendingInterrupt::MerchantVisit);
        game.queue_interrupt(PendingInterrupt::LevelUpChoice);
        game.pending_interrupts.hand[0].age_ticks = 400;
        game.pending_interrupts.hand[1].age_ticks = 200;
        game.pending_interrupts.hand[2].age_ticks = 30;
        game.update();
        eprintln!(
            "deck frame: hand={} hud={:?}",
            game.pending_interrupts.len(),
            game.pending_interrupts.hud_label()
        );
    }
    if mode == "hud" {
        // Stage a crowded mid-run strip: a Golden deck card, live
        // rivals/forage/biome labels, then print the Focus layout
        // against the old concatenation width. The terminal frame
        // printed below shows the two-line strip in place.
        use snake_game::game::{HudFocus, HudMode, PendingInterrupt, HUD_DEFAULT_BUDGET};
        game.queue_interrupt(PendingInterrupt::LevelUpChoice);
        game.queue_interrupt(PendingInterrupt::MerchantVisit);
        game.pending_interrupts.hand[0].age_ticks = 400;
        for _ in 0..30 {
            game.auto_pilot = true;
            game.update();
        }
        let segments = game.hud_segments();
        let focus = game
            .hud_focus
            .layout_for_display(&segments, HUD_DEFAULT_BUDGET, game.sim_tick);
        let full = HudFocus::layout_pure(HudMode::Full, &segments, HUD_DEFAULT_BUDGET, game.sim_tick);
        eprintln!(
            "hud frame: segments={} raw_width={} focus_lines={:?} shown={:?} fresh={:?} hidden={:?} urgent={}/{} full_width={}",
            segments.len(),
            focus.raw_width,
            focus.lines,
            focus.shown,
            focus.fresh,
            focus.hidden,
            focus.urgent_shown,
            focus.urgent_total,
            full.width(),
        );
    }
    if mode == "wayfinder" {
        // Stage a golden truffle worth routing for, with ripe forage
        // and plain food competing, then drive real updates with
        // the autopilot following the trail so breadcrumbs,
        // chevrons, ring, flow, and HUD are the game's own.
        use snake_game::game::{ForagePatch, ForageSpecies};
        game.forage.seeded = true;
        game.forage.spawn_cooldown = u32::MAX;
        game.forage.patches = vec![
            ForagePatch {
                point: Point { x: 34, y: 14 },
                species: ForageSpecies::Truffle,
                age_ticks: 700,
            },
            ForagePatch {
                point: Point { x: 14, y: 15 },
                species: ForageSpecies::Berry,
                age_ticks: 200,
            },
        ];
        game.auto_pilot = true;
        for _ in 0..6 {
            game.update();
        }
        eprintln!(
            "wayfinder frame: target={:?} trail={} flow={} contested={} hud={:?}",
            game.wayfinder
                .target
                .map(|target| format!("{}@{}d", target.kind.label(), target.distance)),
            game.wayfinder.trail.len(),
            game.wayfinder.flow,
            game.wayfinder.contested,
            game.wayfinder.hud_label()
        );
    }
    if mode == "reflex" {
        // Stage a fatal cell one step ahead of the staged head
        // (26,6 heading Right) with a full meter, then drive real
        // updates: the guard deflects, and the afterimage triple
        // plus the charged head light are the game's own.
        game.obstacles.insert(Point { x: 27, y: 6 });
        game.obstacles.insert(Point { x: 28, y: 6 });
        game.reflex.meter = snake_game::game::REFLEX_MAX;
        game.auto_pilot = false;
        for _ in 0..3 {
            game.update();
        }
        eprintln!(
            "reflex frame: meter={:.1} armed={} dodges={} chain={} afterimages={} hud={:?}",
            game.reflex.meter,
            game.reflex.armed,
            game.reflex.dodges,
            game.reflex.chain,
            game.reflex.afterimages.len(),
            game.reflex.hud_label()
        );
    }
    if mode == "territory" {
        // Stage a drawn loop through the real paint + enclosure
        // path: ink a rectangle, claim its inside as fortified
        // turf, lay a rival trail across the lower board, then
        // drive real updates so head ink and HUD are the game's.
        use snake_game::game::{TURF_PLAYER, TURF_RIVAL_BASE};
        game.territory.ensure_board(game.width, game.height);
        for x in 6..=22 {
            game.territory.paint(Point { x, y: 4 }, TURF_PLAYER);
            game.territory.paint(Point { x, y: 13 }, TURF_PLAYER);
        }
        for y in 4..=13 {
            game.territory.paint(Point { x: 6, y }, TURF_PLAYER);
            game.territory.paint(Point { x: 22, y }, TURF_PLAYER);
        }
        let enclosed = game.territory.claim_enclosed(&game.obstacles);
        let cells = u32::try_from(enclosed.len()).unwrap_or(0);
        game.territory.settle_enclosure(cells, game.sim_tick);
        for x in 24..=36 {
            game.territory
                .paint(Point { x, y: 16 }, TURF_RIVAL_BASE);
            game.territory
                .paint(Point { x, y: 17 }, TURF_RIVAL_BASE + 1);
        }
        game.auto_pilot = true;
        for _ in 0..4 {
            game.update();
        }
        eprintln!(
            "territory frame: turf={}% peak={}% rivals={} enclosures={} enclosed_cells={} pts={} hud={:?}",
            game.territory.coverage_percent(),
            game.territory.peak_permille / 10,
            game.territory.rival_cells(),
            game.territory.enclosures,
            game.territory.enclosed_cells_total,
            game.territory.points_total,
            game.territory.hud_label()
        );
    }
    if mode == "hunt" {
        // Stage three prey through the real state: a fattened
        // fawn grazing far off, a hare grazing unaware behind
        // a wall three cells from the head (sightlines: its
        // ring dims where it cannot see, and it wears no
        // eye), and a winded mouse by the wall, then drive
        // real updates so movement, mood, and HUD are the
        // game's.
        use snake_game::game::{Prey, PreySpecies};
        game.hunt.prey.clear();
        game.hunt.seeded = true;
        let head = game.snake.head();
        let mut fawn = Prey::new(Point { x: 32, y: 4 }, PreySpecies::Fawn);
        fawn.age_ticks = 900;
        let mut hare = Prey::new(
            Point {
                x: head.x.saturating_add(3).min(game.width - 2),
                y: head.y,
            },
            PreySpecies::Hare,
        );
        hare.flee_ticks = 24;
        hare.stamina = 55.0;
        // A wall between head and hare: inside flee radius,
        // outside sight.
        for y in head.y.saturating_sub(3)..=head.y.saturating_add(3) {
            game.obstacles.insert(Point {
                x: head.x.saturating_add(2).min(game.width - 2),
                y,
            });
        }
        let mut mouse = Prey::new(Point { x: 2, y: 16 }, PreySpecies::Mouse);
        mouse.stamina = 0.0;
        mouse.mood = 3;
        game.hunt.prey = vec![fawn, hare, mouse];
        game.hunt.spawned = 3;
        // Stage a searching boss (see boss_scent.rs intent):
        // it last saw the head at the wall and sweeps the
        // ring around that cell, drawn in every frontend.
        use snake_game::game::{Boss, BossType};
        let last_seen = Point {
            x: head.x.saturating_add(2).min(game.width - 2),
            y: head.y.saturating_sub(4).max(1),
        };
        game.boss_scent.observe(last_seen, false, 0, Some(6));
        for streak in 1..=4 {
            game.boss_scent
                .observe(last_seen, true, streak, Some(6));
        }
        game.bosses = vec![Boss {
            position: Point {
                x: last_seen.x.saturating_add(4).min(game.width - 2),
                y: last_seen.y,
            },
            health: 10,
            max_health: 10,
            move_timer: 0,
            shoot_timer: 0,
            kind: BossType::Charger,
            state_timer: 0,
        }];
        game.auto_pilot = true;
        for _ in 0..3 {
            game.update();
        }
        eprintln!(
            "hunt frame: live={} caught={} hud={:?} prey={:?}",
            game.hunt.prey.len(),
            game.hunt.caught,
            game.hunt.hud_label(game.snake.head()),
            game.hunt
                .prey
                .iter()
                .map(|prey| format!(
                    "{} {:?} @{},{} fat={} pts={} sight_blocked={} unseen={}",
                    prey.species.name(),
                    prey.mood(),
                    prey.point.x,
                    prey.point.y,
                    prey.fat_points(),
                    prey.catch_points(),
                    prey.sight_blocked,
                    prey.unseen_ticks
                ))
                .collect::<Vec<_>>()
        );
    }
    if mode == "season" {
        // Stage a winter snowfall through the real state: full
        // intensity, exposure banked past the attune cost, frost
        // forecast inside the warning window, then drive real
        // updates so precip, HUD, and lights are the game's.
        use snake_game::game::{Front, Season};
        game.season.season = Season::Winter;
        game.season.season_ticks_left = 400;
        game.season.front = Front::Snowfall;
        game.season.intensity = 3;
        game.season.front_ticks_left = 55;
        game.season.next_front = Front::Frost;
        game.season.next_intensity = 2;
        game.season.exposure = 72.0;
        game.season.fronts_seen = 3;
        game.auto_pilot = true;
        for _ in 0..3 {
            game.update();
        }
        let precip = (1..game.height - 1)
            .flat_map(|y| (1..game.width - 1).map(move |x| (x, y)))
            .filter(|(x, y)| game.season.precip_at(*x, *y, game.tick_counter))
            .count();
        eprintln!(
            "season frame: season={} front={} int={} left={} next={} exposure={:.0} ready={} precip_cells={} hud={:?}",
            game.season.season.name(),
            game.season.front.name(),
            game.season.intensity,
            game.season.front_ticks_left,
            game.season.next_front.name(),
            game.season.exposure,
            game.season.attune_ready(),
            precip,
            game.season.hud_label(),
        );
    }
    if mode == "digestion" {
        // Stage a full gut through the real state: grow the body
        // into a long S, swallow meals of every richness, age
        // them down the body with real digestion ticks, then
        // drive real updates so HUD and lights are the game's.
        use snake_game::game::{BolusKind, MomentumTier};
        let head = game.snake.head();
        let mut body: Vec<Point> = Vec::new();
        for x in (8..=head.x).rev() {
            body.push(Point { x, y: head.y });
        }
        for y in head.y + 1..=head.y + 4 {
            body.push(Point { x: 8, y });
        }
        for x in 9..=24 {
            body.push(Point {
                x,
                y: head.y + 4,
            });
        }
        game.snake.body = body.into_iter().collect();
        game.snake.rebuild_map();
        let body_len = game.snake.body.len();
        game.digestion.reset();
        for (kind, value, progress_permille) in [
            (BolusKind::Prey, 110, 820),
            (BolusKind::Golden, 70, 580),
            (BolusKind::Bonus, 24, 340),
            (BolusKind::Food, 4, 90),
        ] {
            game.digestion.swallow(kind, value, body_len);
            let index = game.digestion.boluses.len() - 1;
            let journey = game.digestion.boluses[index].journey_milli;
            game.digestion.boluses[index].age_milli =
                journey * progress_permille / 1000;
        }
        game.digestion.chain = 3;
        game.digestion.best_chain = 3;
        game.digestion.gut_view = true;
        game.digestion.tick(body_len, false, MomentumTier::Cruise);
        game.auto_pilot = true;
        for _ in 0..2 {
            game.update();
        }
        eprintln!(
            "digestion frame: len={} gut={} capacity={} stuffed={} chain={} eta={:?} hud={:?} boluses={:?}",
            game.snake.body.len(),
            game.digestion.boluses.len(),
            snake_game::game::DigestionEngine::capacity(game.snake.body.len()),
            game.digestion.stuffed,
            game.digestion.chain,
            game.digestion.next_digest_eta(),
            game.digestion.hud_label(),
            game.digestion
                .boluses
                .iter()
                .map(|bolus| format!(
                    "{} seg={} val={} swell={:.2}",
                    bolus.kind.name(),
                    bolus.segment(game.snake.body.len()),
                    bolus.value,
                    bolus.swell()
                ))
                .collect::<Vec<_>>()
        );
    }
    if mode == "calm" {
        // Stage a sensory flood through the real choke points:
        // routine events every tick, then one critical golden
        // card. Balanced arbitration coalesces the repeats, caps
        // the popups, and the critical popup survives.
        use snake_game::audio::AudioEvent;
        game.auto_pilot = true;
        for tick in 0..40u64 {
            game.sim_tick = tick;
            game.emit_audio(AudioEvent::GhostSplit { delta_ticks: 3 });
            game.emit_audio(AudioEvent::Digestion { moment: 0, detail: 0 });
            game.emit_audio(AudioEvent::NearMiss { streak: 2 });
            game.anim.juice.score_popup(12, snake_game::anim::FPos::of(game.snake.head()));
            if tick % 4 == 0 {
                game.update();
            }
        }
        game.sim_tick = 41;
        game.emit_audio(AudioEvent::DecisionDeck { tier: 2 });
        game.emit_audio(AudioEvent::Eat { combo: 6 });
        game.update();
        eprintln!(
            "calm frame: mode={} intensity={:.1} peak={:.1} hushed={}/{} audio={}/{} popup={}/{} particle={}/{} narration={}/{} popups={:?} hud={:?}",
            game.calm.mode.name(),
            game.calm.intensity,
            game.calm.peak_intensity,
            game.calm.hushed_total(),
            game.calm.offered_total(),
            game.calm.audio.hushed(),
            game.calm.audio.offered,
            game.calm.popup.hushed(),
            game.calm.popup.offered,
            game.calm.particle.hushed(),
            game.calm.particle.offered,
            game.calm.narration.hushed(),
            game.calm.narration.offered,
            game.anim
                .juice
                .popups
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>(),
            game.calm.hud_label(),
        );
    }
    if mode == "input" {
        // Stage the Input Engine: a fast burst inside one tick
        // fills the governed buffer (intent-preview arrows on
        // the board), and the presses past capacity flash their
        // rejection instead of vanishing.
        game.state = GameState::Playing;
        for dir in [
            Direction::Left,
            Direction::Down,
            Direction::Right,
            Direction::Up,
            Direction::Left,
            Direction::Down,
        ] {
            game.handle_input(dir, 1);
        }
        eprintln!(
            "input frame: pressed={} accepted={} rejected_full={} queue={:?} hud={:?}",
            game.input.pressed,
            game.input.accepted,
            game.input.rejected_full,
            game.snake.direction_queue,
            game.input
                .hud_label(&game.snake.direction_queue, game.sim_tick),
        );
    }
    if mode == "shadow" {
        // Stage the Shadow Engine at dusk: a wall column throws a
        // long shadow east, umbra view on so the dark side reads
        // as density glyphs, shade meter part-filled.
        game.state = GameState::Playing;
        for y in 4..16 {
            game.arena.walls.insert(snake_game::snake::Point { x: 24, y });
        }
        for x in 8..18 {
            game.arena.walls.insert(snake_game::snake::Point { x, y: 15 });
        }
        game.shadow.cycle_tick = 1250;
        game.shadow.view = true;
        game.shadow.shade_meter = 64;
        game.update();
        eprintln!(
            "shadow frame: phase={} toward={:?} shadow_len={} coverage={}% deep_cells={} head_sun={} hud={:?}",
            game.shadow.sun().phase.name(),
            game.shadow.sun().toward,
            game.shadow.sun().shadow_length,
            game.shadow.coverage_percent(),
            game.shadow.deep_cells,
            game.shadow.head_sun,
            game.shadow.hud_label(),
        );
    }
    if mode == "serpent" {
        // Stage the Serpent Engine: the S-curve body coiled
        // Alert — heavy-line joins, solid head, tongue out,
        // tail rattling — where it used to be one repeated
        // skin glyph behind a chevron.
        game.state = GameState::Playing;
        let signals = snake_game::game::SerpentSignals {
            danger_severity: 4,
            danger_score: 1.0,
            ..snake_game::game::SerpentSignals::default()
        };
        for _ in 0..30 {
            game.serpent.tick(&signals, false);
        }
        game.serpent.tongue_out_left = 3;
        let body: String = (1..game.snake.body.len())
            .map(|i| game.serpent.body_glyph(&game.snake.body, i))
            .collect();
        eprintln!(
            "serpent frame: posture={} head={} tongue_out={} rattling={} flicks={} body={body} hud={:?}",
            game.serpent.posture.name(),
            game.serpent.posture.head_glyph(game.snake.direction),
            game.serpent.tongue_out(),
            game.serpent.rattling,
            game.serpent.flicks,
            game.serpent.hud_label(),
        );
    }
    if mode == "chronicle" {
        // Stage a finished seed-1-shaped run and finalize its
        // chronicle: front page in the printed terminal frame,
        // ink-bar panel in the PPM.
        use snake_game::game::ChronicleSignals;
        game.state = GameState::Playing;
        let base = ChronicleSignals {
            length: 5,
            lives: 3,
            ..ChronicleSignals::default()
        };
        for stage in [
            ChronicleSignals { tick: 0, ..base },
            ChronicleSignals {
                tick: 90,
                score: 320,
                food: 4,
                best_chain: 7,
                length: 9,
                ..base
            },
            ChronicleSignals {
                tick: 240,
                score: 980,
                food: 8,
                best_chain: 13,
                length: 13,
                danger_severity: 4,
                grazes: 6,
                graze_streak: 6,
                golden: 3,
                enclosures: 12,
                territory_peak_permille: 640,
                ..base
            },
            ChronicleSignals {
                tick: 330,
                score: 1_150,
                food: 9,
                best_chain: 13,
                length: 8,
                deaths: 1,
                lives: 2,
                hearts: 1,
                ..base
            },
            ChronicleSignals {
                tick: 520,
                score: 1_540,
                food: 11,
                best_chain: 15,
                length: 11,
                deaths: 2,
                lives: 1,
                contracts_done: 3,
                trailblazers: 9,
                hunt_caught: 2,
                shadow_feasts: 4,
                umbral_entries: 1,
                climaxes: 2,
                rattles: 3,
                ..base
            },
        ] {
            game.chronicle.observe(&stage);
        }
        game.score = 1_720;
        game.food_eaten_session = 12;
        game.director.deaths = 3;
        game.director.longest_food_gap = 230;
        game.director.combo.best_chain = 15;
        game.sim_tick = 679;
        game.lives = 0;
        game.death_message = "You Died!".to_string();
        game.state = GameState::GameOver;
        game.update_chronicle();
        eprintln!(
            "chronicle frame: headline={:?} beats={} pages={} next={:?}",
            game.chronicle.headline,
            game.chronicle.beats.len(),
            game.chronicle.page_count(
                &game.chronicle_detail_lines(),
                snake_game::game::PAGE_WIDTH
            ),
            game.chronicle
                .next_objective
                .as_ref()
                .map(snake_game::game::ChronicleObjective::label),
        );
        for line in game.chronicle_page_lines() {
            eprintln!("chronicle front | {line}");
        }
    }
if mode == "scent" {
        // Stage the Scent Engine: a stocked board run for a few
        // dozen ticks so every plume diffuses — food east, a
        // fawn north, poison south-west, golden forage, and the
        // snake's own trail laid behind the S-curve body.
        game.state = GameState::Playing;
        game.poison_food = Some((Point { x: 12, y: 16 }, 600));
        game.hunt.prey = vec![
            snake_game::game::Prey::new(
                Point { x: 30, y: 3 },
                snake_game::game::PreySpecies::Fawn,
            ),
            snake_game::game::Prey::new(
                Point { x: 8, y: 15 },
                snake_game::game::PreySpecies::Hare,
            ),
        ];
        game.hunt.seeded = true;
        game.forage.patches = vec![snake_game::game::ForagePatch {
            point: Point { x: 34, y: 14 },
            species: snake_game::game::ForageSpecies::Pepper,
            age_ticks: 300,
        }];
        game.forage.seeded = true;
        for _ in 0..90 {
            // Hold the staged body still: tick only the field,
            // through the real game-layer emitter collection.
            game.update_scent(0, 0, 0);
        }
        eprintln!(
            "scent frame: sample={} dir={:?} str={} own={} coverage={}% peak={} scented={} hud={:?}",
            game.scent.sample.channel.name(),
            game.scent.sample.direction,
            game.scent.sample.strength,
            game.scent.sample.own_strength,
            game.scent.coverage_percent(),
            game.scent.peak_strength,
            game.scent.scented_cells,
            game.scent.hud_label(),
        );
    }
    if mode == "terrain" {
        // Stage the Terrain Engine: seed 42's landscape with the
        // heightmap wash on, scent overlay off so the land itself
        // is the picture, and the head walked onto the highest
        // summit so its marker and HUD read true.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.terrain.reset(42, game.width, game.height);
        let mut summit = Point { x: 20, y: 10 };
        let mut best = 0u8;
        for y in 1..game.height.saturating_sub(1) {
            for x in 1..game.width.saturating_sub(1) {
                let point = Point { x, y };
                if game.terrain.is_summit(point)
                    && game.terrain.level_at(point) > best
                {
                    best = game.terrain.level_at(point);
                    summit = point;
                }
            }
        }
        game.terrain.on_head(summit, false);
        eprintln!(
            "terrain frame: relief={:?} mean={:.2} summits={} summit={:?} lvl={} hud={:?}",
            game.terrain.relief(),
            game.terrain.mean_level(),
            game.terrain.summit_count(),
            summit,
            best,
            game.terrain.hud_label(),
        );
    }
    if mode == "water" {
        // Stage the Water Engine: seed 42's drainage over its
        // landscape, scent overlay off so the rivers are the
        // picture, head walked to the highest spring so its
        // marker and HUD read true.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        let spring = game
            .water
            .springs
            .iter()
            .max_by_key(|spring| game.terrain.level_at(**spring))
            .copied()
            .unwrap_or(Point { x: 20, y: 10 });
        game.water
            .on_head(spring, false, snake_game::game::Weather::Clear);
        eprintln!(
            "water frame: coverage={}% wet={} deepest={} springs={} spring={:?} depth={} hud={:?}",
            game.water.coverage_percent(),
            game.water.wet_cells(),
            game.water.deepest(),
            game.water.springs.len(),
            spring,
            game.water.depth_at(spring),
            game.water.hud_label(),
        );
    }
    if mode == "flora" {
        // Stage the Flora Engine: seed 42's meadow over its
        // landscape and drainage, scent overlay off so the
        // vegetation is the picture, head settled into the
        // densest cover so concealment and HUD read true.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        let thicket = game
            .flora
            .densest_cell()
            .unwrap_or(Point { x: 20, y: 10 });
        for _ in 0..6 {
            game.flora.on_head(
                thicket,
                false,
                false,
                snake_game::game::Weather::Clear,
            );
        }
        eprintln!(
            "flora frame: coverage={}% cover={}% vegetated={} cover_cells={} thicket={:?} density={} kind={} concealed={} hud={:?}",
            game.flora.coverage_percent(),
            game.flora.cover_percent(),
            game.flora.vegetated_cells(),
            game.flora.cover_cells(),
            thicket,
            game.flora.density_at(thicket),
            game.flora.kind_at(thicket).name(),
            game.flora.concealed,
            game.flora.hud_label(),
        );
    }
    if mode == "wind" {
        // Stage the Wind Engine: seed 42's landscape and
        // meadow under a Gale, scent overlay off so the
        // streaks are the picture, head on the windiest cell
        // riding east so HUD and alignment read true.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.wind.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.flora.density,
        );
        let levels = game.terrain.levels.clone();
        let density = game.flora.density.clone();
        game.wind.shape(
            snake_game::game::Front::Gale,
            2,
            snake_game::snake::Direction::Right,
            &levels,
            &density,
        );
        let gusty = game
            .wind
            .windiest_cell()
            .unwrap_or(Point { x: 20, y: 10 });
        for _ in 0..6 {
            game.wind.on_head(
                gusty,
                snake_game::snake::Direction::Right,
                false,
            );
        }
        eprintln!(
            "wind frame: compass={} base={} shelter={}% exposed={} mean_air={}.{} windiest={:?} speed={} align={} hud={:?}",
            game.wind.compass,
            game.wind.base_speed,
            game.wind.shelter_percent(),
            game.wind.exposed_cells(),
            game.wind.mean_speed_x10() / 10,
            game.wind.mean_speed_x10() % 10,
            gusty,
            game.wind.speed_at(gusty),
            game.wind.head_alignment,
            game.wind.hud_label(),
        );
    }
    if mode == "thermal" {
        // Stage the Thermal Engine: seed 42's landscape under
        // a summer Heatwave, scent and flora washes off so
        // the heat map is the picture, body overheating.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.flora.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.thermal.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.flora.density,
            &game.water.depth,
        );
        let levels = game.terrain.levels.clone();
        let density = game.flora.density.clone();
        let depth = game.water.depth.clone();
        game.thermal.shape(
            snake_game::game::Season::Summer,
            snake_game::game::Front::Heatwave,
            2,
            &levels,
            &density,
            &depth,
            false,
            &[],
            &[],
        );
        game.thermal.body_milli = 39_500;
        game.thermal.zone =
            snake_game::game::ThermalZone::Overheating;
        game.thermal.warm_streak = 0;
        eprintln!(
            "thermal frame: warm_board={}% mean_ambient={} warmest={:?} coldest={:?} body={} zone={} hud={:?}",
            game.thermal.warm_percent(),
            game.thermal.mean_ambient_milli() / 1000,
            game.thermal.warmest_cell(),
            game.thermal.coldest_cell(),
            game.thermal.body_degrees(),
            game.thermal.zone.name(),
            game.thermal.hud_label(),
        );
    }
    if mode == "echo" {
        // Stage the Echo Engine: seed 42's landscape, scent
        // and flora washes off so the noise rings are the
        // picture, head sprinting through brush on a clear
        // day so the rings carry.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.flora.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.echo.reset(42, game.width, game.height);
        let density = game.flora.density.clone();
        let depth = game.water.depth.clone();
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let calm = vec![0i8; cells];
        game.echo.shape(
            snake_game::game::Front::Clear,
            1,
            &density,
            &depth,
            &calm,
            &calm,
        );
        let head = game.snake.head();
        game.echo.on_tick(
            head,
            true,
            true,
            6,
            0,
            false,
            0,
            game.snake.body.len(),
            false,
            0,
        );
        eprintln!(
            "echo frame: effective={} zone={} heard={} head={:?} hud={:?}",
            game.echo.effective,
            game.echo.zone.name(),
            game.echo.audible_radius(),
            head,
            game.echo.hud_label(),
        );
    }
    if mode == "decay" {
        // Stage the Decay Engine: seed 42's landscape and
        // leaf litter, scent/flora washes off so the ground
        // is the picture, then a season of warm rain rots
        // staged carcasses into ripe carrion and humus.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.flora.view = false;
        game.echo.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.decay.reset(42, game.width, game.height);
        let density = game.flora.density.clone();
        let depth = game.water.depth.clone();
        let moisture = game.flora.moisture.clone();
        game.decay.ensure(
            42,
            game.width,
            game.height,
            &density,
            &depth,
            &moisture,
        );
        for (x, y) in [(10, 6), (20, 10), (30, 14), (14, 15)] {
            game.decay
                .deposit(snake_game::snake::Point { x, y }, 44);
        }
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let ambient = vec![26_000i32; cells];
        let head = game.snake.head();
        for _ in 0..160 {
            game.decay.on_tick(
                head,
                snake_game::game::Front::Rain,
                2,
                &ambient,
                &density,
                &depth,
                false,
            );
        }
        eprintln!(
            "decay frame: remains={} rich={} ripe={} mean_fert_x10={} hud={:?}",
            game.decay.total_remains(),
            game.decay.rich_cells(),
            game.decay.ripe_cells(),
            game.decay.mean_fertility_x10(),
            game.decay.hud_label(),
        );
    }
    if mode == "fire" {
        // Stage the Fire Engine: seed 42's landscape, a
        // heatwave burn lit in the brush with an east wind
        // so flame, smoke drift, and scar are the picture.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.fire.reset(42, game.width, game.height);
        game.fire.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        // Dry the board out so the staged burn reads.
        let mut density = vec![9u8; cells];
        let moisture = vec![0u8; cells];
        let depth = game.water.depth.clone();
        let ambient = vec![36_000i32; cells];
        let vx = vec![6i8; cells];
        let vy = vec![0i8; cells];
        game.fire.ignite(
            snake_game::snake::Point { x: 8, y: 10 },
            7,
        );
        let head = game.snake.head();
        for _ in 0..160 {
            game.fire.on_tick(
                head,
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
            );
            for point in
                std::mem::take(&mut game.fire.burned_cells)
            {
                let idx = usize::from(point.y)
                    * usize::from(game.width)
                    + usize::from(point.x);
                density[idx] = density[idx].saturating_sub(1);
            }
        }
        eprintln!(
            "fire frame: flames={} smoke_cells={} scar={} burned={} peak={} hud={:?}",
            game.fire.burning_cells(),
            game.fire.smoke_cells(),
            game.fire.scar_cells(),
            game.fire.cells_burned,
            game.fire.peak_flames,
            game.fire.hud_label(),
        );
    }
    if mode == "mycelium" {
        // Stage the Mycelium Engine: seed 42's landscape
        // under rain so founder colonies fruit into a
        // flush and the web wash is the picture.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.decay.reset(42, game.width, game.height);
        game.mycelium.reset(42, game.width, game.height);
        game.mycelium.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        // The real landscape: flora density/moisture and
        // decay fertility decide where the web can live.
        let _ = cells;
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let fertility = game.decay.fertility.clone();
        let depth = game.water.depth.clone();
        let flame = vec![0u8; cells];
        let scar = vec![0u16; cells];
        let head = game.snake.head();
        for _ in 0..960 {
            game.mycelium.on_tick(
                head,
                snake_game::game::Front::Rain,
                1,
                &density,
                &moisture,
                &fertility,
                &depth,
                &flame,
                &scar,
            );
        }
        eprintln!(
            "mycelium frame: colonies={} web={} mature={} coverage={}% caps={} peak_caps={} hud={:?}",
            game.mycelium.colonies_seeded,
            game.mycelium.web_cells(),
            game.mycelium.mature_cells(),
            game.mycelium.coverage_percent(),
            game.mycelium.fruiting_cells(),
            game.mycelium.peak_fruiting,
            game.mycelium.hud_label(),
        );
    }
    if mode == "pollinator" {
        // Stage the Pollinator Engine: seed 42's real
        // flora under a Bloom front so hives, bees,
        // bloom, and fruit are the picture.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.pollinator.reset(42, game.width, game.height);
        game.pollinator.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let density = game.flora.density.clone();
        let kind = game.flora.kind.clone();
        let moisture = game.flora.moisture.clone();
        let depth = game.water.depth.clone();
        let flame = vec![0u8; cells];
        let smoke = vec![0u8; cells];
        let wind_vx = vec![0i8; cells];
        let wind_vy = vec![0i8; cells];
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
        let head = game.snake.head();
        for _ in 0..1500 {
            game.pollinator.on_tick(
                head,
                snake_game::game::Front::Bloom,
                1,
                &fields,
            );
        }
        eprintln!(
            "pollinator frame: hives={} bees={} bloom={} peak_bloom={} visits={} pollinated={} fruit={} honey={} hud={:?}",
            game.pollinator.hive_count(),
            game.pollinator.bees.len(),
            game.pollinator.bloom_cells(),
            game.pollinator.peak_bloom_cells,
            game.pollinator.flower_visits,
            game.pollinator.pollinated,
            game.pollinator.fruit_cells(),
            game.pollinator.honey_total(),
            game.pollinator.hud_label(),
        );
    }
    if mode == "aviary" {
        // Stage the Aviary Engine: seed 42's real
        // flora, pollinator fruit standing, and the
        // flock mid-forage over it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.pollinator.reset(42, game.width, game.height);
        game.pollinator.ensure(42, game.width, game.height);
        game.aviary.reset(42, game.width, game.height);
        game.aviary.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let density = game.flora.density.clone();
        let kind = game.flora.kind.clone();
        let moisture = game.flora.moisture.clone();
        let depth = game.water.depth.clone();
        let flame = vec![0u8; cells];
        let smoke = vec![0u8; cells];
        let wind_vx = vec![0i8; cells];
        let wind_vy = vec![0i8; cells];
        let pollen = snake_game::game::PollenFields {
            density: &density,
            kind: &kind,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            smoke: &smoke,
            wind_vx: &wind_vx,
            wind_vy: &wind_vy,
        };
        let head = game.snake.head();
        for _ in 0..1500 {
            game.pollinator.on_tick(
                head,
                snake_game::game::Front::Bloom,
                1,
                &pollen,
            );
        }
        let fruit = game.pollinator.fruit.clone();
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
        for _ in 0..2400 {
            game.aviary.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Day,
                snake_game::game::Front::Clear,
                None,
                &fields,
            );
        }
        eprintln!(
            "aviary frame: roosts={} flock={} flying={} meals={} fruit_eaten={} seeds_dropped={} state={} hud={:?}",
            game.aviary.roost_count(),
            game.aviary.birds.len(),
            game.aviary.flying_count(),
            game.aviary.meals,
            game.aviary.fruit_eaten,
            game.aviary.seeds_dropped,
            game.aviary.flock_state(),
            game.aviary.hud_label(),
        );
    }
    if mode == "burrow" {
        // Stage the Burrow Engine: seed 42's real
        // flora and drainage, tenants mid-dig under
        // it, rain bringing the worm feast up.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.burrow.reset(42, game.width, game.height);
        game.burrow.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let density = game.flora.density.clone();
        let kind = game.flora.kind.clone();
        let moisture = game.flora.moisture.clone();
        let depth = game.water.depth.clone();
        let flame = vec![0u8; cells];
        let fertility = vec![5u8; cells];
        let hyphae = vec![4u8; cells];
        let level = game.terrain.levels.clone();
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
        let head = game.snake.head();
        for _ in 0..3000 {
            game.burrow.on_tick(
                head,
                false,
                false,
                snake_game::game::SunPhase::Dusk,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        for _ in 0..30 {
            game.burrow.on_tick(
                head,
                false,
                false,
                snake_game::game::SunPhase::Day,
                snake_game::game::Front::Rain,
                &fields,
            );
        }
        eprintln!(
            "burrow frame: systems={} moles={} tunnels={} dug={} mounds={} mole_meals={} fled={} surface_worms={} state={} pos={:?} hud={:?}",
            game.burrow.system_count(),
            game.burrow.moles.len(),
            game.burrow.tunnel_cells(),
            game.burrow.tunnels_dug,
            game.burrow.mounds_raised,
            game.burrow.mole_meals,
            game.burrow.fled,
            game.burrow.surface_worms,
            game.burrow.colony_state(),
            game.burrow
                .moles
                .iter()
                .map(|mole| (mole.pos, mole.home, mole.state))
                .collect::<Vec<_>>(),
            game.burrow.hud_label(),
        );
    }
    if mode == "dew" {
        // Stage the Dew Engine: seed 42's real flora
        // and drainage, a night of condensation over
        // it, dawn holding the beads and fog.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.wind.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels.clone(),
            &game.flora.density.clone(),
        );
        game.dew.reset(42, game.width, game.height);
        game.dew.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let depth = game.water.depth.clone();
        let flame = vec![0u8; cells];
        let shelter = game.wind.shelter.clone();
        let level = game.terrain.levels.clone();
        let ambient = vec![9_000i32; cells];
        let fields = snake_game::game::DewFields {
            density: &density,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            level: &level,
            ambient_milli: &ambient,
        };
        let head = game.snake.head();
        for _ in 0..800 {
            game.dew.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        for _ in 0..120 {
            game.dew.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dawn,
                snake_game::game::Front::Fog,
                &fields,
            );
        }
        eprintln!(
            "dew frame: heavy={} peak={} frost={} fog={} pearls_ready={} dewfalls={} fog_banks={} state={} hud={:?}",
            game.dew.heavy_cells,
            game.dew.peak_heavy,
            game.dew.frost_cells,
            game.dew.fog_cells,
            game.dew.pearls_ready,
            game.dew.dewfalls,
            game.dew.fog_banks,
            game.dew.morning_state(),
            game.dew.hud_label(),
        );
    }
    if mode == "firefly" {
        // Stage the Firefly Engine: seed 42's real
        // flora and drainage under a warm dusk, the
        // display risen and flashing over it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.wind.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels.clone(),
            &game.flora.density.clone(),
        );
        game.firefly.reset(42, game.width, game.height);
        game.firefly.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let depth = game.water.depth.clone();
        let flame = vec![0u8; cells];
        let shelter = game.wind.shelter.clone();
        let dew = vec![6u8; cells];
        let fog = vec![0u8; cells];
        let ambient = vec![16_000i32; cells];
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
        let head = game.snake.head();
        for _ in 0..900 {
            game.firefly.on_tick(
                head,
                false,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                None,
                &fields,
            );
        }
        eprintln!(
            "firefly frame: flying={} peak={} flashing={} sync={}% glow_cells={} habitat={} emergences={} synchronies={} state={} hud={:?}",
            game.firefly.flying,
            game.firefly.peak_flying,
            game.firefly.flashing,
            game.firefly.synchrony_permille / 10,
            game.firefly.glow_cells,
            game.firefly.habitat_cells,
            game.firefly.emergences,
            game.firefly.synchronies,
            game.firefly.display_state(),
            game.firefly.hud_label(),
        );
    }
    if mode == "tide" {
        // Stage the Tide Engine: seed 42's real
        // drainage and terrain at spring high water,
        // the low shore flooded under a full moon.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.tide.reset(42, game.width, game.height);
        game.tide.ensure(42, game.width, game.height);
        // Full moon (clock 2400) plus a quarter tide
        // cycle lands on spring high water.
        game.tide.set_clock(2_400);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let ground = game.terrain.levels.clone();
        let moisture = game.flora.moisture.clone();
        let density = game.flora.density.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::TideFields {
            depth: &depth,
            ground: &ground,
            moisture: &moisture,
            density: &density,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..300 {
            game.tide.on_tick(
                head,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        eprintln!(
            "tide frame: moon={} level={} flooded={} peak_flooded={} mudflat={} high={} spring={} state={} hud={:?}",
            game.tide.moon.name(),
            game.tide.level_milli,
            game.tide.flooded_cells,
            game.tide.peak_flooded,
            game.tide.mudflat_cells,
            game.tide.high_waters,
            game.tide.spring_tides,
            game.tide.display_state(),
            game.tide.hud_label(),
        );
    }
    if mode == "butterfly" {
        // Stage the Butterfly Engine: seed 42's real
        // flora and bloom on a clear day, founders of
        // every stage on the wing and in the leaves.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.pollinator.reset(42, game.width, game.height);
        game.butterfly.reset(42, game.width, game.height);
        game.butterfly.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        // Seed 42's bloom is young; stage a flowering
        // meadow over its real flora so the adults
        // have somewhere to nectar.
        let bloom: Vec<u8> = density
            .iter()
            .map(|&d| if d >= 3 { 8 } else { 1 })
            .collect();
        let depth = game.water.depth.clone();
        let flame = vec![0u8; cells];
        let shelter = vec![6u8; cells];
        let vx = vec![0i8; cells];
        let vy = vec![0i8; cells];
        let fields = snake_game::game::ButterflyFields {
            density: &density,
            moisture: &moisture,
            bloom: &bloom,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            vx: &vx,
            vy: &vy,
        };
        let head = game.snake.head();
        for _ in 0..600 {
            game.butterfly.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Day,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        eprintln!(
            "butterfly frame: state={} adults={} flying={} nectaring={} chrysalis={} caterpillar={} egg={} nectar_stops={} dust_cells={} kaleidoscopes={} habitat={} hud={:?}",
            game.butterfly.display_state(),
            game.butterfly.adults,
            game.butterfly.flying,
            game.butterfly.nectaring,
            game.butterfly.chrysalises,
            game.butterfly.caterpillars,
            game.butterfly.eggs,
            game.butterfly.nectar_stops,
            game.butterfly.dust_cells,
            game.butterfly.kaleidoscopes,
            game.butterfly.habitat_cells,
            game.butterfly.hud_label(),
        );
    }
    if mode == "frog" {
        // Stage the Frog Engine: seed 42's real water
        // and flora on a rainy night, founders of
        // every stage at the shore, chorus singing.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.pollinator.reset(42, game.width, game.height);
        game.frog.reset(42, game.width, game.height);
        game.frog.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let bloom: Vec<u8> = density
            .iter()
            .map(|&d| if d >= 3 { 8 } else { 1 })
            .collect();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::FrogFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            bloom: &bloom,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..900 {
            game.frog.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Rain,
                &fields,
            );
        }
        eprintln!(
            "frog frame: state={} adults={} calling={} hidden={} froglet={} tadpole={} spawn={} calls={} answers={} choruses={} ripple_cells={} habitat={} hud={:?}",
            game.frog.display_state(),
            game.frog.adults,
            game.frog.calling,
            game.frog.hidden,
            game.frog.froglets,
            game.frog.tadpoles,
            game.frog.spawn,
            game.frog.calls,
            game.frog.answers,
            game.frog.choruses,
            game.frog.ripple_cells,
            game.frog.habitat_cells,
            game.frog.hud_label(),
        );
    }
    if mode == "dragonfly" {
        // Stage the Dragonfly Engine: seed 42's real water
        // and flora on a warm day, founders of every
        // stage at the patrol ground, squadron aloft.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.pollinator.reset(42, game.width, game.height);
        game.dragonfly.reset(42, game.width, game.height);
        game.dragonfly.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let bloom: Vec<u8> = density
            .iter()
            .map(|&d| if d >= 3 { 8 } else { 1 })
            .collect();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::DragonflyFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            bloom: &bloom,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..900 {
            game.dragonfly.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Day,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        eprintln!(
            "dragonfly frame: state={} adults={} hawking={} perched={} emergent={} nymph={} egg={} flights={} joins={} squadrons={} wake_cells={} habitat={} hud={:?}",
            game.dragonfly.display_state(),
            game.dragonfly.adults,
            game.dragonfly.hawking,
            game.dragonfly.perched,
            game.dragonfly.emergents,
            game.dragonfly.nymphs,
            game.dragonfly.eggs,
            game.dragonfly.flights,
            game.dragonfly.joins,
            game.dragonfly.squadrons,
            game.dragonfly.wake_cells,
            game.dragonfly.habitat_cells,
            game.dragonfly.hud_label(),
        );
    }
    if mode == "snail" {
        // Stage the Snail Engine: seed 42's real
        // flora on a rainy night, founders of every
        // stage on the grazing ground, procession
        // out and silver trails behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.snail.reset(42, game.width, game.height);
        game.snail.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::SnailFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..900 {
            game.snail.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Rain,
                &fields,
            );
        }
        eprintln!(
            "snail frame: state={} adults={} grazing={} sealed={} juvenile={} hatchling={} egg={} grazes={} steps={} processions={} trail_cells={} habitat={} hud={:?}",
            game.snail.display_state(),
            game.snail.adults,
            game.snail.grazing,
            game.snail.sealed_count,
            game.snail.juveniles,
            game.snail.hatchlings,
            game.snail.eggs,
            game.snail.grazes,
            game.snail.steps,
            game.snail.processions,
            game.snail.trail_cells,
            game.snail.habitat_cells,
            game.snail.hud_label(),
        );
    }
    if mode == "hedgehog" {
        // Stage the Hedgehog Engine: seed 42's real
        // flora on a leaf-fall night, founders of
        // every stage in the leaf litter, snuffle
        // out and rustles behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.hedgehog.reset(42, game.width, game.height);
        game.hedgehog.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let worm = game.mole.worm_field.clone();
        let fields = snake_game::game::HedgehogFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
            worm: &worm,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.hedgehog.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Season::Autumn,
                snake_game::game::Front::LeafFall,
                &[],
                &fields,
            );
        }
        eprintln!(
            "hedgehog frame: state={} adults={} foraging={} curled={} juvenile={} hoglet={} nest={} forages={} steps={} snuffles={} rustle_cells={} habitat={} resident={} nest_site=({},{}) grounds={} fat={} catches={} anointings={} rank={} hud={:?}",
            game.hedgehog.display_state(),
            game.hedgehog.adults,
            game.hedgehog.foraging,
            game.hedgehog.curled_count,
            game.hedgehog.juveniles,
            game.hedgehog.hoglets,
            game.hedgehog.nests,
            game.hedgehog.forages,
            game.hedgehog.steps,
            game.hedgehog.snuffles,
            game.hedgehog.rustle_cells,
            game.hedgehog.habitat_cells,
            game.hedgehog.resident_state.tag(),
            game.hedgehog.nest_site.x,
            game.hedgehog.nest_site.y,
            game.hedgehog.grounds.len(),
            game.hedgehog.fat,
            game.hedgehog.resident_catches,
            game.hedgehog.anointings,
            game.hedgehog.rank(),
            game.hedgehog.hud_label(),
        );
    }
if mode == "raccoon" {
        // Stage the Raccoon Engine: seed 42's real
        // flora and water on a leaf-fall night,
        // founders of every stage in the shore flora,
        // gaze out, washing at the water's edge and
        // muddy paw prints behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.raccoon.reset(42, game.width, game.height);
        game.raccoon.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::RaccoonFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.raccoon.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::LeafFall,
                &fields,
                None,
            );
        }
        eprintln!(
            "raccoon frame: state={} adults={} out={} washing={} raiding={} juvenile={} kit={} den={} forages={} steps={} gazes={} washes={} paw_cells={} habitat={} peak_washing={} rank={} hud={:?}",
            game.raccoon.display_state(),
            game.raccoon.adults,
            game.raccoon.foraging,
            game.raccoon.washing_count,
            game.raccoon.carrying_count,
            game.raccoon.juveniles,
            game.raccoon.kits,
            game.raccoon.dens,
            game.raccoon.forages,
            game.raccoon.steps,
            game.raccoon.gazes,
            game.raccoon.washes,
            game.raccoon.paw_cells,
            game.raccoon.habitat_cells,
            game.raccoon.peak_washing,
            game.raccoon.rank(),
            game.raccoon.hud_label(),
        );
    }
    if mode == "skunk" {
        // Stage the Skunk Engine: seed 42's real
        // flora and water on a leaf-fall dusk,
        // founders of every stage in the meadow
        // flora, surfeit out, digging grubs and
        // tracks behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.opossum.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.platypus.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.skunk.reset(42, game.width, game.height);
        game.skunk.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::SkunkFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.skunk.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dusk,
                snake_game::game::Front::LeafFall,
                &fields,
            );
        }
        eprintln!(
            "skunk frame: state={} adults={} out={} digging={} stamped={} juvenile={} kit={} den={} forages={} steps={} surfeits={} digs={} track_cells={} habitat={} peak_digging={} rank={} hud={:?}",
            game.skunk.display_state(),
            game.skunk.adults,
            game.skunk.foraging,
            game.skunk.digging_count,
            game.skunk.stamped_count,
            game.skunk.juveniles,
            game.skunk.kits,
            game.skunk.dens,
            game.skunk.forages,
            game.skunk.steps,
            game.skunk.surfeits,
            game.skunk.digs,
            game.skunk.track_cells,
            game.skunk.habitat_cells,
            game.skunk.peak_digging,
            game.skunk.rank(),
            game.skunk.hud_label(),
        );
    }
    if mode == "opossum" {
        // Stage the Opossum Engine: seed 42's real
        // flora and water on a leaf-fall night,
        // founders of every stage in the thicket
        // flora, passel out, snuffling fallen fruit
        // and tail-drag tracks behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.opossum.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.platypus.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.opossum.reset(42, game.width, game.height);
        game.opossum.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::OpossumFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.opossum.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::LeafFall,
                &fields,
            );
        }
        eprintln!(
            "opossum frame: state={} adults={} out={} playing_dead={} hanging={} snuffling={} juvenile={} joey={} den={} forages={} steps={} passels={} snuffles={} hangs={} track_cells={} habitat={} peak_hanging={} rank={} hud={:?}",
            game.opossum.display_state(),
            game.opossum.adults,
            game.opossum.foraging,
            game.opossum.feigning_count,
            game.opossum.hanging_count,
            game.opossum.snuffling_count,
            game.opossum.juveniles,
            game.opossum.joeys,
            game.opossum.dens,
            game.opossum.forages,
            game.opossum.steps,
            game.opossum.passels,
            game.opossum.snuffles,
            game.opossum.hangs,
            game.opossum.track_cells,
            game.opossum.habitat_cells,
            game.opossum.peak_hanging,
            game.opossum.rank(),
            game.opossum.hud_label(),
        );
    }
    if mode == "porcupine" {
        // Stage the Porcupine Engine: seed 42's real
        // flora and water on a leaf-fall night,
        // founders of every stage in the night-woods
        // flora, prickle out, gnawing bark
        // and track trails behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.platypus.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.platypus.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.porcupine.reset(42, game.width, game.height);
        game.porcupine.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::PorcupineFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.porcupine.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::LeafFall,
                &fields,
            );
        }
        game.porcupine.view = true;
        eprintln!(
            "porcupine frame: state={} adults={} out={} bristled={} gnawing={} juvenile={} porcupette={} den={} forages={} steps={} prickles={} gnaws={} sheds={} track_cells={} habitat={} peak_bristled={} rank={} hud={:?}",
            game.porcupine.display_state(),
            game.porcupine.adults,
            game.porcupine.foraging,
            game.porcupine.bristled_count,
            game.porcupine.gnawing_count,
            game.porcupine.juveniles,
            game.porcupine.porcupettes,
            game.porcupine.dens,
            game.porcupine.forages,
            game.porcupine.steps,
            game.porcupine.prickles,
            game.porcupine.gnaws,
            game.porcupine.sheds,
            game.porcupine.track_cells,
            game.porcupine.habitat_cells,
            game.porcupine.peak_bristled,
            game.porcupine.rank(),
            game.porcupine.hud_label(),
        );
    }
    if mode == "armadillo" {
        // Stage the Armadillo Engine: seed 42's real
        // flora and water on a leaf-fall night,
        // founders of every stage in the night-woods
        // flora, prickle out, gnawing bark
        // and track trails behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.platypus.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.platypus.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.armadillo.reset(42, game.width, game.height);
        game.armadillo.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::ArmadilloFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.armadillo.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::LeafFall,
                &fields,
            );
        }
        game.armadillo.view = true;
        eprintln!(
            "armadillo frame: state={} adults={} out={} rolled={} digging={} juvenile={} pup={} den={} forages={} steps={} rolls={} digs={} rolled_shut={} burrow_cells={} track_cells={} habitat={} peak_rolled={} rank={} hud={:?}",
            game.armadillo.display_state(),
            game.armadillo.adults,
            game.armadillo.foraging,
            game.armadillo.rolled_count,
            game.armadillo.digging_count,
            game.armadillo.juveniles,
            game.armadillo.pups,
            game.armadillo.dens,
            game.armadillo.forages,
            game.armadillo.steps,
            game.armadillo.rolls,
            game.armadillo.digs,
            game.armadillo.rolls_closed,
            game.armadillo.burrow_cells,
            game.armadillo.track_cells,
            game.armadillo.habitat_cells,
            game.armadillo.peak_rolled,
            game.armadillo.rank(),
            game.armadillo.hud_label(),
        );
    }
    if mode == "platypus" {
        // Stage the Platypus Engine: seed 42's real
        // flora and water on a leaf-fall dusk,
        // founders of every stage along the creek,
        // diving and chewing, slides and tracks
        // behind them.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.platypus.view = false;
        game.pangolin.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.platypus.reset(42, game.width, game.height);
        game.platypus.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::PlatypusFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.platypus.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dusk,
                snake_game::game::Front::LeafFall,
                &fields,
            );
        }
        game.platypus.view = true;
        eprintln!(
            "platypus frame: state={} adults={} out={} diving={} chewing={} juvenile={} puggle={} nest={} forages={} steps={} creek={} dives={} chews={} burrowed={} burrow_cells={} track_cells={} habitat={} peak_diving={} rank={} hud={:?}",
            game.platypus.display_state(),
            game.platypus.adults,
            game.platypus.foraging,
            game.platypus.diving_count,
            game.platypus.chewing_count,
            game.platypus.juveniles,
            game.platypus.puggles,
            game.platypus.nests,
            game.platypus.forages,
            game.platypus.steps,
            game.platypus.creek_calls,
            game.platypus.dives,
            game.platypus.chews,
            game.platypus.burrowed,
            game.platypus.burrow_cells,
            game.platypus.track_cells,
            game.platypus.habitat_cells,
            game.platypus.peak_diving,
            game.platypus.rank(),
            game.platypus.hud_label(),
        );
    }
    if mode == "pangolin" {
        // Stage the Pangolin Engine: seed 42's real
        // flora and water on a leaf-fall night,
        // founders of every stage on the night
        // ground, feeding at mounds, tracks and
        // scent-marked burrows behind them.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.pangolin.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.pangolin.reset(42, game.width, game.height);
        game.pangolin.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::PangolinFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.pangolin.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::LeafFall,
                (0, 0),
                &fields,
            );
        }
        game.pangolin.view = true;
        eprintln!(
            "pangolin frame: state={} adults={} out={} feeding={} curled={} juvenile={} pup={} riding={} forages={} steps={} meetings={} feeds={} flicks={} depletions={} mound_cells={} burrow_cells={} track_cells={} habitat={} peak_feeding={} rank={} hud={:?}",
            game.pangolin.display_state(),
            game.pangolin.adults,
            game.pangolin.foraging,
            game.pangolin.feeding_count,
            game.pangolin.curled_count,
            game.pangolin.juveniles,
            game.pangolin.pups,
            game.pangolin.riding_count,
            game.pangolin.forages,
            game.pangolin.steps,
            game.pangolin.meetings,
            game.pangolin.feeds,
            game.pangolin.tongue_flicks,
            game.pangolin.mound_depletions,
            game.pangolin.mound_cells,
            game.pangolin.burrow_cells,
            game.pangolin.track_cells,
            game.pangolin.habitat_cells,
            game.pangolin.peak_feeding,
            game.pangolin.rank(),
            game.pangolin.hud_label(),
        );
    }
    if mode == "chameleon" {
        // Stage the Chameleon Engine: seed 42's
        // real flora and water on a bloom day,
        // founders of every stage in the canopy,
        // matching the leaves, aiming at swarms,
        // perches and shed skins behind them.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.chameleon.reset(42, game.width, game.height);
        game.chameleon.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::ChameleonFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.chameleon.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Day,
                snake_game::game::Front::Bloom,
                &fields,
            );
        }
        game.chameleon.view = true;
        eprintln!(
            "chameleon frame: state={} adults={} out={} aiming={} flushed={} juvenile={} hatchling={} egg={} camo={} strikes={} witnessed={} flushes={} gatherings={} swarm_cells={} perch_cells={} shed_cells={} habitat={} peak_aiming={} rank={} hud={:?}",
            game.chameleon.display_state(),
            game.chameleon.adults,
            game.chameleon.perched,
            game.chameleon.aiming_count,
            game.chameleon.flushed_count,
            game.chameleon.juveniles,
            game.chameleon.hatchlings,
            game.chameleon.eggs,
            game.chameleon.mean_camo,
            game.chameleon.strikes,
            game.chameleon.witnessed_strikes,
            game.chameleon.flushes,
            game.chameleon.gatherings,
            game.chameleon.swarm_cells,
            game.chameleon.perch_cells,
            game.chameleon.shed_cells,
            game.chameleon.habitat_cells,
            game.chameleon.peak_aiming,
            game.chameleon.rank(),
            game.chameleon.hud_label(),
        );
    }
    if mode == "axolotl" {
        // Stage the Axolotl Engine: seed 42's
        // real flora and water on a bloom dusk,
        // founders of every stage in the pond,
        // regrowing, aiming at beds, reedbeds
        // and traces behind them.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.axolotl.reset(42, game.width, game.height);
        game.axolotl.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::AxolotlFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.axolotl.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dusk,
                snake_game::game::Front::Bloom,
                &fields,
            );
        }
        game.axolotl.view = true;
        eprintln!(
            "axolotl frame: state={} adults={} out={} aiming={} startled={} juvenile={} larva={} egg={} regrowth={} gulps={} witnessed={} startles={} gatherings={} bed_cells={} reedbed_cells={} trace_cells={} habitat={} peak_aiming={} rank={} hud={:?}",
            game.axolotl.display_state(),
            game.axolotl.adults,
            game.axolotl.out_count,
            game.axolotl.aiming_count,
            game.axolotl.startled_count,
            game.axolotl.juveniles,
            game.axolotl.larvae,
            game.axolotl.eggs,
            game.axolotl.mean_regrowth,
            game.axolotl.gulps,
            game.axolotl.witnessed_gulps,
            game.axolotl.startles,
            game.axolotl.gatherings,
            game.axolotl.bed_cells,
            game.axolotl.reedbed_cells,
            game.axolotl.trace_cells,
            game.axolotl.habitat_cells,
            game.axolotl.peak_aiming,
            game.axolotl.rank(),
            game.axolotl.hud_label(),
        );
    }
    if mode == "capybara" {
        // Stage the Capybara Engine: seed 42's
        // real flora and water on a bloom dusk,
        // the founding herd clustered on the
        // bank, grazing lawns, soaking springs,
        // birds on calm backs, traces behind.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.capybara.reset(42, game.width, game.height);
        game.capybara.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::CapybaraFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.capybara.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dusk,
                snake_game::game::Front::Bloom,
                &fields,
            );
        }
        game.capybara.view = true;
        eprintln!(
            "capybara frame: state={} adults={} out={} grazing={} soaking={} alarmed={} juvenile={} pup={} cohesion={} birds={} bouts={} witnessed={} alarms={} gatherings={} lawn_cells={} spring_cells={} trace_cells={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.capybara.display_state(),
            game.capybara.adults,
            game.capybara.out_count,
            game.capybara.grazing_count,
            game.capybara.soaking_count,
            game.capybara.alarmed_count,
            game.capybara.juveniles,
            game.capybara.pups,
            game.capybara.cohesion,
            game.capybara.birds,
            game.capybara.bouts,
            game.capybara.witnessed_bouts,
            game.capybara.alarms,
            game.capybara.gatherings,
            game.capybara.lawn_cells,
            game.capybara.spring_cells,
            game.capybara.trace_cells,
            game.capybara.habitat_cells,
            game.capybara.peak_cohesion,
            game.capybara.rank(),
            game.capybara.hud_label(),
        );
    }
    if mode == "meerkat" {
        // Stage the Meerkat Engine: seed 42's
        // real flora and water on a clear dawn,
        // the founding mob sunning and digging
        // under a sentinel on the dry ground,
        // mounds, bolt-holes, diggings behind.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.meerkat.reset(42, game.width, game.height);
        game.meerkat.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::MeerkatFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.meerkat.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dawn,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.meerkat.view = true;
        eprintln!(
            "meerkat frame: state={} adults={} out={} sentinel={}/{} digging={} babysitting={} sunning={} alarmed={} juvenile={} pup={} coverage={} watches={} witnessed={} alarms={} reliefs={} gatherings={} mound_cells={} bolt_hole_cells={} digging_cells={} habitat={} peak_coverage={} rank={} hud={:?}",
            game.meerkat.display_state(),
            game.meerkat.adults,
            game.meerkat.out_count,
            game.meerkat.sentinel_count,
            game.meerkat.sentinel_target,
            game.meerkat.foraging_count,
            game.meerkat.babysitting_count,
            game.meerkat.sunning_count,
            game.meerkat.alarmed_count,
            game.meerkat.juveniles,
            game.meerkat.pups,
            game.meerkat.coverage,
            game.meerkat.watches,
            game.meerkat.witnessed_watches,
            game.meerkat.alarms,
            game.meerkat.reliefs,
            game.meerkat.gatherings,
            game.meerkat.mound_cells,
            game.meerkat.bolt_hole_cells,
            game.meerkat.digging_cells,
            game.meerkat.habitat_cells,
            game.meerkat.peak_coverage,
            game.meerkat.rank(),
            game.meerkat.hud_label(),
        );
    }
    if mode == "kangaroo" {
        // Stage the Kangaroo Engine: seed 42's
        // real flora and water on a clear dusk,
        // the founding mob grazing and boxing
        // on the open ground, joeys in pouches,
        // shade, lawns, hop trails behind.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.kangaroo.reset(42, game.width, game.height);
        game.kangaroo.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::KangarooFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.kangaroo.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dusk,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.kangaroo.view = true;
        eprintln!(
            "kangaroo frame: state={} adults={} out={} grazing={} boxing={} hopping={} resting={} alarmed={} juvenile={} joey={} pouch={} cohesion={} bouts={} witnessed={} thumps={} hops={} crawls={} gatherings={} shade_cells={} grass_cells={} trail_cells={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.kangaroo.display_state(),
            game.kangaroo.adults,
            game.kangaroo.out_count,
            game.kangaroo.grazing_count,
            game.kangaroo.boxing_count,
            game.kangaroo.hopping_count,
            game.kangaroo.resting_count,
            game.kangaroo.alarmed_count,
            game.kangaroo.juveniles,
            game.kangaroo.joeys,
            game.kangaroo.pouch_count,
            game.kangaroo.cohesion,
            game.kangaroo.bouts,
            game.kangaroo.witnessed_bouts,
            game.kangaroo.thumps,
            game.kangaroo.hops,
            game.kangaroo.crawls,
            game.kangaroo.gatherings,
            game.kangaroo.shade_cells,
            game.kangaroo.grass_cells,
            game.kangaroo.trail_cells,
            game.kangaroo.habitat_cells,
            game.kangaroo.peak_cohesion,
            game.kangaroo.rank(),
            game.kangaroo.hud_label(),
        );
    }
    if mode == "wombat" {
        // Stage the Wombat Engine: seed 42's
        // real flora and water on a clear
        // dusk, the founding warren grazing
        // and digging over its burrow
        // network, cube scat on the posts,
        // joeys in backward pouches.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.wombat.reset(42, game.width, game.height);
        game.wombat.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::WombatFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.wombat.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dusk,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.wombat.view = true;
        eprintln!(
            "wombat frame: state={} adults={} out={} grazing={} digging={} marking={} diving={} blocking={} in_burrow={} juvenile={} joey={} pouch={} fresh_marks={} confidence={} cohesion={} markings={} witnessed={} alarms={} rump_blocks={} gatherings={} burrow_cells={} post_cells={} root_cells={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.wombat.display_state(),
            game.wombat.adults,
            game.wombat.out_count,
            game.wombat.grazing_count,
            game.wombat.digging_count,
            game.wombat.marking_count,
            game.wombat.diving_count,
            game.wombat.blocking_count,
            game.wombat.burrow_count,
            game.wombat.juveniles,
            game.wombat.joeys,
            game.wombat.pouch_count,
            game.wombat.fresh_marks,
            game.wombat.confidence,
            game.wombat.cohesion,
            game.wombat.markings,
            game.wombat.witnessed_markings,
            game.wombat.alarms,
            game.wombat.rump_blocks,
            game.wombat.gatherings,
            game.wombat.burrow_cells,
            game.wombat.post_cells,
            game.wombat.root_cells,
            game.wombat.habitat_cells,
            game.wombat.peak_cohesion,
            game.wombat.rank(),
            game.wombat.hud_label(),
        );
    }
    if mode == "echidna" {
        // Stage the Echidna Engine: seed 42's
        // real flora and water on a clear
        // night, the founding shuffle working
        // its ant/termite mounds by
        // electroreception, puggles in pouches.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.wombat.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.echidna.reset(42, game.width, game.height);
        game.echidna.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::EchidnaFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.echidna.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.echidna.view = true;
        eprintln!(
            "echidna frame: state={} adults={} out={} foraging={} tearing={} flicking={} curling={} curled={} uncurling={} shade={} juvenile={} puggle={} pouch={} rich_mounds={} confidence={} cohesion={} tears={} bouts={} witnessed={} flicks={} alarms={} curls={} uncurls={} gatherings={} mound_cells={} cover_cells={} pit_cells={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.echidna.display_state(),
            game.echidna.adults,
            game.echidna.out_count,
            game.echidna.foraging_count,
            game.echidna.tearing_count,
            game.echidna.flicking_count,
            game.echidna.curling_count,
            game.echidna.curled_count,
            game.echidna.uncurling_count,
            game.echidna.shade_count,
            game.echidna.juveniles,
            game.echidna.puggles,
            game.echidna.pouch_count,
            game.echidna.rich_mounds,
            game.echidna.confidence,
            game.echidna.cohesion,
            game.echidna.tears,
            game.echidna.tongue_bouts,
            game.echidna.witnessed_bouts,
            game.echidna.flicks,
            game.echidna.alarms,
            game.echidna.curls,
            game.echidna.uncurls,
            game.echidna.gatherings,
            game.echidna.mound_cells,
            game.echidna.cover_cells,
            game.echidna.pit_cells,
            game.echidna.habitat_cells,
            game.echidna.peak_cohesion,
            game.echidna.rank(),
            game.echidna.hud_label(),
        );
    }
    if mode == "koala" {
        // Stage the Koala Engine: seed 42's
        // real flora and water on a clear
        // dusk, the founding canopy feeding
        // in its favourite gum trees, joeys
        // in pouches.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.wombat.view = false;
        game.echidna.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.koala.reset(42, game.width, game.height);
        game.koala.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::KoalaFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.koala.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dusk,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.koala.view = true;
        eprintln!(
            "koala frame: state={} adults={} out={} foraging={} feeding={} bellowing={} marking={} sleeping={} frozen={} trunk_hugging={} juvenile={} joey={} pouch={} rich_trees={} favourite={} fresh_marks={} toxin={} detox={} confidence={} cohesion={} climbs={} bouts={} witnessed={} bites={} bellows={} marks={} sleeps={} alarms={} freezes={} thaws={} gatherings={} tree_cells={} scent_cells={} litter_cells={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.koala.display_state(),
            game.koala.adults,
            game.koala.out_count,
            game.koala.foraging_count,
            game.koala.feeding_count,
            game.koala.bellowing_count,
            game.koala.marking_count,
            game.koala.sleeping_count,
            game.koala.frozen_count,
            game.koala.trunk_hug_count,
            game.koala.juveniles,
            game.koala.joeys,
            game.koala.pouch_count,
            game.koala.rich_trees,
            game.koala.favourite_trees,
            game.koala.fresh_marks,
            game.koala.mean_toxin,
            game.koala.detox_rate,
            game.koala.confidence,
            game.koala.cohesion,
            game.koala.climbs,
            game.koala.feed_bouts,
            game.koala.witnessed_bouts,
            game.koala.bites,
            game.koala.bellows,
            game.koala.marks,
            game.koala.sleeps,
            game.koala.alarms,
            game.koala.freezes,
            game.koala.thaws,
            game.koala.gatherings,
            game.koala.tree_cells,
            game.koala.scent_cells,
            game.koala.litter_cells,
            game.koala.habitat_cells,
            game.koala.peak_cohesion,
            game.koala.rank(),
            game.koala.hud_label(),
        );
    }
    if mode == "bilby" {
        // Stage the Bilby Engine: seed 42's
        // real flora and water on a clear
        // dusk, the founding warren digging
        // in its home_patch dune patches, joeys
        // in pouches.
        game.state = GameState::Playing;
        game.burrow.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.wombat.view = false;
        game.echidna.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.bilby.reset(42, game.width, game.height);
        game.bilby.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::BilbyFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.bilby.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.bilby.view = true;
        eprintln!(
            "bilby frame: state={} adults={} out={} foraging={} digging={} grunting={} burrow-digging={} underground={} scattered={} ear_flushing={} juvenile={} joey={} pouch={} rich_patches={} home_patch={} open_burrows={} heat={} cooling={} confidence={} cohesion={} descents={} bouts={} witnessed={} pits={} grunts={} burrows_dug={} underground_rests={} alarms={} scatters={} reemergences={} gatherings={} patch_cells={} burrow_cells={} pit_cells={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.bilby.display_state(),
            game.bilby.adults,
            game.bilby.out_count,
            game.bilby.foraging_count,
            game.bilby.digging_count,
            game.bilby.grunting_count,
            game.bilby.burrow_digging_count,
            game.bilby.underground_count,
            game.bilby.scattered_count,
            game.bilby.ear_flush_count,
            game.bilby.juveniles,
            game.bilby.joeys,
            game.bilby.pouch_count,
            game.bilby.rich_patches,
            game.bilby.home_patches,
            game.bilby.open_burrows,
            game.bilby.mean_heat,
            game.bilby.cooling_rate,
            game.bilby.confidence,
            game.bilby.cohesion,
            game.bilby.descents,
            game.bilby.dig_bouts,
            game.bilby.witnessed_bouts,
            game.bilby.pits_dug,
            game.bilby.grunts,
            game.bilby.burrows_dug,
            game.bilby.underground_rests,
            game.bilby.alarms,
            game.bilby.scatters,
            game.bilby.reemergences,
            game.bilby.gatherings,
            game.bilby.patch_cells,
            game.bilby.burrow_cells,
            game.bilby.pit_cells,
            game.bilby.habitat_cells,
            game.bilby.peak_cohesion,
            game.bilby.rank(),
            game.bilby.hud_label(),
        );
    }
    if mode == "quokka" {
        // Stage the Quokka Engine: seed 42's
        // real flora and water on a clear
        // dusk, the founding colony browsing
        // in its home island shrubs, joeys
        // in pouches.
        game.state = GameState::Playing;
        game.burrow.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.wombat.view = false;
        game.echidna.view = false;
        game.koala.view = false;
        game.bilby.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.quokka.reset(42, game.width, game.height);
        game.quokka.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::QuokkaFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.quokka.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dusk,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.quokka.view = true;
        eprintln!(
            "quokka frame: state={} adults={} out={} foraging={} browsing={} grinning={} shade-resting={} in cover={} scattered={} forearm_licking={} juvenile={} joey={} pouch={} rich_shrubs={} home_shrub={} open_cover={} heat={} cooling={} confidence={} cohesion={} approaches={} bouts={} witnessed={} pruned={} grins={} shade_sessions={} cover_rests={} alarms={} scatters={} reemergences={} gatherings={} shrub_cells={} cover_cells={} pruned_cells={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.quokka.display_state(),
            game.quokka.adults,
            game.quokka.out_count,
            game.quokka.foraging_count,
            game.quokka.browsing_count,
            game.quokka.grinning_count,
            game.quokka.shade_count,
            game.quokka.cover_count,
            game.quokka.scattered_count,
            game.quokka.licking_count,
            game.quokka.juveniles,
            game.quokka.joeys,
            game.quokka.pouch_count,
            game.quokka.rich_shrubs,
            game.quokka.home_shrubs,
            game.quokka.open_cover,
            game.quokka.mean_heat,
            game.quokka.cooling_rate,
            game.quokka.confidence,
            game.quokka.cohesion,
            game.quokka.approaches,
            game.quokka.browse_bouts,
            game.quokka.witnessed_bouts,
            game.quokka.bites_taken,
            game.quokka.grins,
            game.quokka.shade_sessions,
            game.quokka.cover_rests,
            game.quokka.alarms,
            game.quokka.scatters,
            game.quokka.reemergences,
            game.quokka.gatherings,
            game.quokka.shrub_cells,
            game.quokka.cover_cells,
            game.quokka.pruned_cells,
            game.quokka.habitat_cells,
            game.quokka.peak_cohesion,
            game.quokka.rank(),
            game.quokka.hud_label(),
        );
    }
    if mode == "sugar_glider" {
        // Stage the Sugar Glider Engine: seed
        // 42's real flora and water on a clear
        // night, the founding colony gliding
        // between its sap trees, joeys in
        // pouches.
        game.state = GameState::Playing;
        game.burrow.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.wombat.view = false;
        game.echidna.view = false;
        game.koala.view = false;
        game.bilby.view = false;
        game.quokka.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.sugar_glider.reset(42, game.width, game.height);
        game.sugar_glider.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::SugarGliderFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.sugar_glider.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.sugar_glider.view = true;
        eprintln!(
            "sugar glider frame: state={} adults={} out={} foraging={} gliding={} licking={} barking={} climbing={} torpor={} scattered={} shade={} juvenile={} joey={} pouch={} rich_trees={} home_trees={} open_nests={} body_temp={} heat={} cooling={} confidence={} cohesion={} climbs={} glides={} witnessed_glides={} bouts={} witnessed={} licks={} bark_sessions={} nest_linings={} torpor_rests={} alarms={} scatters={} reemergences={} gatherings={} tree_cells={} nest_cells={} weeping_cells={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.sugar_glider.display_state(),
            game.sugar_glider.adults,
            game.sugar_glider.out_count,
            game.sugar_glider.foraging_count,
            game.sugar_glider.gliding_count,
            game.sugar_glider.licking_count,
            game.sugar_glider.barking_count,
            game.sugar_glider.climbing_count,
            game.sugar_glider.torpor_count,
            game.sugar_glider.scattered_count,
            game.sugar_glider.shade_count,
            game.sugar_glider.juveniles,
            game.sugar_glider.joeys,
            game.sugar_glider.pouch_count,
            game.sugar_glider.rich_trees,
            game.sugar_glider.home_trees,
            game.sugar_glider.open_nests,
            game.sugar_glider.mean_body_temp,
            game.sugar_glider.mean_heat,
            game.sugar_glider.cooling_rate,
            game.sugar_glider.confidence,
            game.sugar_glider.cohesion,
            game.sugar_glider.climbs,
            game.sugar_glider.glides,
            game.sugar_glider.witnessed_glides,
            game.sugar_glider.lick_bouts,
            game.sugar_glider.witnessed_bouts,
            game.sugar_glider.licks_taken,
            game.sugar_glider.bark_sessions,
            game.sugar_glider.nest_linings,
            game.sugar_glider.torpor_rests,
            game.sugar_glider.alarms,
            game.sugar_glider.scatters,
            game.sugar_glider.reemergences,
            game.sugar_glider.gatherings,
            game.sugar_glider.tree_cells,
            game.sugar_glider.nest_cells,
            game.sugar_glider.weeping_cells,
            game.sugar_glider.habitat_cells,
            game.sugar_glider.peak_cohesion,
            game.sugar_glider.rank(),
            game.sugar_glider.hud_label(),
        );
    }
    if mode == "devil" {
        // Stage the Tasmanian Devil Engine: seed
        // 42's real flora and water on a clear
        // night, the founding mob feasting and
        // screeching over its carcasses, joeys
        // in pouches.
        game.state = GameState::Playing;
        game.burrow.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.wombat.view = false;
        game.echidna.view = false;
        game.koala.view = false;
        game.bilby.view = false;
        game.quokka.view = false;
        game.sugar_glider.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.devil.reset(42, game.width, game.height);
        game.devil.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::DevilFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.devil.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.devil.view = true;
        eprintln!(
            "devil frame: state={} adults={} out={} foraging={} feeding={} displaying={} circling={} tracking={} denning={} scattered={} shade={} juvenile={} joey={} pouch={} rich_carcasses={} carcasses={} bones={} scent_cells={} open_dens={} home_dens={} heat={} cooling={} confidence={} cohesion={} appeared={} bouts={} witnessed={} crunches={} cleaned={} displays={} screeches={} yawns={} yields={} den_rests={} alarms={} scatters={} reemergences={} gatherings={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.devil.display_state(),
            game.devil.adults,
            game.devil.out_count,
            game.devil.foraging_count,
            game.devil.feeding_count,
            game.devil.displaying_count,
            game.devil.circling_count,
            game.devil.tracking_count,
            game.devil.denning_count,
            game.devil.scattered_count,
            game.devil.shade_count,
            game.devil.juveniles,
            game.devil.joeys,
            game.devil.pouch_count,
            game.devil.rich_carcasses,
            game.devil.carcass_cells,
            game.devil.bone_cells,
            game.devil.scent_cells,
            game.devil.open_dens,
            game.devil.home_dens,
            game.devil.mean_heat,
            game.devil.cooling_rate,
            game.devil.confidence,
            game.devil.cohesion,
            game.devil.carcasses_appeared,
            game.devil.crunch_bouts,
            game.devil.witnessed_bouts,
            game.devil.crunches_taken,
            game.devil.carcasses_cleaned,
            game.devil.displays,
            game.devil.screeches,
            game.devil.yawns,
            game.devil.yields,
            game.devil.den_rests,
            game.devil.alarms,
            game.devil.scatters,
            game.devil.reemergences,
            game.devil.gatherings,
            game.devil.habitat_cells,
            game.devil.peak_cohesion,
            game.devil.rank(),
            game.devil.hud_label(),
        );
    }
    if mode == "numbat" {
        // Stage the Tasmanian Numbat Engine: seed
        // 42's real flora and water on a clear
        // day, the founding mob feasting and
        // screeching over its mounds, joeys
        // in clinginges.
        game.state = GameState::Playing;
        game.burrow.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.wombat.view = false;
        game.echidna.view = false;
        game.koala.view = false;
        game.bilby.view = false;
        game.quokka.view = false;
        game.sugar_glider.view = false;
        game.devil.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.numbat.reset(42, game.width, game.height);
        game.numbat.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::NumbatFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.numbat.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Day,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.numbat.view = true;
        eprintln!(
            "numbat frame: state={} adults={} out={} foraging={} licking={} listening={} waiting={} tracking={} sheltering={} dashing={} shade={} juvenile={} joey={} clinging={} rich_mounds={} mounds={} breaches_open={} scent_cells={} open_logs={} home_logs={} heat={} cooling={} confidence={} cohesion={} appeared={} bouts={} witnessed={} licks={} hollowed={} listens={} sniffs={} ear_flicks={} yields={} shelter_rests={} alarms={} dashes={} reemergences={} gatherings={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.numbat.display_state(),
            game.numbat.adults,
            game.numbat.out_count,
            game.numbat.foraging_count,
            game.numbat.licking_count,
            game.numbat.listening_count,
            game.numbat.waiting_count,
            game.numbat.tracking_count,
            game.numbat.sheltering_count,
            game.numbat.dashing_count,
            game.numbat.shade_count,
            game.numbat.juveniles,
            game.numbat.joeys,
            game.numbat.clinging_count,
            game.numbat.rich_mounds,
            game.numbat.mound_cells,
            game.numbat.breach_cells,
            game.numbat.scent_cells,
            game.numbat.open_logs,
            game.numbat.home_logs,
            game.numbat.mean_heat,
            game.numbat.cooling_rate,
            game.numbat.confidence,
            game.numbat.cohesion,
            game.numbat.mounds_found,
            game.numbat.lick_bouts,
            game.numbat.witnessed_bouts,
            game.numbat.licks_taken,
            game.numbat.mounds_hollowed,
            game.numbat.listens,
            game.numbat.sniffs,
            game.numbat.ear_flicks,
            game.numbat.yields,
            game.numbat.shelter_rests,
            game.numbat.alarms,
            game.numbat.dashes,
            game.numbat.reemergences,
            game.numbat.gatherings,
            game.numbat.habitat_cells,
            game.numbat.peak_cohesion,
            game.numbat.rank(),
            game.numbat.hud_label(),
        );
    }
    if mode == "quoll" {
        // Stage the Quoll Engine: seed 42's real
        // flora and water on a clear night, the
        // spotted hunters stalking prey, feeding
        // at carrion, and marking latrines, joeys
        // in pouches.
        game.state = GameState::Playing;
        game.burrow.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.wombat.view = false;
        game.echidna.view = false;
        game.koala.view = false;
        game.bilby.view = false;
        game.quokka.view = false;
        game.sugar_glider.view = false;
        game.devil.view = false;
        game.numbat.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.quoll.reset(42, game.width, game.height);
        game.quoll.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::QuollFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.quoll.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.quoll.view = true;
        eprintln!(
            "quoll frame: state={} adults={} out={} hunting={} stalking={} pouncing={} feeding={} marking={} hopping={} waiting={} denning={} juvenile={} joey={} pouch={} claimed={} latrines={} rich_prey={} prey={} rich_carrion={} carrion={} devil_cells={} open_dens={} home_dens={} scent_cells={} stamina={} rest={} confidence={} cohesion={} prey_found={} carrion_found={} hops={} marks={} stalks={} pounces={} kills={} misses={} carrion_bouts={} witnessed={} devil_yields={} waits={} rendezvous={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.quoll.display_state(),
            game.quoll.adults,
            game.quoll.out_count,
            game.quoll.hunting_count,
            game.quoll.stalking_count,
            game.quoll.pouncing_count,
            game.quoll.feeding_count,
            game.quoll.marking_count,
            game.quoll.hopping_count,
            game.quoll.waiting_count,
            game.quoll.denning_count,
            game.quoll.juveniles,
            game.quoll.joeys,
            game.quoll.pouch_count,
            game.quoll.claimed_latrines,
            game.quoll.latrine_cells,
            game.quoll.rich_prey,
            game.quoll.prey_cells,
            game.quoll.rich_carrion,
            game.quoll.carrion_cells,
            game.quoll.devil_cells,
            game.quoll.open_dens,
            game.quoll.home_dens,
            game.quoll.scent_cells,
            game.quoll.mean_stamina,
            game.quoll.rest_rate,
            game.quoll.confidence,
            game.quoll.cohesion,
            game.quoll.prey_found,
            game.quoll.carrion_found,
            game.quoll.den_hops,
            game.quoll.marking_bouts,
            game.quoll.stalks,
            game.quoll.pounces,
            game.quoll.kills,
            game.quoll.misses,
            game.quoll.carrion_bouts,
            game.quoll.witnessed_bouts,
            game.quoll.devil_yields,
            game.quoll.waits,
            game.quoll.rendezvous,
            game.quoll.habitat_cells,
            game.quoll.peak_cohesion,
            game.quoll.rank(),
            game.quoll.hud_label(),
        );
    }
    if mode == "bandicoot" {
        // Stage the Bandicoot Engine: seed 42's real
        // flora and water on a clear night, the
        // barred diggers snuffling grubs, feeding
        // at fungi, and pit-digging pits, joeys
        // in pouches.
        game.state = GameState::Playing;
        game.burrow.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.skunk.view = false;
        game.porcupine.view = false;
        game.armadillo.view = false;
        game.pangolin.view = false;
        game.chameleon.view = false;
        game.axolotl.view = false;
        game.capybara.view = false;
        game.meerkat.view = false;
        game.kangaroo.view = false;
        game.wombat.view = false;
        game.echidna.view = false;
        game.koala.view = false;
        game.bilby.view = false;
        game.quokka.view = false;
        game.sugar_glider.view = false;
        game.devil.view = false;
        game.numbat.view = false;
        game.quoll.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.bandicoot.reset(42, game.width, game.height);
        game.bandicoot.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::BandicootFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..4_000 {
            game.bandicoot.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                &fields,
            );
        }
        game.bandicoot.view = true;
        eprintln!(
            "bandicoot frame: state={} adults={} out={} foraging={} snuffling={} digging={} feeding={} pit-digging={} carrying={} waiting={} nest-hidden={} juvenile={} joey={} pouch={} blooming={} pits={} rich_grubs={} grubs={} rich_fungi={} fungi={} predator_cells={} open_nests={} home_nests={} spore_cells={} stamina={} rest={} confidence={} cohesion={} grub_patches_found={} fungi_found={} litter trips={} pit bouts={} snuffles={} digs={} finds={} empty_digs={} fungi_bouts={} witnessed={} rich_soil={} soil_enrichments={} spore_seedings={} litter_layers={} predator_yields={} waits={} rendezvous={} habitat={} peak_cohesion={} rank={} hud={:?}",
            game.bandicoot.display_state(),
            game.bandicoot.adults,
            game.bandicoot.out_count,
            game.bandicoot.foraging_count,
            game.bandicoot.snuffling_count,
            game.bandicoot.digging_count,
            game.bandicoot.feeding_count,
            game.bandicoot.pit_digging_count,
            game.bandicoot.carrying_count,
            game.bandicoot.waiting_count,
            game.bandicoot.nest_hidden_count,
            game.bandicoot.juveniles,
            game.bandicoot.joeys,
            game.bandicoot.pouch_count,
            game.bandicoot.blooming_pits,
            game.bandicoot.pit_cells,
            game.bandicoot.rich_grubs,
            game.bandicoot.grub_cells,
            game.bandicoot.rich_fungi,
            game.bandicoot.fungi_cells,
            game.bandicoot.predator_cells,
            game.bandicoot.open_nests,
            game.bandicoot.home_nests,
            game.bandicoot.spore_cells,
            game.bandicoot.mean_stamina,
            game.bandicoot.rest_rate,
            game.bandicoot.confidence,
            game.bandicoot.cohesion,
            game.bandicoot.grub_patches_found,
            game.bandicoot.fungi_found,
            game.bandicoot.litter_trips,
            game.bandicoot.pit_bouts,
            game.bandicoot.snuffles,
            game.bandicoot.digs,
            game.bandicoot.finds,
            game.bandicoot.empty_digs,
            game.bandicoot.fungi_bouts,
            game.bandicoot.witnessed_bouts,
            game.bandicoot.rich_soil,
            game.bandicoot.soil_enrichments,
            game.bandicoot.spore_seedings,
            game.bandicoot.litter_layers,
            game.bandicoot.predator_yields,
            game.bandicoot.waits,
            game.bandicoot.rendezvous,
            game.bandicoot.habitat_cells,
            game.bandicoot.peak_cohesion,
            game.bandicoot.rank(),
            game.bandicoot.hud_label(),
        );
    }
    if mode == "cricket" {
        // Stage the Cricket Engine: seed 42's real
        // flora on a heatwave night, founders of
        // every stage in the warm grass, chorus out
        // and songs behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.cricket.reset(42, game.width, game.height);
        game.cricket.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::CricketFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..900 {
            game.cricket.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Heatwave,
                26_000,
                &fields,
            );
        }
        eprintln!(
            "cricket frame: state={} adults={} singing={} hushed={} juvenile={} nymph={} egg={} chirps={} hops={} choruses={} song_cells={} habitat={} dolbear={} hud={:?}",
            game.cricket.display_state(),
            game.cricket.adults,
            game.cricket.singing,
            game.cricket.hushed_count,
            game.cricket.juveniles,
            game.cricket.nymphs,
            game.cricket.eggs,
            game.cricket.chirps,
            game.cricket.steps,
            game.cricket.choruses,
            game.cricket.song_cells,
            game.cricket.habitat_cells,
            snake_game::game::cricket_dolbear_temp_c(
                game.cricket.temp_milli
            ),
            game.cricket.hud_label(),
        );
    }
    if mode == "owl" {
        // Stage the Owl Engine: seed 42's real
        // flora on a heatwave night, founders of
        // every stage in the warm grass, parliament out
        // and shadows behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.owl.reset(42, game.width, game.height);
        game.owl.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::OwlFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..900 {
            game.owl.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                5,
                &fields,
            );
        }
        eprintln!(
            "owl frame: state={} adults={} hunting={} flushed={} fledgling={} owlet={} egg={} stoops={} hops={} parliaments={} shadow_cells={} habitat={} prey_noise={} hud={:?}",
            game.owl.display_state(),
            game.owl.adults,
            game.owl.hunting,
            game.owl.flushed_count,
            game.owl.fledglings,
            game.owl.owlets,
            game.owl.eggs,
            game.owl.stoops,
            game.owl.steps,
            game.owl.parliaments,
            game.owl.shadow_cells,
            game.owl.habitat_cells,
            snake_game::game::owl_prey_noise(
                game.owl.prey_noise
            ),
            game.owl.hud_label(),
        );
    }
    if mode == "deer" {
        // Stage the Deer Engine: seed 42's real
        // flora on a clear dawn, founders of every
        // stage in the cover, herd out grazing and
        // game trails behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.deer.reset(42, game.width, game.height);
        game.deer.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::DeerFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..900 {
            game.deer.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dawn,
                snake_game::game::Front::Clear,
                0,
                &fields,
            );
        }
        eprintln!(
            "deer frame: state={} adults={} grazing={} startled={} yearling={} fawn={} hidden={} head_ups={} steps={} herds={} trail_cells={} habitat={} owls_overhead={} antlers={} hud={:?}",
            game.deer.display_state(),
            game.deer.adults,
            game.deer.grazing,
            game.deer.startled_count,
            game.deer.yearlings,
            game.deer.fawns,
            game.deer.hidden_fawns,
            game.deer.head_ups,
            game.deer.steps,
            game.deer.herds,
            game.deer.trail_cells,
            game.deer.habitat_cells,
            snake_game::game::deer_owls_overhead(
                game.deer.owls_hunting
            ),
            game.deer.max_antlers,
            game.deer.hud_label(),
        );
    }
    if mode == "fox" {
        // Stage the Fox Engine: seed 42's real
        // flora on a clear night, founders of every
        // stage in the cover, skulk out hunting and
        // caches buried behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.fox.reset(42, game.width, game.height);
        game.fox.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::FoxFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..900 {
            game.fox.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Night,
                snake_game::game::Front::Clear,
                4,
                &fields,
            );
        }
        eprintln!(
            "fox frame: state={} adults={} hunting={} bolted={} youngster={} cub={} earth={} ear_pricks={} pounces={} catches={} steps={} skulks={} cache_cells={} habitat={} deer_grazing={} brush={} hud={:?}",
            game.fox.display_state(),
            game.fox.adults,
            game.fox.hunting,
            game.fox.bolted_count,
            game.fox.youngsters,
            game.fox.cubs,
            game.fox.earth_cubs,
            game.fox.ear_pricks,
            game.fox.pounces,
            game.fox.catches,
            game.fox.steps,
            game.fox.skulks,
            game.fox.cache_cells,
            game.fox.habitat_cells,
            snake_game::game::fox_prey_deer(
                game.fox.deer_grazing
            ),
            game.fox.max_brush,
            game.fox.hud_label(),
        );
    }
    if mode == "rabbit" {
        // Stage the Rabbit Engine: seed 42's real
        // flora on a clear dawn, founders of every
        // stage on the turf, colony out grazing and
        // lawns cropped behind it.
        game.state = GameState::Playing;
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.terrain.reset(42, game.width, game.height);
        game.water.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
        );
        game.flora.reset(
            42,
            game.width,
            game.height,
            &game.terrain.levels,
            &game.water.depth,
        );
        game.rabbit.reset(42, game.width, game.height);
        game.rabbit.ensure(42, game.width, game.height);
        let cells =
            usize::from(game.width) * usize::from(game.height);
        let depth = game.water.depth.clone();
        let density = game.flora.density.clone();
        let moisture = game.flora.moisture.clone();
        let flame = vec![0u8; cells];
        let fields = snake_game::game::RabbitFields {
            depth: &depth,
            density: &density,
            moisture: &moisture,
            flame: &flame,
        };
        let head = game.snake.head();
        for _ in 0..900 {
            game.rabbit.on_tick(
                head,
                false,
                snake_game::game::SunPhase::Dawn,
                snake_game::game::Front::Clear,
                0,
                &fields,
            );
        }
        eprintln!(
            "rabbit frame: state={} adults={} grazing={} frozen={} youngster={} kit={} warren={} nibbles={} thumps={} binkies={} steps={} colonies={} lawn_cells={} habitat={} foxes_hunting={} ears={} hud={:?}",
            game.rabbit.display_state(),
            game.rabbit.adults,
            game.rabbit.grazing,
            game.rabbit.frozen_count,
            game.rabbit.youngsters,
            game.rabbit.kits,
            game.rabbit.warren_kits,
            game.rabbit.nibbles,
            game.rabbit.thumps,
            game.rabbit.binkies,
            game.rabbit.steps,
            game.rabbit.colonies,
            game.rabbit.lawn_cells,
            game.rabbit.habitat_cells,
            snake_game::game::rabbit_danger_foxes(
                game.rabbit.foxes_hunting
            ),
            game.rabbit.max_ears,
            game.rabbit.hud_label(),
        );
    }
    if mode == "trophic" {
        // Stage the Trophic Engine: a real seeded
        // autopilot run, so the census, balance,
        // keystone, and hotspot wash are the living
        // meadow's own, not a posed diagram.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state == GameState::LevelUp {
                game.state = GameState::Playing;
            }
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = true;
        eprintln!(
            "trophic frame: state={} balance={} mean={} trend={:+} diversity={}/16 active={} levels={:?} keystone={:?} drop={} hotspots={} peak_hotspots={} harmonies={} harmony_pts={} disturbances={} rank={} hud={:?}",
            game.trophic.state.name(),
            game.trophic.balance,
            game.trophic.mean_balance(),
            game.trophic.trend,
            game.trophic.diversity,
            game.trophic.active_groups,
            game.trophic.levels,
            game.trophic.keystone.map_or("none", |g| g.name()),
            game.trophic.keystone_drop,
            game.trophic.hotspot_cells,
            game.trophic.peak_hotspot_cells,
            game.trophic.harmonies,
            game.trophic.harmony_points,
            game.trophic.disturbances,
            game.trophic.rank(),
            game.trophic.hud_label(),
        );
    }
if mode == "frost" {
        // Stage the Frost Engine: a real seeded
        // autopilot run held under a winter frost
        // front, so the pond freezes over its own
        // routed water and the ice sheet, rime
        // banks, and cracks are the game's own.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..700 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Winter;
            game.season.front =
                snake_game::game::Front::Frost;
            game.season.intensity = 3;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = true;
        eprintln!(
            "frost frame: state={} ice={}/{} coverage={} mean_tenths={} thin={} thick={} cracked={} rime={} holes={} mean_skin={} freeze_overs={} creaks={} breakthroughs={} crossings={} slide_lags={} peak_ice={} rank={} hud={:?}",
            game.frost.state.name(),
            game.frost.ice_cells,
            game.frost.water_cells,
            game.frost.coverage_permille(),
            game.frost.mean_thickness_tenths(),
            game.frost.thin_cells,
            game.frost.thick_cells,
            game.frost.cracked_cells,
            game.frost.rime_cells,
            game.frost.hole_cells,
            game.frost.mean_skin_milli,
            game.frost.freeze_overs,
            game.frost.creaks,
            game.frost.breakthroughs,
            game.frost.crossings,
            game.frost.slide_lags,
            game.frost.peak_ice_cells,
            game.frost.rank(),
            game.frost.hud_label(),
        );
    }
    if mode == "bat" {
        // Stage the Bat Engine: a real seeded
        // autopilot run held at summer dusk, so
        // the colony streams out of the game's
        // own roost while the sonar rings roll.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Summer;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.shadow.cycle_tick = 1_300;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = true;
        eprintln!(
            "bat frame: state={} roost=({},{}) drinks={} colony={} flying={} lanes={} echo={} moths={} fledges={} alarms={} rank={} hud={:?}",
            game.bat.state.tag(),
            game.bat.roost.x,
            game.bat.roost.y,
            game.bat.drinks.len(),
            game.bat.colony.len(),
            game.bat.flying,
            game.bat.lane_cells(),
            game.bat.echo_cells(),
            game.bat.moths_eaten,
            game.bat.fledges,
            game.bat.alarms,
            game.bat.rank(),
            game.bat.hud_label(),
        );
    }
    if mode == "otter" {
        // Stage the Otter Engine: a real seeded
        // autopilot run held at summer dawn in
        // the rain, so the family romps out of
        // the game's own holt while the wake
        // spreads over the pond.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Summer;
            game.season.front =
                snake_game::game::Front::Rain;
            game.season.intensity = 1;
            game.shadow.cycle_tick = 100;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = true;
        eprintln!(
            "otter frame: state={} holt=({},{}) holes={} family={} out={} lanes={} wake={} fish={} slides={} alarms={} rank={} hud={:?}",
            game.otter.state.tag(),
            game.otter.holt.x,
            game.otter.holt.y,
            game.otter.holes.len(),
            game.otter.family.len(),
            game.otter.out,
            game.otter.lane_cells(),
            game.otter.wake_cells(),
            game.otter.fish_caught,
            game.otter.slides,
            game.otter.alarms,
            game.otter.rank(),
            game.otter.hud_label(),
        );
    }
    if mode == "wolf" {
        // Stage the Wolf Pack Engine: a real
        // seeded autopilot run held at summer
        // dusk, so the pack gathers and choruses
        // around the game's own den while scent
        // and trails mark the territory.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Summer;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.shadow.cycle_tick = 1_300;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = true;
        eprintln!(
            "wolf frame: state={} den=({},{}) posts={} grounds={} pack={} out={} trails={} sign={} hunger={} takedowns={} choruses={} rival={} alarms={} rank={} hud={:?}",
            game.wolf.state.tag(),
            game.wolf.den.x,
            game.wolf.den.y,
            game.wolf.posts.len(),
            game.wolf.grounds.len(),
            game.wolf.pack.len(),
            game.wolf.out,
            game.wolf.trail_cells(),
            game.wolf.sign_cells(),
            game.wolf.hunger,
            game.wolf.takedowns,
            game.wolf.choruses,
            game.wolf.rival_answers,
            game.wolf.alarms,
            game.wolf.rank(),
            game.wolf.hud_label(),
        );
    }
    if mode == "lynx" {
        // Stage the Lynx Engine: a real seeded
        // autopilot run held at summer dusk, so
        // the resident patrols its scrape circuit
        // around the game's own den while scrapes
        // and circuit paths mark the territory.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Summer;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.season.season_ticks_left = 100_000;
            game.season.front_ticks_left = 100_000;
            game.shadow.cycle_tick = 1_300;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = false;
        game.lynx.view = true;
        eprintln!(
            "lynx frame: state={} den=({},{}) lookout=({},{}) posts={} coverts={} home={} out={} circuit={} scrapes={} hunger={} cache={} patrols={} pounces={} kills={} alarms={} rank={} hud={:?}",
            game.lynx.state.tag(),
            game.lynx.den.x,
            game.lynx.den.y,
            game.lynx.lookout.x,
            game.lynx.lookout.y,
            game.lynx.posts.len(),
            game.lynx.coverts.len(),
            game.lynx.household.len(),
            game.lynx.out,
            game.lynx.circuit_cells(),
            game.lynx.scrape_cells(),
            game.lynx.hunger,
            game.lynx.cache_amount,
            game.lynx.patrols,
            game.lynx.pounces,
            game.lynx.kills,
            game.lynx.alarms,
            game.lynx.rank(),
            game.lynx.hud_label(),
        );
    }
    if mode == "bear" {
        // Stage the Bear Engine: a real seeded
        // autopilot run held at autumn day, so
        // the resident fattens on its rub-tree
        // round around the game's own den while
        // claw sign and paths mark the territory.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Autumn;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.season.season_ticks_left = 100_000;
            game.season.front_ticks_left = 100_000;
            game.shadow.cycle_tick = 1_300;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = false;
        game.bear.view = false;
        game.bear.view = true;
        eprintln!(
            "bear frame: state={} den=({},{}) daybed=({},{}) trees={} grounds={} family={} out={} paths={} sign={} fat={} hunger={} patch={} rounds={} strikes={} catches={} alarms={} rank={} hud={:?}",
            game.bear.state.tag(),
            game.bear.den.x,
            game.bear.den.y,
            game.bear.daybed.x,
            game.bear.daybed.y,
            game.bear.rub_trees.len(),
            game.bear.grounds.len(),
            game.bear.family.len(),
            game.bear.out,
            game.bear.path_cells(),
            game.bear.sign_cells(),
            game.bear.fat,
            game.bear.hunger,
            game.bear.patch_amount,
            game.bear.rounds,
            game.bear.strikes,
            game.bear.catches,
            game.bear.alarms,
            game.bear.rank(),
            game.bear.hud_label(),
        );
    }
    if mode == "squirrel" {
        // Stage the Squirrel Engine: a real
        // seeded autopilot run held at autumn
        // day, so the resident hyper-hoards
        // around the game's own drey while
        // caches, dig sign, and canopy routes
        // mark the territory.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..2400 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Autumn;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.season.season_ticks_left = 100_000;
            game.season.front_ticks_left = 100_000;
            game.shadow.cycle_tick = 1_300;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = false;
        game.lynx.view = false;
        game.bear.view = false;
        game.squirrel.view = true;
        eprintln!(
            "squirrel frame: state={} drey=({},{}) perch=({},{}) trees={} family={} out={} routes={} dig={} caches={} stores={} gathered={} buried={} barks={} alarms={} rank={} hud={:?}",
            game.squirrel.state.tag(),
            game.squirrel.drey.x,
            game.squirrel.drey.y,
            game.squirrel.perch.x,
            game.squirrel.perch.y,
            game.squirrel.trees.len(),
            game.squirrel.family.len(),
            game.squirrel.out,
            game.squirrel.route_cells(),
            game.squirrel.dig_cells(),
            game.squirrel.caches.len(),
            game.squirrel.stores(),
            game.squirrel.gathered,
            game.squirrel.buried,
            game.squirrel.barks,
            game.squirrel.alarms,
            game.squirrel.rank(),
            game.squirrel.hud_label(),
        );
    }
    if mode == "mole" {
        // Stage the Mole Engine: a real seeded
        // autopilot run held at autumn dawn
        // in rain, so the resident digs
        // feeding runs around the game's own
        // nest while heave, hills, and tunnels
        // mark the territory.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..2400 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Autumn;
            game.season.front =
                snake_game::game::Front::Rain;
            game.season.intensity = 1;
            game.season.season_ticks_left = 100_000;
            game.season.front_ticks_left = 100_000;
            game.shadow.cycle_tick = 100;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = false;
        game.lynx.view = false;
        game.bear.view = false;
        game.squirrel.view = false;
        game.mole.view = true;
        eprintln!(
            "mole frame: state={} nest=({},{}) larder=({},{}) grounds={} family={} out={} tunnels={} runs={} heave={} hills={} stores={} dug={} raised={} caught={} dives={} rank={} hud={:?}",
            game.mole.state.tag(),
            game.mole.nest.x,
            game.mole.nest.y,
            game.mole.larder.x,
            game.mole.larder.y,
            game.mole.grounds.len(),
            game.mole.family.len(),
            game.mole.out,
            game.mole.tunnel_cells(),
            game.mole.run_cells(),
            game.mole.heave_cells(),
            game.mole.hill_cells(),
            game.mole.stores(),
            game.mole.dug_cells,
            game.mole.hills_raised,
            game.mole.caught,
            game.mole.dives,
            game.mole.rank(),
            game.mole.hud_label(),
        );
    }
    if mode == "crane" {
        // Stage the Crane Migration Engine: a
        // real seeded autopilot run held at
        // spring dawn, stopped mid-crossing so
        // the skein hangs in its V over the
        // flyway lanes on its way to the roost.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..600 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Spring;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.season.season_ticks_left = 100_000;
            game.season.front_ticks_left = 100_000;
            game.shadow.cycle_tick = 100;
            game.is_sprinting = false;
            game.update();
            // Stop with the skein mid-board.
            if game.crane.airborne > 0
                && game.crane.altitude >= 5
                && game.crane.center.y >= 6
                && game.crane.center.y <= 13
            {
                break;
            }
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = false;
        game.lynx.view = false;
        game.bear.view = false;
        game.squirrel.view = false;
        game.mole.view = false;
        game.crane.view = true;
        eprintln!(
            "crane frame: state={} roost=({},{}) nest=({},{}) grounds={} flock={} present={} air={} center=({},{}) altitude={} lanes={} feather={} arrivals={} departures={} rank={} hud={:?}",
            game.crane.state.tag(),
            game.crane.roost.x,
            game.crane.roost.y,
            game.crane.nest.x,
            game.crane.nest.y,
            game.crane.grounds.len(),
            game.crane.flock.len(),
            game.crane.present,
            game.crane.airborne,
            game.crane.center.x,
            game.crane.center.y,
            game.crane.altitude,
            game.crane.lane_cells(),
            game.crane.feather_cells(),
            game.crane.arrivals,
            game.crane.departures,
            game.crane.rank(),
            game.crane.hud_label(),
        );
    }
    if mode == "weasel" {
        // Stage the Weasel Engine: a real seeded
        // autopilot run held at winter dawn in
        // snowfall, stopped with the ermine out
        // bounding its circuit over the runs.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Winter;
            game.season.front =
                snake_game::game::Front::Snowfall;
            game.season.intensity = 1;
            game.season.season_ticks_left = 100_000;
            game.season.front_ticks_left = 100_000;
            game.shadow.cycle_tick = 100;
            game.is_sprinting = false;
            game.update();
            // Stop with the ermine out on the
            // circuit, coat white, runs worn.
            if game.weasel.founded
                && !game.weasel.underground
                && game.weasel.coat_white >= 90
                && game.weasel.bounds >= 12
                && game.weasel.center != game.weasel.den
            {
                break;
            }
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = false;
        game.lynx.view = false;
        game.bear.view = false;
        game.squirrel.view = false;
        game.mole.view = false;
        game.crane.view = false;
        game.weasel.view = true;
        eprintln!(
            "weasel frame: state={} den=({},{}) grounds={} household={}R/{}M/{}K coat={} {}% snow={}% camo={} center=({},{}) bounds={} hunts={} dives={} kills={} dances={} larder={} runs={} scent={} tracks={} rank={} hud={:?}",
            game.weasel.state.tag(),
            game.weasel.den.x,
            game.weasel.den.y,
            game.weasel.grounds.len(),
            game.weasel.household_counts().0,
            game.weasel.household_counts().1,
            game.weasel.household_counts().2,
            game.weasel.coat().name(),
            game.weasel.coat_white,
            game.weasel.snow_cover,
            game.weasel.camo,
            game.weasel.center.x,
            game.weasel.center.y,
            game.weasel.bounds,
            game.weasel.hunts,
            game.weasel.dives,
            game.weasel.kills,
            game.weasel.dances,
            game.weasel.larder,
            game.weasel.run_cells(),
            game.weasel.scent_cells(),
            game.weasel.snow_track_cells(),
            game.weasel.rank(),
            game.weasel.hud_label(),
        );
    }
    if mode == "boar" {
        // Stage the Boar Engine: a real seeded
        // autopilot run held at summer dusk,
        // stopped with the sounder out rooting
        // a feeding ground, humbugs in file.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Summer;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.season.season_ticks_left = 100_000;
            game.season.front_ticks_left = 100_000;
            game.shadow.cycle_tick = 1250;
            game.is_sprinting = false;
            game.update();
            // Stop with the sounder out on the
            // round, rooting, piglets following.
            if game.boar.founded
                && !game.boar.hidden
                && game.boar.root_bouts >= 1
                && game.boar.rooted_cells >= 3
                && game.boar.piglets_following
                && game.boar.center != game.boar.thicket
            {
                break;
            }
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = false;
        game.lynx.view = false;
        game.bear.view = false;
        game.squirrel.view = false;
        game.mole.view = false;
        game.crane.view = false;
        game.weasel.view = false;
        game.boar.view = true;
        eprintln!(
            "boar frame: state={} nest=({},{}) thicket=({},{}) wallow=({},{}) grounds={} sounder={}S/{}Y/{}P/{}B following={} center=({},{}) bouts={} rooted={} feeds={} wallows={} rubs={} charges={} rooting={} mud={} trails={} rank={} hud={:?}",
            game.boar.state.tag(),
            game.boar.nest.x,
            game.boar.nest.y,
            game.boar.thicket.x,
            game.boar.thicket.y,
            game.boar.wallow.x,
            game.boar.wallow.y,
            game.boar.grounds.len(),
            game.boar.sounder_counts().0,
            game.boar.sounder_counts().1,
            game.boar.sounder_counts().2,
            game.boar.sounder_counts().3,
            u8::from(game.boar.piglets_following),
            game.boar.center.x,
            game.boar.center.y,
            game.boar.root_bouts,
            game.boar.rooted_cells,
            game.boar.feeds,
            game.boar.wallows,
            game.boar.rubs,
            game.boar.charges,
            game.boar.rooting_cells(),
            game.boar.mud_cells(),
            game.boar.trail_cells(),
            game.boar.rank(),
            game.boar.hud_label(),
        );
    }
    if mode == "ant" {
        // Stage the Ant Engine: a real seeded
        // autopilot run held at summer midday,
        // stopped with the laden column out on
        // the pheromone roads.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..1200 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Summer;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.season.season_ticks_left = 100_000;
            game.season.front_ticks_left = 100_000;
            game.shadow.cycle_tick = 720;
            game.is_sprinting = false;
            game.update();
            // Stop with the column trafficking
            // and loads on the road home.
            if game.ant.founded
                && game.ant.laden_count() >= 3
                && game.ant.laden_returns >= 1
                && game.ant.pheromone_cells() >= 20
            {
                break;
            }
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = false;
        game.lynx.view = false;
        game.bear.view = false;
        game.squirrel.view = false;
        game.mole.view = false;
        game.crane.view = false;
        game.weasel.view = false;
        game.boar.view = false;
        game.ant.view = true;
        eprintln!(
            "ant frame: state={} mound=({},{}) stations={} pop={} out={} laden={} trips={} harvests={} pheromone={} trails={} rank={} hud={:?}",
            game.ant.state.tag(),
            game.ant.mound.x,
            game.ant.mound.y,
            game.ant.stations.len(),
            game.ant.population,
            game.ant.present,
            game.ant.laden_count(),
            game.ant.trips,
            game.ant.harvests,
            game.ant.pheromone_cells(),
            game.ant.trail_cells(),
            game.ant.rank(),
            game.ant.hud_label(),
        );
    }
    if mode == "heron" {
        // Stage the Heron Engine: a real seeded
        // autopilot run held at summer dawn,
        // stopped with the heron stalking the
        // shallows and chicks in the nest.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..2400 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Summer;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.season.season_ticks_left = 100_000;
            game.season.front_ticks_left = 100_000;
            // Dawn: the feeding peak.
            game.shadow.cycle_tick = 60;
            game.is_sprinting = false;
            game.update();
            if game.heron.founded
                && game.heron.catches >= 2
                && game.heron.lane_cells() >= 20
            {
                break;
            }
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.badger.view = false;
        game.bat.view = false;
        game.otter.view = false;
        game.wolf.view = false;
        game.lynx.view = false;
        game.bear.view = false;
        game.squirrel.view = false;
        game.mole.view = false;
        game.crane.view = false;
        game.weasel.view = false;
        game.boar.view = false;
        game.ant.view = false;
        game.heron.view = true;
        eprintln!(
            "heron frame: state={} nest=({},{}) stations={} chicks={} stalks={} strikes={} catches={} feedings={} lanes={} rank={} hud={:?}",
            game.heron.state.tag(),
            game.heron.nest.x,
            game.heron.nest.y,
            game.heron.stations.len(),
            game.heron.chicks,
            game.heron.stalks,
            game.heron.strikes,
            game.heron.catches,
            game.heron.feedings,
            game.heron.lane_cells(),
            game.heron.rank(),
            game.heron.hud_label(),
        );
    }
    if mode == "badger" {
        // Stage the Badger Engine: a real seeded
        // autopilot run held at spring dusk, so
        // the clan emerges from the game's own
        // sett while the yearling digs.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Spring;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.shadow.cycle_tick = 1_300;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = false;
        game.bat.view = false;
        game.badger.view = true;
        eprintln!(
            "badger frame: state={} sett=({},{}) holes={} latrines={} clan={} out={} paths={} worms={} digs={} alarms={} rank={} hud={:?}",
            game.badger.state.tag(),
            game.badger.sett.x,
            game.badger.sett.y,
            game.badger.entrances.len(),
            game.badger.latrines.len(),
            game.badger.clan.len(),
            game.badger.surfaced,
            game.badger.path_cells(),
            game.badger.worms_eaten,
            game.badger.digs,
            game.badger.alarms,
            game.badger.rank(),
            game.badger.hud_label(),
        );
    }
    if mode == "aurora" {
        // Stage the Aurora Engine: a real seeded
        // autopilot run held in a clear winter
        // night, so the Kp wave builds to a
        // substorm over the game's own board and
        // the curtain is the game's own.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.season =
                snake_game::game::Season::Winter;
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.shadow.cycle_tick = 1_700;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = false;
        game.aurora.view = true;
        eprintln!(
            "aurora frame: state={} kp={} vis={} lit={} bright={} corona={} reflected={} displays={} substorms={} witnesses={} crossings={} discharges={} rank={} hud={:?}",
            game.aurora.state.name(),
            game.aurora.kp,
            game.aurora.visibility,
            game.aurora.lit_cells,
            game.aurora.bright_cells,
            game.aurora.corona_cells,
            game.aurora.reflected_cells,
            game.aurora.displays,
            game.aurora.substorms,
            game.aurora.witnesses,
            game.aurora.crossings,
            game.aurora.discharges,
            game.aurora.rank(),
            game.aurora.hud_label(),
        );
    }
    if mode == "beaver" {
        // Stage the Beaver Engine: a real seeded
        // autopilot run under a clear front, so
        // the colony founds its lodge on the game's
        // own routed water, raises the dam, and the
        // pond and wetland are the game's own.
        game = Game::new(
            40,
            20,
            false,
            'o',
            theme,
            Difficulty::Normal,
        );
        game.set_run_seed(42);
        game.reset();
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        game.lives = 99;
        game.state = GameState::Playing;
        for _ in 0..900 {
            if game.state != GameState::Playing {
                game.state = GameState::Playing;
            }
            game.season.front =
                snake_game::game::Front::Clear;
            game.season.intensity = 1;
            game.is_sprinting = false;
            game.update();
        }
        game.scent.view = false;
        game.echo.view = false;
        game.decay.view = false;
        game.fire.view = false;
        game.mycelium.view = false;
        game.aviary.view = false;
        game.burrow.view = false;
        game.dew.view = false;
        game.firefly.view = false;
        game.tide.view = false;
        game.butterfly.view = false;
        game.frog.view = false;
        game.dragonfly.view = false;
        game.snail.view = false;
        game.hedgehog.view = false;
        game.raccoon.view = false;
        game.cricket.view = false;
        game.owl.view = false;
        game.deer.view = false;
        game.fox.view = false;
        game.rabbit.view = false;
        game.pollinator.view = false;
        game.trophic.view = false;
        game.frost.view = false;
        game.beaver.view = true;
        eprintln!(
            "beaver frame: state={} lodge={:?} colony={}A/{}Y/{}K dam={}/{} completeness={} mean_tenths={} pond={} wetland={} trees={} segments={} breaches={} repairs={} alarms={} crossings={} stillnesses={} rank={} hud={:?}",
            game.beaver.state.name(),
            game.beaver.lodge,
            game.beaver.adults,
            game.beaver.yearlings,
            game.beaver.kits,
            game.beaver.complete_segments,
            game.beaver.planned_segments,
            game.beaver.completeness_permille(),
            game.beaver.mean_height_tenths(),
            game.beaver.pond_level,
            game.beaver.wetland_cells,
            game.beaver.trees_gnawed,
            game.beaver.segments_completed,
            game.beaver.breaches,
            game.beaver.repairs,
            game.beaver.alarms,
            game.beaver.crossings,
            game.beaver.stillnesses,
            game.beaver.rank(),
            game.beaver.hud_label(),
        );
    }
        if mode == "frame" {
        // Stage the Framebuffer Engine: present 120 autopilot
        // frames through the diff presenter and report what the
        // terminal receives versus the legacy full repaint,
        // with the replay-equivalence check on the diff stream.
        use snake_game::render::{FrameBuffer, Presenter};
        game.auto_pilot = true;
        game.state = GameState::Playing;
        let mut presenter = Presenter::new();
        let mut stream = Vec::new();
        let mut last_raw = Vec::new();
        for _ in 0..120 {
            game.update();
            last_raw.clear();
            snake_game::ui::draw(&game, &mut last_raw).expect("draw");
            presenter
                .present(&last_raw, 80, 24, &mut stream)
                .expect("present");
        }
        let replayed = FrameBuffer::parse(&stream, 80, 24).expect("replay");
        let direct = FrameBuffer::parse(&last_raw, 80, 24).expect("direct");
        eprintln!(
            "frame frame: {} replay_within_tolerance={} grid={}x{} non_blank={}",
            presenter.stats.summary_lines()[0],
            (0..24).all(|y| (0..80).all(|x| match (replayed.cell(x, y), direct.cell(x, y)) { (Some(a), Some(b)) => a.visually_equal(b, presenter.tolerance()), _ => false })),
            direct.width(),
            direct.height(),
            direct.non_blank_cells(),
        );
        for line in direct.text_lines() {
            eprintln!("|{line}");
        }
    }
    let (w, h, px) = if mode == "legacy" {
        legacy_pixels(&game, 20)
    } else {
        snake_game::render::screenshot::render_pixels(&game, 20)
    };
    write_ppm(out, w, h, &px);
    eprintln!("wrote {out} ({w}x{h}, mode={mode})");
    print_terminal_frame(&game);
}
