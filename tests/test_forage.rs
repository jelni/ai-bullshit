//! Forage Engine: wild patches sprout, ripen, gild, rot, and are
//! contested by rivals (see src/game/forage.rs).

use std::collections::HashSet;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, ForageCombo, ForageEngine, ForageEvent, ForagePatch, ForageSpecies,
    ForageStage, Game, GameMode, GameState, GOLDEN_TICKS, RIPE_TICKS, ROTTEN_PENALTY,
    ROTTEN_TICKS, SPROUT_HEAD_CLEARANCE, SPROUT_TICKS, Theme,
};
use snake_game::snake::{Direction, Point};

fn patch(species: ForageSpecies, age_ticks: u32) -> ForagePatch {
    ForagePatch {
        point: Point { x: 5, y: 5 },
        species,
        age_ticks,
    }
}

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = false;
    game.xp_to_next_level = u32::MAX;
    game.merchant = None;
    game.obstacles.clear();
    game.snake.body = [(10, 10), (9, 10), (8, 10)]
        .iter()
        .map(|&(x, y)| Point { x, y })
        .collect();
    game.snake.rebuild_map();
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    game.food = Point { x: 35, y: 15 };
    game.rivals.rivals.clear();
    game
}

#[test]
fn berry_lives_its_whole_life_in_order() {
    let berry = |age| patch(ForageSpecies::Berry, age).stage();
    assert_eq!(berry(0), ForageStage::Sprout);
    assert_eq!(berry(SPROUT_TICKS - 1), ForageStage::Sprout);
    assert_eq!(berry(SPROUT_TICKS), ForageStage::Ripe);
    assert_eq!(berry(SPROUT_TICKS + RIPE_TICKS - 1), ForageStage::Ripe);
    assert_eq!(berry(SPROUT_TICKS + RIPE_TICKS), ForageStage::Golden);
    assert_eq!(
        berry(SPROUT_TICKS + RIPE_TICKS + GOLDEN_TICKS),
        ForageStage::Rotten
    );
    let total = SPROUT_TICKS + RIPE_TICKS + GOLDEN_TICKS + ROTTEN_TICKS;
    assert_eq!(patch(ForageSpecies::Berry, total).ticks_left(), 0);
}

#[test]
fn species_bend_the_clock_and_the_payoff() {
    // Pepper ripens long before a truffle even sprouts fully.
    assert_eq!(patch(ForageSpecies::Pepper, 80).stage(), ForageStage::Ripe);
    assert_eq!(
        patch(ForageSpecies::Truffle, 80).stage(),
        ForageStage::Sprout
    );
    // Golden truffle is the jackpot; golden pepper pays in stamina.
    let truffle_golden = patch(ForageSpecies::Truffle, 220 + 460);
    let pepper_golden = patch(ForageSpecies::Pepper, 70 + 200);
    assert_eq!(truffle_golden.stage(), ForageStage::Golden);
    let (truffle_pts, _, combo) = truffle_golden.payoff();
    let (pepper_pts, pepper_stamina, _) = pepper_golden.payoff();
    assert!(truffle_pts > pepper_pts * 2);
    assert!(pepper_stamina > 30.0);
    assert_eq!(combo, ForageCombo::Chain);
}

#[test]
fn payoff_escalates_then_rots() {
    let ripe = patch(ForageSpecies::Berry, SPROUT_TICKS + 1);
    let golden = patch(ForageSpecies::Berry, SPROUT_TICKS + RIPE_TICKS + 1);
    let rotten = patch(
        ForageSpecies::Berry,
        SPROUT_TICKS + RIPE_TICKS + GOLDEN_TICKS + 1,
    );
    assert_eq!(ripe.payoff().2, ForageCombo::Refresh);
    assert!(golden.payoff().0 > ripe.payoff().0 * 2);
    assert_eq!(rotten.payoff(), (0, 0.0, ForageCombo::Break));
}

#[test]
fn opening_scatter_fills_the_cap_with_staggered_ages() {
    let mut engine = ForageEngine::default();
    engine.reset(7);
    let occupied = HashSet::new();
    let head = Point { x: 20, y: 10 };
    let events = engine.tick(40, 20, &occupied, head);
    assert_eq!(engine.patches.len(), ForageEngine::cap(40, 20));
    assert_eq!(events.len(), engine.patches.len());
    assert!(
        events
            .iter()
            .all(|event| matches!(event, ForageEvent::Sprouted { .. }))
    );
    // The board is alive immediately: something is already ripe.
    assert!(engine.count(ForageStage::Ripe) >= 1);
    for grown in &engine.patches {
        let clearance =
            grown.point.x.abs_diff(head.x) + grown.point.y.abs_diff(head.y);
        assert!(clearance >= SPROUT_HEAD_CLEARANCE);
        assert!(grown.point.x > 0 && grown.point.x < 39);
        assert!(grown.point.y > 0 && grown.point.y < 19);
    }
}

#[test]
fn sprouting_is_seeded_and_respects_occupied_cells() {
    let scatter = |seed| {
        let mut engine = ForageEngine::default();
        engine.reset(seed);
        let mut occupied = HashSet::new();
        for x in 1..20 {
            occupied.insert(Point { x, y: 10 });
        }
        engine.tick(40, 20, &occupied, Point { x: 20, y: 10 });
        engine.patches.clone()
    };
    assert_eq!(scatter(99), scatter(99));
    assert_ne!(scatter(99), scatter(100));
    for grown in scatter(99) {
        assert!(grown.point.y != 10 || grown.point.x >= 20);
    }
}

#[test]
fn golden_and_rotten_turns_are_announced_and_wither() {
    let mut engine = ForageEngine::default();
    engine.reset(3);
    engine.seeded = true;
    engine.spawn_cooldown = u32::MAX;
    engine.patches.push(patch(
        ForageSpecies::Berry,
        SPROUT_TICKS + RIPE_TICKS - 1,
    ));
    let occupied = HashSet::new();
    let head = Point { x: 30, y: 15 };
    let events = engine.tick(40, 20, &occupied, head);
    assert!(matches!(events[0], ForageEvent::TurnedGolden { .. }));

    engine.patches[0].age_ticks = SPROUT_TICKS + RIPE_TICKS + GOLDEN_TICKS - 1;
    let events = engine.tick(40, 20, &occupied, head);
    assert!(matches!(events[0], ForageEvent::TurnedRotten { .. }));

    engine.patches[0].age_ticks =
        SPROUT_TICKS + RIPE_TICKS + GOLDEN_TICKS + ROTTEN_TICKS - 1;
    let events = engine.tick(40, 20, &occupied, head);
    assert!(matches!(events[0], ForageEvent::Withered { .. }));
    assert!(engine.patches.is_empty());
    assert_eq!(engine.withered, 1);
}

#[test]
fn golden_streak_pays_and_rotten_breaks_it() {
    let mut engine = ForageEngine::default();
    engine.seeded = true;
    let golden_age = SPROUT_TICKS + RIPE_TICKS + 1;
    let mut first_points = 0;
    for round in 0..3u16 {
        engine.patches.push(ForagePatch {
            point: Point { x: 5 + round, y: 5 },
            species: ForageSpecies::Berry,
            age_ticks: golden_age,
        });
        let harvest = engine
            .harvest_at(Point { x: 5 + round, y: 5 })
            .expect("golden patch harvested");
        assert_eq!(harvest.golden_streak, u32::from(round) + 1);
        if round == 0 {
            first_points = harvest.points;
        } else {
            assert!(harvest.points > first_points);
        }
    }
    assert_eq!(engine.best_golden_streak, 3);

    engine.patches.push(patch(
        ForageSpecies::Berry,
        SPROUT_TICKS + RIPE_TICKS + GOLDEN_TICKS + 1,
    ));
    let rotten = engine.harvest_at(Point { x: 5, y: 5 }).expect("rotten");
    assert_eq!(rotten.points, 0);
    assert_eq!(engine.golden_streak, 0);
    assert_eq!(engine.eaten_rotten, 1);
}

#[test]
fn rivals_steal_ripe_and_golden_but_not_sprouts_or_rot() {
    let mut engine = ForageEngine::default();
    engine.seeded = true;
    engine.patches.push(patch(ForageSpecies::Berry, 0));
    assert!(engine.rival_steal_at(Point { x: 5, y: 5 }).is_none());
    engine.patches[0].age_ticks = SPROUT_TICKS + 1;
    let (_, points) = engine
        .rival_steal_at(Point { x: 5, y: 5 })
        .expect("ripe stolen");
    assert!(points > 0);
    assert_eq!(engine.stolen, 1);

    engine.patches.push(patch(
        ForageSpecies::Berry,
        SPROUT_TICKS + RIPE_TICKS + GOLDEN_TICKS + 1,
    ));
    assert!(engine.rival_steal_at(Point { x: 5, y: 5 }).is_none());
}

#[test]
fn hud_and_summary_read_the_board() {
    let mut engine = ForageEngine::default();
    assert!(engine.hud_label().is_empty());
    assert!(engine.summary_lines().is_empty());
    engine.seeded = true;
    engine
        .patches
        .push(patch(ForageSpecies::Berry, SPROUT_TICKS + 1));
    engine.patches.push(ForagePatch {
        point: Point { x: 8, y: 8 },
        species: ForageSpecies::Truffle,
        age_ticks: 220 + 460,
    });
    let hud = engine.hud_label();
    assert!(hud.contains("ripe\u{d7}1"), "{hud}");
    assert!(hud.contains("\u{2726}\u{d7}1"), "{hud}");
    let _ = engine.harvest_at(Point { x: 8, y: 8 });
    assert!(engine.summary_lines()[0].contains("1 golden"));
}

#[test]
fn game_harvests_ripe_forage_for_points_stamina_and_combo_hold() {
    let mut game = playing_game();
    game.forage.seeded = true;
    game.forage.spawn_cooldown = u32::MAX;
    game.forage.patches.push(ForagePatch {
        point: Point { x: 11, y: 10 },
        species: ForageSpecies::Berry,
        age_ticks: SPROUT_TICKS + 1,
    });
    game.director.combo.chain = 4;
    game.director.combo.active = true;
    game.director.combo.ticks_since_eat = 20;
    game.momentum.stamina = 40.0;
    let score_before = game.score;
    game.update();
    assert_eq!(game.snake.head(), Point { x: 11, y: 10 });
    assert!(game.score > score_before);
    assert_eq!(game.forage.eaten_ripe, 1);
    assert!(game.momentum.stamina > 40.0);
    // Ripe holds the combo window open without adding a link.
    assert_eq!(game.director.combo.chain, 4);
    assert!(game.director.combo.ticks_since_eat <= 1);
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|event| matches!(event, AudioEvent::Forage { stage: 1 }))
    );
}

#[test]
fn game_golden_forage_chains_the_combo() {
    let mut game = playing_game();
    game.forage.seeded = true;
    game.forage.spawn_cooldown = u32::MAX;
    game.forage.patches.push(ForagePatch {
        point: Point { x: 11, y: 10 },
        species: ForageSpecies::Truffle,
        age_ticks: 220 + 460,
    });
    game.director.combo.chain = 4;
    game.director.combo.active = true;
    game.director.combo.ticks_since_eat = 0;
    game.update();
    assert_eq!(game.forage.eaten_golden, 1);
    assert_eq!(game.director.combo.chain, 5);
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|event| matches!(event, AudioEvent::Forage { stage: 2 }))
    );
}

#[test]
fn game_rotten_forage_breaks_chain_and_singes_score() {
    let mut game = playing_game();
    game.forage.seeded = true;
    game.forage.spawn_cooldown = u32::MAX;
    game.forage.patches.push(ForagePatch {
        point: Point { x: 11, y: 10 },
        species: ForageSpecies::Berry,
        age_ticks: SPROUT_TICKS + RIPE_TICKS + GOLDEN_TICKS + 1,
    });
    game.score = 100;
    game.director.combo.chain = 6;
    game.director.combo.active = true;
    game.update();
    assert_eq!(game.forage.eaten_rotten, 1);
    assert_eq!(game.score, 100 - ROTTEN_PENALTY);
    assert!(!game.director.combo.active);
    assert_eq!(game.combo, 0);
}

#[test]
fn game_scatters_forage_on_the_first_playing_tick() {
    let mut game = playing_game();
    assert!(game.forage.patches.is_empty());
    game.update();
    assert_eq!(
        game.forage.patches.len(),
        ForageEngine::cap(game.width, game.height)
    );
    assert!(!game.forage.hud_label().is_empty());
}

#[test]
fn forage_audio_climbs_with_ripeness_and_sours_when_rotten() {
    let sprout = AudioEvent::Forage { stage: 0 }.notes();
    let golden = AudioEvent::Forage { stage: 2 }.notes();
    let rotten = AudioEvent::Forage { stage: 3 }.notes();
    assert!(golden.len() > sprout.len());
    assert!(golden.iter().any(|note| note.midi > 100.0));
    assert!(rotten.iter().all(|note| note.midi < 70.0));
    assert_eq!(AudioEvent::Forage { stage: 2 }.name(), "forage");
}
