//! Decay Engine tests: remains deposits and caps, rot
//! rates from temperature/moisture/flora/front, mass
//! becoming fertility (with spill at the cap), stench
//! stages, harvest bonus, prey ground reading, litter
//! seeding determinism, and game-layer integration.

use snake_game::audio::AudioEvent;
use snake_game::game::{
    BeatKind, ChronicleEngine, ChronicleSignals, DecayEngine,
    DecayEvent, Difficulty, FOOD_SCRAPS, FRESH_MIN, Front,
    Game, GameState, HARVEST_BONUS_CAP, HARVEST_MIN,
    PREY_CARCASS, REMAINS_CAP, RICH_MIN, RIPE_MIN, RotStage,
    STENCH_MIN, Theme, front_rot, rot_rate, stench_of,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Bare board, no litter: zero flora/water/moisture.
fn bare() -> DecayEngine {
    let mut decay = DecayEngine::default();
    decay.reset(7, 40, 20);
    let zeros = vec![0u8; 40 * 20];
    decay.ensure(7, 40, 20, &zeros, &zeros, &zeros);
    decay
}

/// Tick the engine `ticks` times at a fixed microclimate.
fn run(
    decay: &mut DecayEngine,
    ticks: u64,
    front: Front,
    ambient_deg: i32,
    density: u8,
    depth: u8,
) -> Vec<DecayEvent> {
    let ambient = vec![ambient_deg * 1000; 40 * 20];
    let dens = vec![density; 40 * 20];
    let dep = vec![depth; 40 * 20];
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(decay.on_tick(
            pt(20, 10),
            front,
            1,
            &ambient,
            &dens,
            &dep,
            false,
        ));
    }
    events
}

#[test]
fn stages_cover_the_cycle() {
    assert_eq!(RotStage::of(0, 0), RotStage::Clean);
    assert_eq!(RotStage::of(0, HARVEST_MIN), RotStage::Humus);
    assert_eq!(RotStage::of(1, 0), RotStage::Bones);
    assert_eq!(RotStage::of(RIPE_MIN, 0), RotStage::Ripe);
    assert_eq!(RotStage::of(FRESH_MIN - 1, 9), RotStage::Ripe);
    assert_eq!(RotStage::of(FRESH_MIN, 0), RotStage::Fresh);
    assert_eq!(RotStage::of(REMAINS_CAP, 9), RotStage::Fresh);
}

#[test]
fn deposits_cap_and_ledger() {
    let mut decay = bare();
    assert_eq!(decay.deposit(pt(5, 5), FOOD_SCRAPS), FOOD_SCRAPS);
    assert_eq!(decay.deposit(pt(5, 5), PREY_CARCASS), PREY_CARCASS);
    // 16 + 44 = 60; only 12 more fit under the cap.
    assert_eq!(decay.deposit(pt(5, 5), PREY_CARCASS), 12);
    assert_eq!(decay.remains_at(pt(5, 5)), REMAINS_CAP);
    assert_eq!(decay.deposit(pt(5, 5), 10), 0);
    assert_eq!(decay.deposit(pt(99, 99), 10), 0);
    assert_eq!(decay.deposits, 3);
    assert_eq!(
        decay.deposited_mass,
        u32::from(REMAINS_CAP)
    );
}

#[test]
fn rot_rate_reads_the_microclimate() {
    // Warm, damp, vegetated, raining: fast.
    let fast = rot_rate(26, 1, 9, Front::Rain, 2, false);
    // Cold, dry, bare, frost front: stalled.
    let slow = rot_rate(-4, 0, 0, Front::Frost, 1, false);
    assert_eq!(fast, 3, "fast={fast}");
    assert_eq!(slow, 0);
    // Deep water pickles; frozen water stops entirely.
    assert!(
        rot_rate(26, 4, 0, Front::Clear, 1, false)
            < rot_rate(26, 1, 0, Front::Clear, 1, false)
    );
    assert_eq!(rot_rate(26, 1, 9, Front::Rain, 3, true), 0);
    // Fronts: rain feeds, frost stalls, intensity deepens.
    assert!(front_rot(Front::Rain, 3) > front_rot(Front::Rain, 1));
    assert!(front_rot(Front::Frost, 3) < 0);
    assert!(front_rot(Front::Storm, 1) > front_rot(Front::Clear, 1));
}

#[test]
fn carcass_rots_into_fertility() {
    let mut decay = bare();
    decay.deposit(pt(20, 10), PREY_CARCASS);
    let before = decay.fertility_at(pt(20, 10));
    run(&mut decay, 800, Front::Rain, 26, 6, 1);
    assert_eq!(decay.remains_at(pt(20, 10)), 0);
    assert!(decay.rotted_mass >= u32::from(PREY_CARCASS));
    assert!(decay.fertility_at(pt(20, 10)) > before);
    assert!(decay.fertility_made > 0);
    assert_eq!(decay.stage_at(pt(20, 10)), RotStage::Humus);
}

#[test]
fn frost_preserves_the_dead() {
    let mut decay = bare();
    decay.deposit(pt(20, 10), PREY_CARCASS);
    run(&mut decay, 800, Front::Frost, -6, 0, 0);
    // Cold bare ground barely touches a carcass.
    assert!(decay.remains_at(pt(20, 10)) >= PREY_CARCASS - 4);
    assert_eq!(decay.fertility_made, 0);
}

#[test]
fn fertility_spills_to_neighbours_at_cap() {
    let mut decay = bare();
    // Saturate the centre, then rot a full pile on it.
    let idx = 10 * 40 + 20;
    decay.fertility[idx] = 9;
    decay.deposit(pt(20, 10), REMAINS_CAP);
    run(&mut decay, 1200, Front::Rain, 28, 9, 1);
    // Still rich after two fade steps; the excess spilled.
    assert!(decay.fertility_at(pt(20, 10)) >= RICH_MIN);
    let neighbour_rich = [
        pt(21, 10),
        pt(19, 10),
        pt(20, 11),
        pt(20, 9),
    ]
    .iter()
    .any(|point| decay.fertility_at(*point) > 0);
    assert!(neighbour_rich, "richness should spread");
}

#[test]
fn stench_peaks_ripe_and_warm() {
    assert_eq!(stench_of(FRESH_MIN, 30), 0, "fresh is quiet");
    assert_eq!(stench_of(RIPE_MIN - 1, 30), 0, "bones are done");
    assert_eq!(stench_of(30, 10), 0, "cold carrion is quiet");
    let warm = stench_of(30, 26);
    assert!(warm >= STENCH_MIN, "warm={warm}");
    assert!(stench_of(42, 34) > warm);
    assert!(stench_of(42, 60) <= 18, "stench is capped");
}

#[test]
fn stench_warning_fires_once_per_cooldown() {
    let mut decay = bare();
    decay.deposit(pt(20, 10), 34);
    let events = run(&mut decay, 60, Front::Clear, 30, 0, 0);
    let warnings = events
        .iter()
        .filter(|event| {
            matches!(event, DecayEvent::StenchWarning { .. })
        })
        .count();
    assert_eq!(warnings, 1);
    assert!(decay.stench_ticks > 0);
    assert_eq!(decay.head_stage, RotStage::Ripe);
}

#[test]
fn harvest_pays_and_spends_soil() {
    let mut decay = bare();
    let idx = 10 * 40 + 20;
    decay.fertility[idx] = 3;
    assert_eq!(decay.note_eat(pt(20, 10)), None, "poor soil");
    decay.fertility[idx] = 7;
    let (fertility, points) =
        decay.note_eat(pt(20, 10)).expect("rich soil pays");
    assert_eq!(fertility, 7);
    assert_eq!(points, 14);
    assert_eq!(decay.fertility_at(pt(20, 10)), 4);
    assert_eq!(decay.harvests, 1);
    assert_eq!(decay.harvest_points, 14);
    // Cap holds at the richest soil.
    decay.fertility[idx] = 9;
    let (_, points) = decay.note_eat(pt(20, 10)).expect("pays");
    assert_eq!(points, HARVEST_BONUS_CAP);
}

#[test]
fn prey_read_the_ground() {
    let mut decay = bare();
    let rich = 10 * 40 + 10;
    decay.fertility[rich] = 9;
    decay.deposit(pt(30, 10), 30);
    assert!(decay.ground_score_at(pt(10, 10)) >= 12);
    assert!(decay.ground_score_at(pt(30, 10)) < 0);
    assert_eq!(decay.ground_score_at(pt(20, 5)), 0);
}

#[test]
fn litter_seeding_is_deterministic() {
    let density = vec![8u8; 40 * 20];
    let depth = vec![0u8; 40 * 20];
    let moisture = vec![6u8; 40 * 20];
    let mut first = DecayEngine::default();
    first.reset(42, 40, 20);
    first.ensure(42, 40, 20, &density, &depth, &moisture);
    let mut second = DecayEngine::default();
    second.reset(42, 40, 20);
    second.ensure(42, 40, 20, &density, &depth, &moisture);
    assert_eq!(first.remains, second.remains);
    assert_eq!(first.fertility, second.fertility);
    assert!(first.total_remains() > 0, "forest floor litter");
    assert!(first.mean_fertility_x10() > 0);
    // No litter in open water.
    let wet = vec![2u8; 40 * 20];
    let mut lake = DecayEngine::default();
    lake.reset(42, 40, 20);
    lake.ensure(42, 40, 20, &density, &wet, &moisture);
    assert_eq!(lake.total_remains(), 0);
}

#[test]
fn rich_ground_milestone_announces_once() {
    let mut decay = bare();
    for x in 5..12u16 {
        let idx = 5 * 40 + usize::from(x);
        decay.fertility[idx] = RICH_MIN;
    }
    let events = run(&mut decay, 30, Front::Clear, 20, 0, 0);
    let rich = events
        .iter()
        .filter(|event| {
            matches!(event, DecayEvent::RichGround { .. })
        })
        .count();
    assert_eq!(rich, 1);
    assert!(decay.rich_cells() >= 7);
}

#[test]
fn fertility_fades_without_renewal() {
    let mut decay = bare();
    let idx = 10 * 40 + 20;
    decay.fertility[idx] = 8;
    run(&mut decay, 1000, Front::Clear, 18, 0, 0);
    assert!(decay.fertility_at(pt(20, 10)) < 8);
}

#[test]
fn glyphs_and_hud_read_the_ground() {
    let mut decay = bare();
    decay.deposit(pt(5, 5), PREY_CARCASS);
    assert_eq!(decay.glyph_at(pt(5, 5)), Some('✚'));
    decay.deposit(pt(6, 5), 30);
    assert_eq!(decay.glyph_at(pt(6, 5)), Some('♨'));
    let idx = 5 * 40 + 7;
    decay.fertility[idx] = 8;
    assert_eq!(decay.glyph_at(pt(7, 5)), Some('✿'));
    assert_eq!(decay.glyph_at(pt(30, 15)), None);
    run(&mut decay, 8, Front::Clear, 20, 0, 0);
    assert!(decay.hud_label().contains("[,]"));
    assert_ne!(decay.summary_lines(), Vec::<String>::new());
    assert!(decay.wash_at(pt(5, 5)).is_some());
}

#[test]
fn toggle_and_reset_keep_the_overlay_choice() {
    let mut decay = bare();
    assert!(decay.view);
    assert!(!decay.toggle_view());
    decay.reset(9, 40, 20);
    assert!(!decay.view, "overlay choice survives reset");
    assert!(!decay.is_generated());
    let zeros = vec![0u8; 40 * 20];
    decay.ensure(9, 40, 20, &zeros, &zeros, &zeros);
    assert!(decay.is_generated());
}

#[test]
fn game_integration_deposits_and_harvests() {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.ensure_decay();
    assert!(game.decay.is_generated());
    // Rich soil under the head pays on the eat tick and
    // takes the scraps back.
    let head = game.snake.head();
    let idx = usize::from(head.y) * 40 + usize::from(head.x);
    game.decay.fertility[idx] = 8;
    let score_before = game.score;
    game.food_eaten_session += 1;
    game.update_decay(0, 0);
    assert_eq!(game.decay.harvests, 1);
    assert!(game.score > score_before);
    assert!(game.decay.remains_at(head) >= FOOD_SCRAPS);
    assert!(game.decay.harvest_points > 0);
    // Toggle verb flips and narrates.
    let view = game.toggle_decay_view();
    assert!(!view);
    assert!(game.toggle_decay_view());
}

#[test]
fn audio_event_is_named_and_sings() {
    let event = AudioEvent::Decay {
        moment: 0,
        detail: 7,
    };
    assert_eq!(event.name(), "decay");
    for moment in 0..=3 {
        assert!(
            !AudioEvent::Decay { moment, detail: 1 }
                .notes()
                .is_empty()
        );
    }
}

#[test]
fn chronicle_records_the_harvest() {
    let mut chronicle = ChronicleEngine::default();
    let mut signals = ChronicleSignals {
        tick: 100,
        ..ChronicleSignals::default()
    };
    let _ = chronicle.observe(&signals);
    signals.tick = 200;
    signals.decay_harvests = 1;
    signals.decay_rich_made = 3;
    signals.decay_rotted = 120;
    let events = chronicle.observe(&signals);
    assert!(
        chronicle
            .beats
            .iter()
            .any(|beat| beat.kind == BeatKind::Decay)
            || !events.is_empty(),
        "harvest should leave a chronicle beat"
    );
}
