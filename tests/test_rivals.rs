//! Live Rivals tests (see `src/game/rivals.rs`).
//!
//! Regression target: the board was solo — nothing wanted the food
//! you wanted, so routing slowly cost nothing and long food gaps
//! (209 ticks in playtest) were dead time. Rivals must enter on
//! schedule, route around walls, actually steal food, respect their
//! personalities, go down to head-on contact with a bounty, return,
//! and stay out of modes with their own opponents.

use std::collections::{HashSet, VecDeque};

use snake_game::audio::AudioEvent;
use snake_game::game::rivals::{ENTRY_FOOD, RESPAWN_TICKS};
use snake_game::game::{
    Difficulty, Game, GameMode, GameState, RivalBoard, RivalDirector, RivalEvent,
    RivalPersonality, Theme,
};
use snake_game::snake::Point;

fn board<'a>(
    obstacles: &'a HashSet<Point>,
    player: &'a VecDeque<Point>,
    food: Point,
    player_food: u32,
) -> RivalBoard<'a> {
    RivalBoard {
        width: 40,
        height: 20,
        wrap_mode: false,
        obstacles,
        player_body: player,
        food,
        bonus_food: None,
        player_food,
    }
}

fn player_at(x: u16, y: u16) -> VecDeque<Point> {
    VecDeque::from([
        Point { x, y },
        Point { x, y: y + 1 },
        Point { x, y: y + 2 },
    ])
}

#[test]
fn rivals_enter_on_food_schedule() {
    let obstacles = HashSet::new();
    let player = player_at(20, 10);
    let food = Point { x: 30, y: 5 };
    let mut director = RivalDirector::default();

    // Below the first threshold: nobody.
    let events = director.tick(&board(&obstacles, &player, food, ENTRY_FOOD[0] - 1));
    assert!(director.rivals.is_empty());
    assert!(events.is_empty());

    // Vex at 4, Moss at 16, Rook at 40 — in that order.
    director.tick(&board(&obstacles, &player, food, ENTRY_FOOD[0]));
    assert_eq!(director.rivals.len(), 1);
    assert_eq!(director.rivals[0].personality, RivalPersonality::Greedy);
    director.tick(&board(&obstacles, &player, food, ENTRY_FOOD[1]));
    assert_eq!(director.rivals.len(), 2);
    assert_eq!(director.rivals[1].personality, RivalPersonality::Cautious);
    let events = director.tick(&board(&obstacles, &player, food, ENTRY_FOOD[2]));
    assert_eq!(director.rivals.len(), 3);
    assert_eq!(director.rivals[2].personality, RivalPersonality::Hunter);
    assert!(events.iter().any(|e| matches!(
        e,
        RivalEvent::Entered {
            personality: RivalPersonality::Hunter,
            ..
        }
    )));
    // Entry is once per rival, not per tick.
    director.tick(&board(&obstacles, &player, food, 100));
    assert_eq!(director.rivals.len(), 3);
    assert_eq!(director.entered_total, 3);
}

#[test]
fn spawn_is_fair_distance_from_player_head() {
    let obstacles = HashSet::new();
    let player = player_at(20, 10);
    let mut director = RivalDirector::default();
    director.tick(&board(&obstacles, &player, Point { x: 30, y: 5 }, 40));
    for rival in &director.rivals {
        let head = rival.head().expect("spawned rival has a head");
        let dist = head.x.abs_diff(20) + head.y.abs_diff(10);
        assert!(dist >= 10, "{} spawned {dist} from player head", rival.personality.name());
        assert_eq!(rival.body.len(), 5);
    }
}

#[test]
fn greedy_rival_routes_around_walls_and_steals_food() {
    let mut obstacles = HashSet::new();
    // Vertical wall with a gap at the bottom.
    for y in 1..16 {
        obstacles.insert(Point { x: 20, y });
    }
    let player = player_at(5, 15);
    let food = Point { x: 35, y: 5 };
    let mut director = RivalDirector::default();
    director.tick(&board(&obstacles, &player, food, 4));
    assert_eq!(director.rivals.len(), 1);
    // Force the rival to the left of the wall, food on the right:
    // it must route through the gap, not through the wall, and eat.
    director.rivals[0].body = VecDeque::from([
        Point { x: 10, y: 5 },
        Point { x: 9, y: 5 },
        Point { x: 8, y: 5 },
        Point { x: 7, y: 5 },
        Point { x: 6, y: 5 },
    ]);
    let mut stole = false;
    for _ in 0..400 {
        let events = director.tick(&board(&obstacles, &player, food, 4));
        for part in &director.rivals[0].body {
            assert!(!obstacles.contains(part), "rival entered a wall at {part:?}");
        }
        if events
            .iter()
            .any(|e| matches!(e, RivalEvent::StoleFood { .. }))
        {
            stole = true;
            break;
        }
        if !director.rivals[0].alive {
            break;
        }
    }
    assert!(stole, "greedy rival never reached food through the gap");
    assert_eq!(director.food_stolen, 1);
    assert_eq!(director.rivals[0].food_eaten, 1);
    assert!(director.rivals[0].body.len() >= 6, "eating grows the rival");
}

#[test]
fn hunter_prefers_bonus_food() {
    let obstacles = HashSet::new();
    let player = player_at(5, 15);
    let food = Point { x: 35, y: 5 };
    let bonus = Point { x: 12, y: 5 };
    let mut director = RivalDirector::default();
    let mut b = board(&obstacles, &player, food, 40);
    b.bonus_food = Some(bonus);
    director.tick(&b);
    let hunter = director
        .rivals
        .iter_mut()
        .find(|r| r.personality == RivalPersonality::Hunter)
        .expect("hunter entered");
    hunter.body = VecDeque::from([
        Point { x: 10, y: 5 },
        Point { x: 9, y: 5 },
        Point { x: 8, y: 5 },
        Point { x: 7, y: 5 },
        Point { x: 6, y: 5 },
    ]);
    let mut stole_bonus = false;
    for _ in 0..60 {
        let events = director.tick(&b);
        if events
            .iter()
            .any(|e| matches!(e, RivalEvent::StoleBonus { .. }))
        {
            stole_bonus = true;
            break;
        }
    }
    assert!(stole_bonus, "hunter ignored the bonus food next to it");
    assert_eq!(director.bonus_stolen, 1);
}

#[test]
fn head_on_contact_knocks_rival_out_with_bounty_then_it_returns() {
    let obstacles = HashSet::new();
    let food = Point { x: 35, y: 5 };
    let mut director = RivalDirector::default();
    let player = player_at(20, 10);
    director.tick(&board(&obstacles, &player, food, 4));
    director.rivals[0].food_eaten = 6;
    let expected_bounty = director.rivals[0].bounty();
    // Player head lands on the rival's head cell.
    let rival_head = director.rivals[0].head().expect("head");
    let attacker = player_at(rival_head.x, rival_head.y);
    let events = director.tick(&board(&obstacles, &attacker, food, 4));
    assert!(!director.rivals[0].alive);
    assert_eq!(director.knockouts, 1);
    assert_eq!(director.bounties_paid, expected_bounty);
    assert!(events.iter().any(|e| matches!(
        e,
        RivalEvent::Down {
            knocked_out: true,
            bounty,
            ..
        } if *bounty == expected_bounty
    )));
    // Food count is kept across the knockout; it returns after the
    // cooldown (player back at a fair distance).
    let mut returned = false;
    for _ in 0..RESPAWN_TICKS + 60 {
        let events = director.tick(&board(&obstacles, &player, food, 4));
        if events
            .iter()
            .any(|e| matches!(e, RivalEvent::Returned { .. }))
        {
            returned = true;
            break;
        }
    }
    assert!(returned, "rival never returned after knockout");
    assert!(director.rivals[0].alive);
    assert_eq!(director.rivals[0].food_eaten, 6);
}

#[test]
fn boxed_in_rival_dies_and_pays_bounty() {
    // Ring of obstacles around the rival with no exit.
    let mut obstacles = HashSet::new();
    for x in 9..=11 {
        for y in 4..=6 {
            if !(x == 10 && y == 5) {
                obstacles.insert(Point { x, y });
            }
        }
    }
    let player = player_at(30, 15);
    let food = Point { x: 35, y: 5 };
    let mut director = RivalDirector::default();
    director.tick(&board(&obstacles, &player, food, 4));
    director.rivals[0].body = VecDeque::from([Point { x: 10, y: 5 }]);
    let mut down = false;
    for _ in 0..10 {
        let events = director.tick(&board(&obstacles, &player, food, 4));
        if events.iter().any(|e| matches!(
            e,
            RivalEvent::Down {
                knocked_out: false,
                ..
            }
        )) {
            down = true;
            break;
        }
    }
    assert!(down, "boxed-in rival did not go down");
    assert_eq!(director.deaths, 1);
    assert!(director.bounties_paid > 0);
}

#[test]
fn pace_tiers_tighten_and_cautious_stays_slower_than_greedy() {
    assert_eq!(RivalDirector::speed_tier(0), 0);
    assert_eq!(RivalDirector::speed_tier(30), 1);
    assert_eq!(RivalDirector::speed_tier(75), 2);
    for tier in 0..=2 {
        let (gm, gp) = RivalPersonality::Greedy.pace(tier);
        let (cm, cp) = RivalPersonality::Cautious.pace(tier);
        assert!(
            f64::from(cm) / f64::from(cp) < f64::from(gm) / f64::from(gp),
            "cautious must stay slower than greedy at tier {tier}"
        );
        // Nobody outruns the player (1 move/tick).
        assert!(gm <= gp && cm <= cp);
    }
}

#[test]
fn hud_and_summary_report_the_race() {
    let obstacles = HashSet::new();
    let player = player_at(20, 10);
    let mut director = RivalDirector::default();
    assert!(director.hud_label(0).is_none());
    assert!(director.summary_lines(0).is_empty());
    director.tick(&board(&obstacles, &player, Point { x: 30, y: 5 }, 20));
    director.rivals[0].food_eaten = 25;
    let hud = director.hud_label(20).expect("hud");
    assert!(hud.contains("RIVAL LEADS Vex 25"), "{hud}");
    let hud = director.hud_label(30).expect("hud");
    assert!(hud.contains("Rivals Vex 25"), "{hud}");
    assert!(hud.contains("you 30"), "{hud}");
    let summary = director.summary_lines(30);
    assert!(summary[0].contains("Food race: you 30"), "{summary:?}");
    assert!(summary.iter().any(|l| l.contains("Vex")), "{summary:?}");
}

#[test]
fn unsupported_modes_keep_their_own_opponents() {
    for mode in [
        GameMode::Campaign,
        GameMode::LocalMultiplayer,
        GameMode::PlayerVsBot,
        GameMode::BotVsBot,
        GameMode::BattleRoyale,
        GameMode::Maze,
        GameMode::Zen,
        GameMode::Sandbox,
    ] {
        assert!(!RivalDirector::mode_supported(mode), "{mode:?}");
    }
    assert!(RivalDirector::mode_supported(GameMode::SinglePlayer));
}

#[test]
fn game_integration_rival_enters_steals_and_food_respawns() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game.food_eaten_session = 4;
    // Park the player in a corner; put food where Vex will find it.
    game.snake.body = player_at(3, 15);
    game.snake.rebuild_map();
    game.food = Point { x: 35, y: 3 };
    let coins_before = game.stats.coins;
    let mut entered = false;
    let mut stole = false;
    for _ in 0..600 {
        game.state = GameState::Playing;
        game.update();
        if game.rivals.entered_total > 0 {
            entered = true;
        }
        if game.rivals.food_stolen > 0 {
            stole = true;
            break;
        }
    }
    assert!(entered, "rival never entered through Game::update");
    assert!(stole, "rival never stole food through Game::update");
    // Food was respawned somewhere enterable, not left eaten.
    assert!(game.food.x > 0 && game.food.x < game.width - 1);
    assert!(game.food.y > 0 && game.food.y < game.height - 1);
    assert!(!game.obstacles.contains(&game.food));
    let _ = coins_before;
    // Narration + audio recorded the race.
    assert!(game.announcer.total > 0);
    let events = game.drain_audio_events();
    assert!(
        events.iter().any(|e| matches!(
            e,
            AudioEvent::RivalEnter | AudioEvent::RivalSteal
        )),
        "no rival audio events queued: {events:?}"
    );
}

#[test]
fn rival_audio_voices_render() {
    for event in [
        AudioEvent::RivalEnter,
        AudioEvent::RivalSteal,
        AudioEvent::RivalDown,
    ] {
        let pcm = event.render();
        assert!(!pcm.samples.is_empty(), "{} rendered silence", event.name());
        assert!(
            pcm.samples.iter().any(|s| s.abs() > 0.01),
            "{} is inaudible",
            event.name()
        );
    }
}

#[test]
fn small_boards_have_no_race() {
    let obstacles = HashSet::new();
    let player = player_at(5, 5);
    let mut director = RivalDirector::default();
    let mut b = board(&obstacles, &player, Point { x: 8, y: 3 }, 100);
    b.width = 12;
    b.height = 10;
    let events = director.tick(&b);
    assert!(director.rivals.is_empty());
    assert!(events.is_empty());
}
