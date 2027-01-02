//! Sightlines: eyes need a clear line (see
//! `src/game/sightline.rs`). Regression context (2027-01-02
//! playtest, `SinglePlayer` seeds 1-5): arena shifts raised
//! 35-57 wall cells in the long runs, yet prey bolted from
//! heads behind walls and coils exactly as in the open, a
//! searching boss reacquired heads it could not see, and
//! hunt rings drew perfect circles through solid matter.

use std::collections::HashSet;

use snake_game::game::{
    Boss, BossScent, BossScentEvent, BossType, Difficulty, Game,
    GameMode, GameState, HuntEngine, Prey, PreyMood, PreySpecies,
    Sight, Theme, line_cells, sight_between,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn playing_game() -> Game {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game
}

#[test]
fn line_cells_are_supercover_and_symmetric() {
    // Straight line: intermediates only, endpoints excluded.
    assert_eq!(
        line_cells(pt(2, 2), pt(6, 2)),
        vec![pt(3, 2), pt(4, 2), pt(5, 2)]
    );
    // Orthogonally adjacent cells have nothing between
    // them; diagonally adjacent cells touch both corner
    // cells, so a corner pinch blocks the diagonal.
    assert_eq!(line_cells(pt(2, 2), pt(3, 2)), Vec::new());
    assert_eq!(
        line_cells(pt(2, 2), pt(3, 3)),
        vec![pt(3, 2), pt(2, 3)]
    );
    // A diagonal threads corners: both side cells count, so
    // a diagonal gap between two walls is not a window.
    let diagonal = line_cells(pt(2, 2), pt(5, 5));
    for cell in [pt(3, 2), pt(2, 3), pt(3, 3), pt(4, 3), pt(3, 4), pt(4, 4)] {
        assert!(diagonal.contains(&cell), "missing {cell:?}");
    }
    // Symmetry: same cell set either direction.
    let forward: HashSet<Point> =
        line_cells(pt(3, 4), pt(17, 13)).into_iter().collect();
    let backward: HashSet<Point> =
        line_cells(pt(17, 13), pt(3, 4)).into_iter().collect();
    assert_eq!(forward, backward);
}

#[test]
fn sight_between_reports_the_first_blocker() {
    let walls: HashSet<Point> = [pt(5, 5), pt(7, 5)].into();
    let blocked = |point| walls.contains(&point);
    assert_eq!(
        sight_between(pt(2, 5), pt(10, 5), &blocked),
        Sight::Blocked(pt(5, 5))
    );
    assert_eq!(
        sight_between(pt(2, 6), pt(10, 6), &blocked),
        Sight::Clear
    );
    // A wall on the target cell itself does not hide it.
    assert_eq!(
        sight_between(pt(2, 5), pt(5, 5), &blocked),
        Sight::Clear
    );
}

#[test]
fn board_blockers_include_walls_and_own_coils() {
    let mut game = playing_game();
    let head = game.snake.head();
    // Wall column two cells ahead of the head.
    for y in head.y.saturating_sub(3)..=head.y.saturating_add(3) {
        game.obstacles.insert(pt(head.x + 2, y));
    }
    assert!(!game.can_see(head, pt(head.x + 4, head.y)));
    assert!(game.can_see(head, pt(head.x + 1, head.y)));
    // The snake's own body blocks: a line through a coil
    // cell (not the head) is stopped by it.
    let coil = *game
        .snake
        .body
        .iter()
        .find(|point| **point != head)
        .expect("snake has a body");
    assert!(game.sight_blocked_at(coil));
    assert!(!game.sight_blocked_at(head));
}

fn hunt_tick_with_wall(
    hunt: &mut HuntEngine,
    head: Point,
    wall: &[Point],
) {
    let occupied = HashSet::new();
    let walls: HashSet<Point> = wall.iter().copied().collect();
    hunt.tick_with_ground(
        40,
        20,
        &occupied,
        &[head],
        head,
        None,
        None,
        None,
        None,
        false,
        None,
        (0, 0),
        None,
        Some(&|point| walls.contains(&point)),
    );
}

#[test]
fn prey_behind_a_wall_does_not_bolt_from_sight() {
    // Hare three cells from the head: inside flee radius.
    let head = pt(10, 10);
    let mut hunt = HuntEngine::default();
    hunt.reset(42);
    hunt.seeded = true;
    hunt.prey = vec![Prey::new(pt(13, 10), PreySpecies::Hare)];

    // In the open it bolts.
    let mut open = hunt.clone();
    hunt_tick_with_wall(&mut open, head, &[]);
    assert_eq!(open.prey[0].mood(), PreyMood::Fleeing);
    assert!(!open.prey[0].sight_blocked);

    // Behind a wall it stays grazing, unaware, and the
    // ledger counts the blind tick.
    hunt_tick_with_wall(&mut hunt, head, &[pt(11, 10), pt(12, 10)]);
    assert_eq!(hunt.prey[0].mood(), PreyMood::Grazing);
    assert!(hunt.prey[0].sight_blocked);
    assert_eq!(hunt.prey[0].unseen_ticks, 1);
    assert_eq!(hunt.sight_blocked_ticks, 1);
    assert!(
        hunt.hud_label(head).contains("sight blocked"),
        "hud: {}",
        hunt.hud_label(head)
    );
}

#[test]
fn scent_still_reaches_prey_behind_a_wall() {
    // Noses bend around corners: strong pooled scent bolts
    // prey that cannot see the head at all.
    let head = pt(10, 10);
    let mut hunt = HuntEngine::default();
    hunt.reset(42);
    hunt.seeded = true;
    hunt.prey = vec![Prey::new(pt(13, 10), PreySpecies::Hare)];
    let occupied = HashSet::new();
    let walls: HashSet<Point> = [pt(11, 10), pt(12, 10)].into();
    hunt.tick_with_ground(
        40,
        20,
        &occupied,
        &[head],
        head,
        Some(&|_| 200),
        None,
        None,
        None,
        false,
        None,
        (0, 0),
        None,
        Some(&|point| walls.contains(&point)),
    );
    assert_eq!(hunt.prey[0].mood(), PreyMood::Fleeing);
}

#[test]
fn unseen_approach_pays_an_ambush_catch() {
    let mut hunt = HuntEngine::default();
    hunt.reset(42);
    hunt.seeded = true;
    let mut hare = Prey::new(pt(13, 10), PreySpecies::Hare);
    hare.unseen_ticks = 5;
    hare.sight_blocked = true;
    let plain_points = hare.catch_points();
    hunt.prey = vec![hare];
    let catch = hunt.catch_at(pt(13, 10)).expect("catch");
    assert!(catch.ambush);
    assert_eq!(catch.points, plain_points + plain_points / 4);
    assert_eq!(hunt.ambush_catches, 1);
    assert_eq!(hunt.ambush_points, plain_points / 4);

    // A prey that saw you coming pays no ambush.
    let mut hunt = HuntEngine::default();
    hunt.reset(42);
    hunt.seeded = true;
    hunt.prey = vec![Prey::new(pt(13, 10), PreySpecies::Hare)];
    let catch = hunt.catch_at(pt(13, 10)).expect("catch");
    assert!(!catch.ambush);
    assert_eq!(hunt.ambush_catches, 0);
}

#[test]
fn blocked_sight_shakes_the_boss_without_flora() {
    let mut scent = BossScent::default();
    // Tracked in the open.
    assert_eq!(
        scent.observe_with_sight(pt(10, 10), false, 0, Some(9), true),
        None
    );
    assert_eq!(scent.last_seen(), Some(pt(10, 10)));
    // Duck behind a wall: last-seen freezes even though
    // the head keeps moving, exposed and unconcealed.
    // Blocked sight needs a longer streak than flora
    // concealment to shake tracking.
    for step in 1..8u16 {
        assert_eq!(
            scent.observe_with_sight(
                pt(10 + step, 10),
                false,
                0,
                Some(9),
                false,
            ),
            None
        );
        assert_eq!(scent.last_seen(), Some(pt(10, 10)));
    }
    // The eighth blocked tick shakes tracking.
    assert_eq!(
        scent.observe_with_sight(pt(18, 10), false, 0, Some(9), false),
        Some(BossScentEvent::Shaken)
    );
    assert!(scent.searching());
    assert_eq!(scent.sight_shakes, 1);
    // Still blocked: no reacquire, however long.
    for _ in 0..40 {
        assert_eq!(
            scent.observe_with_sight(
                pt(14, 10),
                false,
                0,
                Some(9),
                false,
            ),
            None
        );
    }
    assert!(scent.searching());
    // Stepping into view inside sight radius reacquires.
    assert_eq!(
        scent.observe_with_sight(pt(14, 10), false, 0, Some(9), true),
        Some(BossScentEvent::Reacquired)
    );
    assert!(!scent.searching());
}

#[test]
fn boss_in_game_loses_a_head_behind_a_wall() {
    let mut game = playing_game();
    let head = game.snake.head();
    // Corporeal boss west of a wall column, head east of it.
    for y in 1..game.height - 1 {
        game.obstacles.insert(pt(head.x - 2, y));
    }
    game.bosses = vec![Boss {
        position: pt(head.x - 5, head.y),
        health: 10,
        max_health: 10,
        move_timer: 0,
        shoot_timer: 0,
        kind: BossType::Shooter,
        state_timer: 0,
    }];
    game.flora.concealed = false;
    for _ in 0..10 {
        game.update_boss_scent();
    }
    assert!(game.boss_scent.searching());
    assert_eq!(game.boss_scent.sight_shakes, 1);
    // The boss hunts where it last saw the head, not the
    // head cell behind the wall.
    assert_ne!(
        game.boss_target(BossType::Shooter, pt(head.x - 5, head.y)),
        head
    );
}

#[test]
fn spectral_boss_still_tracks_through_walls() {
    let mut game = playing_game();
    let head = game.snake.head();
    for y in 1..game.height - 1 {
        game.obstacles.insert(pt(head.x - 2, y));
    }
    game.bosses = vec![Boss {
        position: pt(head.x - 5, head.y),
        health: 10,
        max_health: 10,
        move_timer: 0,
        shoot_timer: 0,
        kind: BossType::Phantom,
        state_timer: 0,
    }];
    game.flora.concealed = false;
    for _ in 0..6 {
        game.update_boss_scent();
    }
    assert!(!game.boss_scent.searching());
    assert_eq!(
        game.boss_target(BossType::Phantom, pt(head.x - 5, head.y)),
        head
    );
}
