//! Danger Sense: escape analysis, warning telegraphs, near-miss
//! grazes, pocket escapes, and the death autopsy (see
//! src/game/danger.rs).

use std::collections::{HashSet, VecDeque};

use snake_game::audio::AudioEvent;
use snake_game::game::{
    DangerBoard, DangerEvent, DangerLevel, DangerSense, Difficulty, Game, GameState, Theme,
};
use snake_game::snake::{Direction, Point, Snake};

fn body(points: &[(u16, u16)]) -> VecDeque<Point> {
    points.iter().map(|&(x, y)| Point { x, y }).collect()
}

fn board<'a>(
    body: &'a VecDeque<Point>,
    blocked: &'a HashSet<Point>,
    direction: Direction,
) -> DangerBoard<'a> {
    DangerBoard {
        width: 40,
        height: 20,
        head: *body.front().unwrap(),
        direction,
        body,
        blocked,
        wrap: false,
    }
}

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = false;
    game.xp_to_next_level = u32::MAX;
    game.food = Point { x: 35, y: 15 };
    game.merchant = None;
    game.obstacles.clear();
    game
}

#[test]
fn open_floor_is_calm_with_three_exits() {
    let snake = body(&[(20, 10), (19, 10), (18, 10)]);
    let blocked = HashSet::new();
    let mut danger = DangerSense::default();
    let events = danger.observe(&board(&snake, &blocked, Direction::Right), 1);
    assert!(events.is_empty());
    assert_eq!(danger.assessment.level, DangerLevel::Calm);
    assert_eq!(danger.assessment.safe_moves, 3);
    assert!(danger.assessment.reachable_capped);
    assert!(danger.hud_label().is_none());
}

#[test]
fn pocket_smaller_than_body_is_doomed_and_warns_once_per_cooldown() {
    // Head in a 3-cell pocket, body length 6: no way to fit.
    let snake = body(&[(5, 5), (4, 5), (3, 5), (2, 5), (2, 6), (2, 7)]);
    let mut blocked = HashSet::new();
    for point in [(5, 4), (6, 4), (7, 4), (8, 4), (5, 6), (6, 6), (7, 6), (8, 6), (8, 5)] {
        blocked.insert(Point {
            x: point.0,
            y: point.1,
        });
    }
    let mut danger = DangerSense::default();
    let first = danger.observe(&board(&snake, &blocked, Direction::Right), 10);
    assert!(danger.assessment.level >= DangerLevel::Critical);
    assert!(danger.assessment.reachable < 6);
    assert!(
        first
            .iter()
            .any(|event| matches!(event, DangerEvent::Warning { .. }))
    );
    // Same trap next tick: no warning spam inside the cooldown.
    let second = danger.observe(&board(&snake, &blocked, Direction::Right), 11);
    assert!(
        !second
            .iter()
            .any(|event| matches!(event, DangerEvent::Warning { .. }))
    );
    assert_eq!(danger.warnings, 1);
    assert!(danger.hud_label().unwrap().contains("escape"));
}

#[test]
fn sliding_past_a_wall_and_out_pays_a_graze() {
    let mut blocked = HashSet::new();
    for x in 22..=26 {
        blocked.insert(Point { x, y: 9 });
    }
    let mut danger = DangerSense::default();
    let mut awarded = Vec::new();
    for (tick, head_x) in (20..=30).enumerate() {
        let snake = body(&[(head_x, 10), (head_x - 1, 10), (head_x - 2, 10)]);
        for event in danger.observe(
            &board(&snake, &blocked, Direction::Right),
            u32::try_from(tick).unwrap() + 1,
        ) {
            if let DangerEvent::NearMiss { streak, points } = event {
                awarded.push((streak, points));
            }
        }
    }
    assert_eq!(awarded.len(), 1);
    assert_eq!(awarded[0].0, 1);
    assert!(awarded[0].1 >= 4);
    assert_eq!(danger.near_misses, 1);
    assert_eq!(danger.graze_points, awarded[0].1);
}

#[test]
fn border_hugging_is_not_a_graze() {
    let blocked = HashSet::new();
    let mut danger = DangerSense::default();
    for (tick, head_x) in (5..=15).enumerate() {
        // y=1: the border ring is alongside the whole way.
        let snake = body(&[(head_x, 1), (head_x - 1, 1), (head_x - 2, 1)]);
        let events = danger.observe(
            &board(&snake, &blocked, Direction::Right),
            u32::try_from(tick).unwrap() + 1,
        );
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, DangerEvent::NearMiss { .. }))
        );
    }
    assert_eq!(danger.near_misses, 0);
}

#[test]
fn escaping_a_sustained_pocket_pays_out() {
    let snake = body(&[(5, 5), (4, 5), (3, 5), (2, 5), (2, 6), (2, 7)]);
    let mut blocked = HashSet::new();
    for point in [(5, 4), (6, 4), (7, 4), (8, 4), (5, 6), (6, 6), (7, 6), (8, 6), (8, 5)] {
        blocked.insert(Point {
            x: point.0,
            y: point.1,
        });
    }
    let mut danger = DangerSense::default();
    for tick in 1..=15 {
        danger.observe(&board(&snake, &blocked, Direction::Right), tick);
    }
    assert!(danger.ticks_in_danger >= 10);
    // Teleport to open floor: the escape pays.
    let free = body(&[(20, 10), (19, 10), (18, 10)]);
    let empty = HashSet::new();
    let events = danger.observe(&board(&free, &empty, Direction::Right), 16);
    assert!(events.iter().any(|event| matches!(
        event,
        DangerEvent::Escaped { points, .. } if *points > 0
    )));
    assert_eq!(danger.escapes, 1);
}

#[test]
fn autopsy_names_the_pocket_and_the_lesson() {
    let snake = body(&[(5, 5), (4, 5), (3, 5), (2, 5), (2, 6), (2, 7)]);
    let mut blocked = HashSet::new();
    for point in [(5, 4), (6, 4), (7, 4), (8, 4), (5, 6), (6, 6), (7, 6), (8, 6), (8, 5)] {
        blocked.insert(Point {
            x: point.0,
            y: point.1,
        });
    }
    let mut danger = DangerSense::default();
    for tick in 1..=12 {
        danger.observe(&board(&snake, &blocked, Direction::Right), tick);
    }
    let autopsy = danger.on_death("You Died!", 13, 6);
    assert!(autopsy.level >= DangerLevel::Critical);
    assert!(autopsy.warning_lead_ticks >= 10);
    assert!(autopsy.reachable < autopsy.body_len);
    assert!(autopsy.advice.contains("pocket"));
    let lines = danger.summary_lines();
    assert!(lines[0].contains("Autopsy"));
    assert!(lines.iter().any(|line| line.contains("Lesson:")));
    assert!(!danger.sparkline().is_empty());
}

#[test]
fn game_pays_graze_points_and_emits_whoosh() {
    let mut game = playing_game();
    game.snake = Snake::new(Point { x: 20, y: 10 });
    game.snake.body = body(&[(20, 10), (19, 10), (18, 10)]);
    game.snake.rebuild_map();
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    for x in 22..=26 {
        game.obstacles.insert(Point { x, y: 9 });
    }
    let score_before = game.score;
    let mut whooshes = 0;
    for _ in 0..12 {
        game.update();
        whooshes += game
            .drain_audio_events()
            .iter()
            .filter(|event| matches!(event, AudioEvent::NearMiss { .. }))
            .count();
    }
    assert_eq!(game.danger.near_misses, 1);
    assert!(game.score > score_before);
    assert_eq!(whooshes, 1);
}

#[test]
fn game_warns_before_the_trap_closes() {
    let mut game = playing_game();
    game.snake = Snake::new(Point { x: 5, y: 5 });
    game.snake.body = body(&[(5, 5), (4, 5), (3, 5), (2, 5), (2, 6), (2, 7)]);
    game.snake.rebuild_map();
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.clear();
    for point in [(5, 4), (6, 4), (7, 4), (8, 4), (5, 6), (6, 6), (7, 6), (8, 6), (8, 5)] {
        game.obstacles.insert(Point {
            x: point.0,
            y: point.1,
        });
    }
    game.update();
    assert!(game.danger.assessment.level >= DangerLevel::Danger);
    assert!(
        game.drain_audio_events()
            .iter()
            .any(|event| matches!(event, AudioEvent::DangerWarning { .. }))
    );
    assert!(game.danger.hud_label().is_some());
}

#[test]
fn death_records_autopsy_and_respawn_clears_the_alarm() {
    let mut game = playing_game();
    game.lives = 3;
    game.update();
    game.handle_death("You Died!");
    assert_eq!(game.danger.deaths, 1);
    assert!(game.danger.autopsy.is_some());
    assert_eq!(game.danger.assessment.level, DangerLevel::Calm);
}

#[test]
fn danger_state_round_trips_through_save_json() {
    let mut game = playing_game();
    game.danger.near_misses = 7;
    game.danger.graze_streak = 3;
    game.danger.best_graze_streak = 3;
    game.danger.graze_points = 42;
    let dir = std::env::temp_dir().join(format!("danger-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    game.save_game_to_file(path.to_str().unwrap());
    let text = std::fs::read_to_string(&path).unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["danger"]["near_misses"], 7);
    let loaded: DangerSense = serde_json::from_value(value["danger"].clone()).unwrap();
    assert_eq!(loaded.near_misses, 7);
    assert_eq!(loaded.graze_points, 42);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn warning_and_graze_sounds_render() {
    for event in [
        AudioEvent::DangerWarning { severity: 2 },
        AudioEvent::DangerWarning { severity: 4 },
        AudioEvent::NearMiss { streak: 0 },
        AudioEvent::NearMiss { streak: 5 },
    ] {
        assert!(!event.notes().is_empty(), "{}", event.name());
        assert!(!event.render().samples.is_empty(), "{}", event.name());
    }
    // Higher severity = higher heartbeat root.
    let low = AudioEvent::DangerWarning { severity: 2 }.notes()[0].midi;
    let high = AudioEvent::DangerWarning { severity: 4 }.notes()[0].midi;
    assert!(high > low);
}

#[test]
fn scene_head_light_reddens_as_danger_rises() {
    use snake_game::render::Scene;
    let mut game = playing_game();
    game.update();
    let calm = Scene::from_game(&game);
    game.danger.assessment.score = 0.95;
    game.danger.assessment.level = DangerLevel::Doomed;
    let doomed = Scene::from_game(&game);
    let head = game.snake.head();
    let calm_light = calm.lighting.tint_at(f32::from(head.x), f32::from(head.y)).0;
    let doomed_light = doomed
        .lighting
        .tint_at(f32::from(head.x), f32::from(head.y))
        .0;
    assert!(doomed_light.r > calm_light.r);
    assert!(doomed_light.g < calm_light.g);
}
