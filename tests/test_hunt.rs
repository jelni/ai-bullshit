//! Hunt Engine: living prey that graze, flee, and tire (see
//! `src/game/hunt.rs`). Regression context: playtest SinglePlayer
//! seed 1's food paid 136 of 2336 points and seed 7 went 405
//! ticks between foods — eating was static and worthless.

use std::collections::HashSet;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, Game, GameMode, GameState, HuntEngine, HuntEvent, Prey,
    PreyMood, PreySpecies, Theme,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn engine_with(prey: Vec<Prey>) -> HuntEngine {
    let mut hunt = HuntEngine::default();
    hunt.reset(42);
    hunt.prey = prey;
    hunt.seeded = true;
    hunt
}

fn tick(hunt: &mut HuntEngine, predators: &[Point]) -> Vec<HuntEvent> {
    let occupied = HashSet::new();
    hunt.tick(40, 20, &occupied, predators, predators[0])
}

#[test]
fn species_bend_speed_senses_and_payoff() {
    assert!(PreySpecies::Mouse.flee_period() > PreySpecies::Hare.flee_period());
    assert_eq!(PreySpecies::Hare.flee_period(), 1);
    assert!(PreySpecies::Fawn.sense_radius() > PreySpecies::Mouse.sense_radius());
    assert!(PreySpecies::Fawn.base_points() > PreySpecies::Hare.base_points());
    assert!(PreySpecies::Hare.base_points() > PreySpecies::Mouse.base_points());
    assert_ne!(PreySpecies::Mouse.glyph(), PreySpecies::Hare.glyph());
    assert_ne!(PreySpecies::Hare.glyph(), PreySpecies::Fawn.glyph());
}

#[test]
fn cap_scales_with_board_area() {
    assert_eq!(HuntEngine::cap(40, 20), 3);
    assert_eq!(HuntEngine::cap(10, 10), 2);
    assert_eq!(HuntEngine::cap(100, 100), 5);
}

#[test]
fn mood_follows_distance_and_stamina() {
    let hare = PreySpecies::Hare;
    assert_eq!(HuntEngine::mood_for(hare, 20, 100.0), PreyMood::Grazing);
    assert_eq!(
        HuntEngine::mood_for(hare, hare.sense_radius(), 100.0),
        PreyMood::Alert
    );
    assert_eq!(
        HuntEngine::mood_for(hare, hare.flee_radius(), 100.0),
        PreyMood::Fleeing
    );
    assert_eq!(
        HuntEngine::mood_for(hare, hare.flee_radius(), 0.0),
        PreyMood::Winded
    );
}

#[test]
fn grazing_prey_fattens_up_to_the_cap() {
    let mut fawn = Prey::new(pt(10, 10), PreySpecies::Fawn);
    assert_eq!(fawn.fat_points(), 0);
    fawn.age_ticks = 500;
    assert_eq!(fawn.fat_points(), 40);
    fawn.age_ticks = 100_000;
    assert_eq!(fawn.fat_points(), PreySpecies::Fawn.fat_cap());
    assert!(fawn.plumpness() > Prey::new(pt(1, 1), PreySpecies::Fawn).plumpness());
}

#[test]
fn catch_points_scale_with_fat_chase_and_winded() {
    let mut hare = Prey::new(pt(10, 10), PreySpecies::Hare);
    let plain = hare.catch_points();
    assert_eq!(plain, PreySpecies::Hare.base_points());
    hare.age_ticks = 500;
    hare.flee_ticks = 40;
    assert!(hare.catch_points() > plain + 10);
    hare.mood = 3;
    let winded = hare.catch_points();
    hare.mood = 2;
    assert!(winded > hare.catch_points());
    // Chase bonus is capped.
    hare.flee_ticks = 100_000;
    hare.age_ticks = 100_000;
    let maxed = hare.catch_points();
    assert!(
        maxed
            <= PreySpecies::Hare.base_points()
                + PreySpecies::Hare.fat_cap()
                + snake_game::game::HUNT_CHASE_BONUS_CAP
    );
}

#[test]
fn opening_scatter_stocks_the_board_away_from_the_head() {
    let mut hunt = HuntEngine::default();
    hunt.reset(7);
    let head = pt(20, 10);
    let events = tick(&mut hunt, &[head]);
    assert_eq!(hunt.prey.len(), 3);
    assert_eq!(hunt.spawned, 3);
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, HuntEvent::Spawned { .. }))
            .count(),
        3
    );
    for prey in &hunt.prey {
        let clearance =
            prey.point.x.abs_diff(head.x) + prey.point.y.abs_diff(head.y);
        assert!(clearance >= snake_game::game::HUNT_SPAWN_HEAD_CLEARANCE);
        assert!(prey.point.x > 0 && prey.point.x < 39);
        assert!(prey.point.y > 0 && prey.point.y < 19);
    }
}

#[test]
fn seeded_spawns_are_deterministic() {
    let mut a = HuntEngine::default();
    a.reset(99);
    let mut b = HuntEngine::default();
    b.reset(99);
    tick(&mut a, &[pt(20, 10)]);
    tick(&mut b, &[pt(20, 10)]);
    assert_eq!(a.prey, b.prey);
}

#[test]
fn prey_bolts_away_from_a_close_predator() {
    let hare = Prey::new(pt(20, 10), PreySpecies::Hare);
    let mut hunt = engine_with(vec![hare]);
    // Predator three cells west: inside flee radius.
    let events = tick(&mut hunt, &[pt(17, 10)]);
    let prey = hunt.prey[0];
    assert_eq!(prey.mood(), PreyMood::Fleeing);
    assert!(prey.point.x > 20, "hare ran east, away: {:?}", prey.point);
    assert!(prey.stamina < 100.0, "fleeing drains stamina");
    assert_eq!(prey.flee_ticks, 1);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, HuntEvent::Bolted { .. }))
    );
}

#[test]
fn grazing_prey_recovers_stamina_and_ages() {
    let mut mouse = Prey::new(pt(5, 5), PreySpecies::Mouse);
    mouse.stamina = 40.0;
    let mut hunt = engine_with(vec![mouse]);
    tick(&mut hunt, &[pt(35, 15)]);
    let prey = hunt.prey[0];
    assert_eq!(prey.mood(), PreyMood::Grazing);
    assert!(prey.stamina > 40.0);
    assert_eq!(prey.age_ticks, 1);
}

#[test]
fn exhausted_prey_goes_winded_and_staggers() {
    let mut hare = Prey::new(pt(20, 10), PreySpecies::Hare);
    hare.stamina = 1.0;
    hare.mood = 2;
    let mut hunt = engine_with(vec![hare]);
    // First tick: flees and spends its last stamina.
    tick(&mut hunt, &[pt(17, 10)]);
    assert_eq!(hunt.prey[0].stamina, 0.0);
    // Second tick: winded, announced, and slower than fleeing.
    let events = tick(&mut hunt, &[pt(17, 10)]);
    assert_eq!(hunt.prey[0].mood(), PreyMood::Winded);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, HuntEvent::Winded { .. }))
    );
    assert!(
        HuntEngine::move_period(PreySpecies::Hare, PreyMood::Winded)
            > HuntEngine::move_period(PreySpecies::Hare, PreyMood::Fleeing)
    );
}

#[test]
fn prey_never_enters_blocked_cells_or_the_border() {
    let hare = Prey::new(pt(2, 2), PreySpecies::Hare);
    let mut hunt = engine_with(vec![hare]);
    let mut occupied = HashSet::new();
    occupied.insert(pt(3, 2));
    occupied.insert(pt(2, 3));
    occupied.insert(pt(1, 2));
    occupied.insert(pt(2, 1));
    // Predator adjacent: every escape except staying is blocked
    // or border, so the hare must hold its cell.
    hunt.tick(40, 20, &occupied, &[pt(2, 5)], pt(2, 5));
    assert_eq!(hunt.prey[0].point, pt(2, 2));
}

#[test]
fn player_catch_pays_and_tracks_the_streak() {
    let mouse = Prey::new(pt(10, 10), PreySpecies::Mouse);
    let hare = Prey::new(pt(12, 10), PreySpecies::Hare);
    let mut hunt = engine_with(vec![mouse, hare]);
    let catch = hunt.catch_at(pt(10, 10)).expect("mouse caught");
    assert_eq!(catch.points, PreySpecies::Mouse.base_points());
    assert_eq!(catch.streak, 1);
    assert_eq!(hunt.caught_mouse, 1);
    let catch = hunt.catch_at(pt(12, 10)).expect("hare caught");
    assert_eq!(catch.streak, 2);
    assert_eq!(hunt.best_streak, 2);
    assert_eq!(hunt.caught, 2);
    assert!(hunt.prey.is_empty());
    assert!(hunt.catch_at(pt(12, 10)).is_none());
}

#[test]
fn rival_catch_banks_points_and_breaks_the_streak() {
    let fawn = Prey::new(pt(10, 10), PreySpecies::Fawn);
    let mut hunt = engine_with(vec![fawn]);
    hunt.streak = 3;
    let (prey, points) = hunt.rival_catch_at(pt(10, 10)).expect("fawn taken");
    assert_eq!(prey.species, PreySpecies::Fawn);
    assert_eq!(points, PreySpecies::Fawn.base_points());
    assert_eq!(hunt.stolen, 1);
    assert_eq!(hunt.streak, 0);
}

#[test]
fn restock_waits_for_the_cooldown() {
    let mut hunt = engine_with(vec![]);
    tick(&mut hunt, &[pt(20, 10)]);
    assert_eq!(hunt.prey.len(), 1, "one restock per cooldown");
    tick(&mut hunt, &[pt(20, 10)]);
    assert_eq!(hunt.prey.len(), 1, "cooldown holds the next spawn");
}

#[test]
fn hud_label_names_nearest_prey_and_marker_state() {
    let hare = Prey::new(pt(24, 10), PreySpecies::Hare);
    let mut hunt = engine_with(vec![hare]);
    let label = hunt.hud_label(pt(20, 10));
    assert!(label.contains("hare"), "{label}");
    assert!(label.contains("[H]"), "{label}");
    hunt.toggle_markers();
    assert!(hunt.hud_label(pt(20, 10)).contains("off"));
    let empty = engine_with(vec![]);
    assert!(empty.hud_label(pt(20, 10)).contains("no prey"));
}

#[test]
fn summary_and_rank_reflect_the_hunt() {
    let mut hunt = engine_with(vec![]);
    assert!(hunt.summary_lines().is_empty());
    hunt.spawned = 5;
    hunt.caught = 4;
    hunt.caught_fawn = 1;
    hunt.points_total = 200;
    let lines = hunt.summary_lines();
    assert!(lines[0].contains("Fawn Hunter"), "{lines:?}");
    assert!(lines[0].contains("200 pts"), "{lines:?}");
}

#[test]
fn reset_keeps_marker_preference() {
    let mut hunt = HuntEngine::default();
    hunt.toggle_markers();
    hunt.reset(1);
    assert!(!hunt.markers);
    assert!(hunt.prey.is_empty());
    assert_eq!(hunt.caught, 0);
}

#[test]
fn mode_support_matches_the_arena_set() {
    assert!(HuntEngine::mode_supported(GameMode::SinglePlayer));
    assert_eq!(
        HuntEngine::mode_supported(GameMode::SinglePlayer),
        snake_game::game::Territory::mode_supported(GameMode::SinglePlayer)
    );
}

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(1);
    game.reset();
    game.state = GameState::Playing;
    game
}

#[test]
fn game_stocks_prey_and_catch_pays_grows_and_sounds() {
    let mut game = playing_game();
    game.update();
    assert!(!game.hunt.prey.is_empty(), "board is stocked");
    // Stage a mouse on the cell the head moves onto next tick:
    // the catch resolves in the hunt tick after movement.
    let head = game.snake.head();
    let next = match game.snake.direction {
        snake_game::snake::Direction::Up => pt(head.x, head.y - 1),
        snake_game::snake::Direction::Down => pt(head.x, head.y + 1),
        snake_game::snake::Direction::Left => pt(head.x - 1, head.y),
        snake_game::snake::Direction::Right => pt(head.x + 1, head.y),
    };
    game.hunt.prey = vec![Prey::new(next, PreySpecies::Mouse)];
    game.hunt.seeded = true;
    let score_before = game.score;
    let len_before = game.snake.body.len();
    game.drain_audio_events();
    game.update();
    assert_eq!(game.hunt.caught, 1);
    assert!(game.score >= score_before + PreySpecies::Mouse.base_points());
    assert!(game.snake.body.len() > len_before, "a feast grows the snake");
    let events = game.drain_audio_events();
    assert!(
        events.iter().any(|event| matches!(
            event,
            AudioEvent::Hunt { moment: 3, .. }
        )),
        "catch sound emitted: {events:?}"
    );
}

#[test]
fn toggle_markers_announces_and_sounds() {
    let mut game = playing_game();
    game.drain_audio_events();
    assert!(!game.toggle_hunt_markers());
    assert!(game.toggle_hunt_markers());
    let events = game.drain_audio_events();
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, AudioEvent::Hunt { moment: 0, .. }))
            .count(),
        2
    );
}

#[test]
fn hunt_state_round_trips_through_serde() {
    let mut hunt = engine_with(vec![Prey::new(pt(9, 9), PreySpecies::Fawn)]);
    hunt.caught = 2;
    hunt.points_total = 123;
    let json = serde_json::to_string(&hunt).expect("serialize");
    let back: HuntEngine = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.caught, 2);
    assert_eq!(back.points_total, 123);
    assert_eq!(back.prey.len(), 1);
    // Old saves without hunt fields default cleanly.
    let old: HuntEngine = serde_json::from_str("{}").expect("default");
    assert!(old.prey.is_empty());
    assert!(old.markers);
}
