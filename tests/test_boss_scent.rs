//! Cover breaks the boss's tracking: a concealed head freezes
//! the boss's last-seen point, a sustained hidden streak shakes
//! it into searching the cover it last saw you enter, and
//! rustling out (or hiding under its nose) gives you away.
//! Regression context (2027-01-02 playtest): every autopilot
//! run ended "Bit your own body!" with boss-touch deaths
//! before it, while every boss branch targeted the exact head
//! cell — flora concealment, grown by sky and digger soil,
//! meant nothing to the game's main killer.

use snake_game::game::{
    Boss, BossScent, BossScentEvent, BossType, Difficulty, Game,
    GameMode, GameState, Theme,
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

fn boss_at(x: u16, y: u16, kind: BossType) -> Boss {
    Boss {
        position: pt(x, y),
        health: 10,
        max_health: 10,
        move_timer: 0,
        shoot_timer: 0,
        kind,
        state_timer: 0,
    }
}

#[test]
fn open_ground_tracks_the_head_exactly() {
    let mut scent = BossScent::default();
    assert_eq!(
        scent.observe(pt(10, 10), false, 0, Some(9)),
        None
    );
    assert_eq!(
        scent.observe(pt(11, 10), false, 0, Some(8)),
        None
    );
    assert!(!scent.searching());
    assert_eq!(scent.last_seen(), Some(pt(11, 10)));
    assert_eq!(
        scent.target(pt(11, 10), pt(3, 10), 40, 20),
        pt(11, 10)
    );
}

#[test]
fn sustained_concealment_shakes_the_boss() {
    let mut scent = BossScent::default();
    scent.observe(pt(10, 10), false, 0, Some(9));
    // Ducking through cover briefly freezes last-seen at the
    // entry cell but does not shake the boss yet.
    for streak in 1..4 {
        assert_eq!(
            scent.observe(
                pt(10 + u16::try_from(streak).unwrap(), 10),
                true,
                streak,
                Some(9)
            ),
            None
        );
        assert!(!scent.searching());
        assert_eq!(scent.last_seen(), Some(pt(10, 10)));
    }
    // The ambush-ready streak is also the shake: the boss
    // now hunts where it last saw you, not where you are.
    assert_eq!(
        scent.observe(pt(14, 10), true, 4, Some(9)),
        Some(BossScentEvent::Shaken)
    );
    assert!(scent.searching());
    assert_eq!(scent.shakes, 1);
    assert_eq!(
        scent.target(pt(14, 10), pt(3, 10), 40, 20),
        pt(10, 10),
        "a distant boss paths to last-seen, not the head"
    );
    // Staying hidden keeps it searching; no repeat shake.
    assert_eq!(
        scent.observe(pt(15, 10), true, 5, Some(9)),
        None
    );
    assert_eq!(scent.shakes, 1);
}

#[test]
fn searching_boss_sweeps_around_last_seen() {
    let mut scent = BossScent::default();
    scent.observe(pt(20, 10), false, 0, Some(9));
    scent.observe(pt(24, 10), true, 4, Some(9));
    assert!(scent.searching());
    // Boss arrived at last-seen and you are still hidden:
    // it sweeps a ring around the cover instead of camping
    // the exact cell or homing on the head.
    let mut targets = Vec::new();
    for tick in 0..80 {
        scent.observe(pt(24, 10), true, 5 + tick, Some(9));
        targets.push(scent.target(pt(24, 10), pt(20, 10), 40, 20));
    }
    assert!(
        targets.iter().all(|t| *t != pt(24, 10)),
        "search never homes on the hidden head: {targets:?}"
    );
    let distinct: std::collections::HashSet<_> =
        targets.iter().collect();
    assert!(
        distinct.len() >= 3,
        "search sweeps several cells: {targets:?}"
    );
    assert!(
        targets
            .iter()
            .all(|t| t.x > 0 && t.x < 39 && t.y > 0 && t.y < 19),
        "search stays on the board"
    );
}

#[test]
fn breaking_cover_reacquires_and_counts() {
    let mut scent = BossScent::default();
    scent.observe(pt(10, 10), false, 0, Some(9));
    scent.observe(pt(14, 10), true, 4, Some(9));
    assert!(scent.searching());
    // Sprinting rustles (flora clears concealed): heard.
    assert_eq!(
        scent.observe(pt(15, 10), false, 0, Some(9)),
        Some(BossScentEvent::Reacquired)
    );
    assert!(!scent.searching());
    assert_eq!(scent.reacquires, 1);
    assert_eq!(scent.last_seen(), Some(pt(15, 10)));
}

#[test]
fn slipping_out_far_keeps_it_searching_briefly() {
    let mut scent = BossScent::default();
    scent.observe(pt(10, 10), false, 0, Some(20));
    scent.observe(pt(14, 10), true, 4, Some(20));
    assert!(scent.searching());
    // Out of cover but far beyond sight: still searching,
    // last-seen frozen, for a bounded grace.
    for _ in 0..10 {
        assert_eq!(
            scent.observe(pt(16, 10), false, 0, Some(20)),
            None
        );
        assert!(scent.searching());
        assert_eq!(scent.last_seen(), Some(pt(10, 10)));
    }
    // Staying exposed eventually gives the trail back.
    let mut event = None;
    for _ in 0..40 {
        event = scent.observe(pt(16, 10), false, 0, Some(20));
        if event.is_some() {
            break;
        }
    }
    assert_eq!(event, Some(BossScentEvent::Reacquired));
    assert!(!scent.searching());
}

#[test]
fn hiding_under_its_nose_fails() {
    let mut scent = BossScent::default();
    scent.observe(pt(10, 10), false, 0, Some(9));
    scent.observe(pt(14, 10), true, 4, Some(9));
    assert!(scent.searching());
    // A boss within sense radius smells the head through
    // the leaves: concealment is not invisibility.
    assert_eq!(
        scent.observe(pt(14, 10), true, 5, Some(2)),
        Some(BossScentEvent::Reacquired)
    );
    assert!(!scent.searching());
    assert_eq!(scent.last_seen(), Some(pt(14, 10)));
}

#[test]
fn no_boss_no_search() {
    let mut scent = BossScent::default();
    scent.observe(pt(10, 10), false, 0, Some(9));
    scent.observe(pt(14, 10), true, 4, Some(9));
    assert!(scent.searching());
    // Boss died or despawned while searching: state clears
    // silently so the next boss starts tracking fresh.
    assert_eq!(
        scent.observe(pt(14, 10), true, 5, None),
        None
    );
    assert!(!scent.searching());
}

#[test]
fn game_boss_target_uses_scent_and_spectral_exemption() {
    let mut game = playing_game();
    let head = game.snake.head();
    game.bosses.push(boss_at(3, 3, BossType::Charger));
    // Tracking: exact head, as before.
    assert_eq!(
        game.boss_target(BossType::Charger, pt(3, 3)),
        head
    );
    // Shake it: last-seen frozen away from the head.
    game.boss_scent.observe(pt(8, 8), false, 0, Some(9));
    game.boss_scent.observe(head, true, 4, Some(9));
    assert!(game.boss_scent.searching());
    assert_eq!(
        game.boss_target(BossType::Charger, pt(3, 3)),
        pt(8, 8),
        "corporeal boss hunts last-seen"
    );
    // Spectral kinds never lose the scent.
    for kind in [
        BossType::Phantom,
        BossType::ShadowClone,
        BossType::IllusionClone,
    ] {
        assert_eq!(
            game.boss_target(kind, pt(3, 3)),
            head,
            "{kind:?} tracks through cover"
        );
    }
    // A decoy still outranks scent.
    game.decoy = Some((pt(30, 15), 50));
    assert_eq!(
        game.boss_target(BossType::Charger, pt(3, 3)),
        pt(30, 15)
    );
}

#[test]
fn flora_tick_feeds_the_scent() {
    let mut game = playing_game();
    let head = game.snake.head();
    game.bosses.push(boss_at(3, 3, BossType::Charger));
    // Grow dense cover under the head and hold still in it:
    // the flora tick must report concealment to the scent
    // until the boss shakes.
    game.update_flora(0, 0);
    let width = usize::from(game.width);
    for dy in 0..3i32 {
        for dx in 0..3i32 {
            let x = i32::from(head.x) + dx - 1;
            let y = i32::from(head.y) + dy - 1;
            if x >= 0 && y >= 0 {
                let idx = usize::try_from(y).unwrap() * width
                    + usize::try_from(x).unwrap();
                if idx < game.flora.density.len() {
                    game.flora.density[idx] = 9;
                    game.flora.capacity[idx] = 9;
                }
            }
        }
    }
    game.is_sprinting = false;
    for _ in 0..8 {
        game.update_flora(0, 0);
    }
    assert!(
        game.flora.concealed,
        "staged cover conceals: density {} streak {}",
        game.flora.head_density,
        game.flora.conceal_streak
    );
    assert!(
        game.boss_scent.searching(),
        "sustained concealment shakes the boss in a real tick"
    );
    assert_eq!(game.boss_scent.shakes, 1);
    // Slip deeper into the cover: the boss still hunts the
    // cell where the trail went cold, not the moved head.
    let deeper = pt(head.x + 1, head.y);
    game.snake.body.push_front(deeper);
    game.snake.body.pop_back();
    game.update_flora(0, 0);
    assert!(game.boss_scent.searching());
    assert_ne!(
        game.boss_target(BossType::Charger, pt(3, 3)),
        deeper,
        "boss no longer targets the hidden head"
    );
    // Sightlines: this boss never had a clear line to the
    // head, so it may have no last-seen at all and sweeps
    // around itself; if it does have one, it hunts that.
    if let Some(last_seen) = game.boss_scent.last_seen() {
        assert_eq!(
            game.boss_target(BossType::Charger, pt(3, 3)),
            last_seen
        );
    }
}
