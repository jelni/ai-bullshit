//! Death-cause attribution + body-contact fairness.
//!
//! Regression target (2027-01-02 playtest): every death recorded
//! the generic cause "You Died!", and most sprint deaths were a
//! boss stepping onto the body trail or a laser crossing it —
//! contact the player cannot steer. Causes are now recorded at
//! the collision site, boss contact kills only at the head, and
//! a laser through the body severs one segment instead of killing.

use snake_game::game::{Boss, BossType, DeathCause, Difficulty, Game, GameMode, GameState, Laser, Theme};
use snake_game::snake::{Direction, Point};

fn playing_game() -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(1);
    game.reset();
    game.state = GameState::Playing;
    game.obstacles.clear();
    game.bosses.clear();
    game.lasers.clear();
    game
}


fn extend_body(game: &mut Game, extra: u16) {
    let tail = *game.snake.body.back().expect("tail");
    for i in 1..=extra {
        let p = Point { x: tail.x, y: tail.y + i };
        game.snake.body.push_back(p);
        *game.snake.body_map.entry(p).or_insert(0) += 1;
    }
}

#[test]
fn every_cause_label_round_trips_and_advises() {
    for cause in [
        DeathCause::Wall,
        DeathCause::Obstacle,
        DeathCause::OwnBody,
        DeathCause::RivalBody,
        DeathCause::BotBody,
        DeathCause::HeadOn,
        DeathCause::Boss,
        DeathCause::Laser,
        DeathCause::Lightning,
        DeathCause::CrossfireBeam,
        DeathCause::PendulumBlade,
        DeathCause::ResonanceBlast,
        DeathCause::LighthouseBeam,
        DeathCause::Mine,
        DeathCause::Bee,
        DeathCause::Thorn,
        DeathCause::Quicksand,
        DeathCause::Meteor,
        DeathCause::Comet,
        DeathCause::Boulder,
        DeathCause::Rock,
        DeathCause::BlackHole,
        DeathCause::Tornado,
        DeathCause::Hornet,
        DeathCause::Tumbleweed,
        DeathCause::Web,
        DeathCause::Rat,
    ] {
        assert_eq!(DeathCause::from_label(cause.label()), Some(cause));
        assert!(!cause.advice().is_empty());
        assert_ne!(cause.label(), "You Died!");
    }
    assert!(DeathCause::Wall.is_navigation());
    assert!(DeathCause::OwnBody.is_navigation());
    assert!(!DeathCause::Laser.is_navigation());
    assert_eq!(DeathCause::from_label("You Died!"), None);
}

#[test]
fn obstacle_death_records_obstacle_cause() {
    let mut game = playing_game();
    let head = game.snake.head();
    // Snake faces Up after reset; wall it in with an obstacle.
    game.snake.direction = Direction::Up;
    game.snake.direction_queue.clear();
    game.obstacles.insert(Point { x: head.x, y: head.y - 1 });
    let lives = game.lives;
    game.update();
    assert!(game.lives < lives, "obstacle ahead must kill");
    assert_eq!(
        game.director.death_causes.last().map(String::as_str),
        Some(DeathCause::Obstacle.label())
    );
    // Autopsy advice is cause-specific, not the generic guess.
    let autopsy = game.danger.autopsy.expect("autopsy recorded");
    assert_eq!(autopsy.advice, DeathCause::Obstacle.advice());
}

#[test]
fn boss_on_body_trail_does_not_kill() {
    let mut game = playing_game();
    // Grow a trail, then park a boss on a body segment (not head).
    extend_body(&mut game, 6);
    let segment = *game.snake.body.iter().nth(3).expect("segment");
    game.bosses.push(Boss {
        position: segment,
        health: 10,
        max_health: 10,
        move_timer: 0,
        shoot_timer: 0,
        kind: BossType::Charger,
        state_timer: 200,
    });
    let lives = game.lives;
    game.update();
    assert_eq!(game.lives, lives, "boss on the trail must not kill");
    assert!(game.director.death_causes.is_empty());
}

#[test]
fn laser_through_body_severs_instead_of_killing() {
    let mut game = playing_game();
    extend_body(&mut game, 6);
    let before = game.snake.body.len();
    let segment = *game.snake.body.iter().nth(2).expect("segment");
    // Hostile laser already on a body segment, travelling away
    // from the head so only the body contact registers.
    game.lasers.push(Laser {
        position: segment,
        direction: Direction::Down,
        player: 3,
    });
    let lives = game.lives;
    game.update();
    assert_eq!(game.lives, lives, "laser through body must not kill");
    assert!(
        game.snake.body.len() < before,
        "laser through body severs a segment ({} -> {})",
        before,
        game.snake.body.len()
    );
}
