//! Living Arena: phase escalation, telegraphed wall patterns, and the
//! flood-fill fairness guarantee. Regression target: playtest runs hit
//! the 20k-tick cap alive because the board never changed or escalated.

use std::collections::HashSet;

use rand::SeedableRng;
use snake_game::game::arena::{
    FIRST_PHASE_FOOD, TELEGRAPH_TICKS, generate_pattern, layout_is_fair,
};
use snake_game::game::{ArenaDirector, ArenaPattern, Difficulty, Game, GameMode, GameState, Theme};
use snake_game::snake::Point;

fn seeded_game(mode: GameMode) -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.mode = mode;
    game.reset();
    game.state = GameState::Playing;
    game
}

#[test]
fn every_pattern_generates_bounded_interior_cells() {
    for pattern in ArenaPattern::ALL {
        for phase in [1, 3, 6, 12] {
            let mut rng = rand::rngs::StdRng::seed_from_u64(phase.into());
            let cells = generate_pattern(pattern, 40, 20, phase, &mut rng);
            assert!(
                cells.len() >= 6,
                "{pattern:?} phase {phase} too sparse: {}",
                cells.len()
            );
            assert!(
                cells.len() <= 40 * 20 * 14 / 100,
                "{pattern:?} phase {phase} over cap: {}",
                cells.len()
            );
            for cell in &cells {
                assert!(
                    cell.x >= 2 && cell.y >= 2 && cell.x < 38 && cell.y < 18,
                    "{pattern:?} cell {cell:?} off interior"
                );
            }
            let unique: HashSet<_> = cells.iter().collect();
            assert_eq!(unique.len(), cells.len(), "{pattern:?} has duplicates");
        }
    }
}

#[test]
fn patterns_cycle_by_phase() {
    assert_eq!(ArenaPattern::for_phase(1), ArenaPattern::Pillars);
    assert_eq!(ArenaPattern::for_phase(6), ArenaPattern::Checker);
    assert_eq!(ArenaPattern::for_phase(7), ArenaPattern::Pillars);
}

#[test]
fn tiny_boards_get_no_arena() {
    let mut rng = rand::rngs::StdRng::seed_from_u64(1);
    assert!(generate_pattern(ArenaPattern::Fort, 10, 8, 3, &mut rng).is_empty());
}

#[test]
fn fairness_rejects_sealed_food_and_accepts_open_board() {
    let head = Point { x: 5, y: 5 };
    let food = Point { x: 30, y: 10 };
    let body: HashSet<Point> = [head].into_iter().collect();
    assert!(layout_is_fair(40, 20, &HashSet::new(), &body, head, food));
    // A full vertical wall seals the food away.
    let wall: HashSet<Point> = (1..19).map(|y| Point { x: 20, y }).collect();
    assert!(!layout_is_fair(40, 20, &wall, &body, head, food));
    // The same wall with a gate is fair again.
    let mut gated = wall.clone();
    gated.remove(&Point { x: 20, y: 10 });
    assert!(layout_is_fair(40, 20, &gated, &body, head, food));
}

#[test]
fn director_defaults_and_hud() {
    let mut arena = ArenaDirector::default();
    assert_eq!(arena.phase, 0);
    assert_eq!(arena.next_phase_food, FIRST_PHASE_FOOD);
    assert_eq!(arena.hud_label(), None);
    arena.phase = 2;
    arena.pattern = Some(ArenaPattern::Gates);
    assert_eq!(arena.hud_label().as_deref(), Some("Arena P2 Gates"));
    arena.telegraph = vec![Point { x: 3, y: 3 }];
    assert_eq!(arena.hud_label().as_deref(), Some("Arena shifting: Gates"));
    arena.reset();
    assert_eq!(arena.phase, 0);
    assert!(!arena.is_telegraphing());
}

#[test]
fn authored_and_shared_modes_are_excluded() {
    for mode in [
        GameMode::Campaign,
        GameMode::Maze,
        GameMode::PacMan,
        GameMode::LocalMultiplayer,
        GameMode::BattleRoyale,
        GameMode::Sandbox,
    ] {
        assert!(!ArenaDirector::mode_supported(mode), "{mode:?}");
    }
    for mode in [
        GameMode::SinglePlayer,
        GameMode::CrackSealer,
        GameMode::Survival,
        GameMode::Chaos,
    ] {
        assert!(ArenaDirector::mode_supported(mode), "{mode:?}");
    }
}

#[test]
fn eating_threshold_telegraphs_then_walls_rise_fairly() {
    let mut game = seeded_game(GameMode::SinglePlayer);
    game.food_eaten_session = FIRST_PHASE_FOOD;
    game.update();
    assert_eq!(game.arena.phase, 1);
    assert!(game.arena.is_telegraphing(), "shift must telegraph first");
    assert_eq!(game.arena.telegraph_ticks, TELEGRAPH_TICKS);
    // Telegraph cells are not lethal yet.
    for cell in &game.arena.telegraph {
        assert!(!game.obstacles.contains(cell));
    }
    // Fast-forward the telegraph; walls rise into the shared obstacle set.
    game.arena.telegraph_ticks = 1;
    game.update();
    assert!(!game.arena.is_telegraphing());
    assert_eq!(game.arena.shifts, 1);
    assert!(!game.arena.walls.is_empty(), "walls must actually rise");
    for wall in &game.arena.walls {
        assert!(game.obstacles.contains(wall));
        assert!(!game.snake.body_map.contains_key(wall));
        assert_ne!(*wall, game.food);
    }
    // The fairness guarantee held: food is still reachable.
    let body: HashSet<Point> = game.snake.body.iter().copied().collect();
    assert!(layout_is_fair(
        game.width,
        game.height,
        &game.obstacles,
        &body,
        game.snake.head(),
        game.food
    ));
}

#[test]
fn next_shift_retracts_previous_walls() {
    let mut game = seeded_game(GameMode::SinglePlayer);
    game.food_eaten_session = FIRST_PHASE_FOOD;
    game.update();
    game.arena.telegraph_ticks = 1;
    game.update();
    let first_walls = game.arena.walls.clone();
    assert!(!first_walls.is_empty());
    // Cross the next threshold: old walls retract as the new pattern
    // telegraphs.
    game.food_eaten_session = game.arena.next_phase_food;
    game.update();
    assert_eq!(game.arena.phase, 2);
    assert!(game.arena.walls.is_empty());
    for wall in &first_walls {
        assert!(
            !game.obstacles.contains(wall),
            "retracted wall {wall:?} still lethal"
        );
    }
}

#[test]
fn excluded_mode_never_shifts() {
    let mut game = seeded_game(GameMode::Maze);
    game.food_eaten_session = FIRST_PHASE_FOOD + 50;
    for _ in 0..40 {
        game.state = GameState::Playing;
        game.update();
    }
    assert_eq!(game.arena.phase, 0);
    assert!(game.arena.walls.is_empty());
}

#[test]
fn arena_state_roundtrips_through_serde() {
    let mut arena = ArenaDirector::default();
    arena.phase = 3;
    arena.pattern = Some(ArenaPattern::Fort);
    arena.walls.insert(Point { x: 4, y: 4 });
    arena.shifts = 2;
    arena.cells_raised = 37;
    let json = serde_json::to_string(&arena).expect("serialize");
    let back: ArenaDirector = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.phase, 3);
    assert_eq!(back.pattern, Some(ArenaPattern::Fort));
    assert!(back.walls.contains(&Point { x: 4, y: 4 }));
    assert_eq!(back.cells_raised, 37);
}

#[test]
fn arena_shift_has_a_voice() {
    let event = snake_game::audio::AudioEvent::ArenaShift;
    assert_eq!(event.name(), "arena-shift");
    assert!(!event.notes().is_empty());
    let pcm = event.render();
    assert!(pcm.peak() > 0.05, "arena shift must be audible");
    assert!(pcm.peak() <= 1.0, "arena shift must not clip");
}

#[test]
fn wormhole_boss_does_not_duplicate_each_tick() {
    // Regression: the Wormhole branch pushed itself into next_bosses and
    // the shared push after the kind chain pushed it again, doubling the
    // boss count every tick (16 -> 2048 in 7 ticks) until the game froze.
    // Exposed when arena RNG consumption changed a boss-kind roll.
    let mut game = seeded_game(GameMode::SinglePlayer);
    game.bosses.push(snake_game::game::Boss {
        position: Point { x: 30, y: 5 },
        health: 5,
        max_health: 5,
        move_timer: 0,
        shoot_timer: 0,
        kind: snake_game::game::BossType::Wormhole,
        state_timer: 0,
    });
    for _ in 0..30 {
        game.state = GameState::Playing;
        game.update();
        assert_eq!(game.bosses.len(), 1, "wormhole duplicated");
    }
}
