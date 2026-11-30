use rand::SeedableRng;
use snake_game::{
    game::{Difficulty, Game, GameMode, GameState, Theme, Weather},
    snake::{Direction, Point, Snake},
};

fn tether_game(width: u16, height: u16,) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal,);
    game.mode = GameMode::Tether;
    game.reset();
    game.xp_to_next_level = u32::MAX; // keep the game in Playing state while the bot eats
    game
}

fn keep_playing(game: &mut Game,) {
    if game.state != GameState::Playing {
        if game.lives == 0 {
            return;
        }
        game.state = GameState::Playing;
    }
}

// Block the ambient portal/mine spawners so single-tick tests are
// deterministic: an existing portal pair stops manage_portals from spawning,
// and a full mine rack (len >= 5) stops manage_mines from dropping new mines.
fn pin_ambient_spawners(game: &mut Game,) {
    game.portals = Some((
        Point {
            x: 27,
            y: 27,
        },
        Point {
            x: 28,
            y: 28,
        },
    ),);
    game.mines.insert(Point {
        x: 23,
        y: 1,
    },);
    game.mines.insert(Point {
        x: 24,
        y: 1,
    },);
    game.mines.insert(Point {
        x: 25,
        y: 1,
    },);
    game.mines.insert(Point {
        x: 26,
        y: 1,
    },);
    game.mines.insert(Point {
        x: 27,
        y: 1,
    },);
}

fn manhattan(a: Point, b: Point,) -> u16 {
    a.x.abs_diff(b.x,).saturating_add(a.y.abs_diff(b.y,),)
}

#[test]
fn test_tether_reset_seeds_leash_fairly() {
    let game = tether_game(30, 30,);

    assert_eq!(game.tether_reels, 0);
    assert_eq!(game.tether_extends, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    assert_eq!(game.tether_anchor, spawn, "the anchor is the spawn point");
    // start length = clamp(min(30,30)/3, 6, 16) = 10
    assert_eq!(game.tether_length, 10);
    assert_eq!(game.snake.head(), spawn, "the snake spawns on the anchor (distance 0 <= leash)");
    assert!(
        manhattan(game.food, game.tether_anchor) <= game.tether_length,
        "the food must spawn within the leash: food {:?}, anchor {:?}, leash {}",
        game.food,
        game.tether_anchor,
        game.tether_length
    );
}

#[test]
fn test_tether_entering_within_the_leash_is_allowed() {
    let mut game = tether_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(42,);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    game.snake = Snake::new(Point {
        x: 10,
        y: 15,
    },);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right,);
    // anchor (15,15), leash 10: cell (11,15) is at distance 4 <= 10: entry
    // allowed
    game.food = Point {
        x: 25,
        y: 25,
    };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled reel-in (TETHER_PERIOD = 20)
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point {
            x: 11,
            y: 15
        },
        "entering a cell within the leash must be allowed (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "staying within the leash must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_tether_entering_beyond_the_leash_kills() {
    let mut game = tether_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(42,);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    game.lives = 1;
    game.tether_length = 5;
    game.snake = Snake::new(Point {
        x: 10,
        y: 15,
    },);
    game.snake.direction = Direction::Left;
    game.snake.direction_queue.push_back(Direction::Left,);
    // anchor (15,15), leash 5: cell (9,15) is at distance 6 > 5: wall hit
    game.food = Point {
        x: 25,
        y: 25,
    };
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled reel-in
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives,
        0,
        "entering a cell beyond the leash must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after crossing the leash frontier"
    );
}

#[test]
fn test_tether_reels_in_every_period_and_stays_fair() {
    let mut game = tether_game(40, 40,);
    game.rng = rand::rngs::StdRng::seed_from_u64(99,);
    game.auto_pilot = false;

    // update() increments tick_counter first, so 19 makes the next update run
    // tick 20. The reel-in fires at the start of that tick, so the fairness
    // guarantees must be checked against the pre-update board state.
    // 40x40: start leash = clamp(40/3, 6, 16) = 13, TETHER_PERIOD = 20.
    let start_len = 13_u16;
    for (i, tick,) in [19_u32, 39, 59, 79, 99,].iter().enumerate() {
        game.state = GameState::Playing;
        // Park the snake on the anchor so the reel-in is never postponed
        game.snake = Snake::new(Point {
            x: 20,
            y: 20,
        },);
        game.snake.direction = Direction::Right;
        game.snake.direction_queue.clear();
        game.snake.direction_queue.push_back(Direction::Right,);
        game.food = Point {
            x: 35,
            y: 35,
        };
        game.tick_counter = *tick;
        let len_before = game.tether_length;
        let reels_before = game.tether_reels;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.tether_reels > reels_before,
            "a leash reel-in must happen on tick {}",
            tick + 1
        );
        assert_eq!(
            game.tether_length,
            len_before - 1,
            "the leash must shorten by exactly one cell on tick {}",
            tick + 1
        );
        assert_eq!(game.tether_length, start_len - (i as u16) - 1);
        // Fairness: the leash never reels past the farthest snake segment
        let max_seg =
            game.snake.body.iter().map(|p| manhattan(*p, game.tether_anchor,),).max().unwrap_or(0,);
        assert!(
            game.tether_length >= max_seg,
            "the leash ({}) must never reel past the farthest snake segment ({max_seg})",
            game.tether_length
        );
    }
    assert_eq!(game.tether_reels, 5);
}

#[test]
fn test_tether_reel_in_never_strands_a_far_snake() {
    let mut game = tether_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(7,);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    game.auto_pilot = false;
    // anchor (15,15); park the snake at distance 6 with a leash of 6: reeling
    // to 5 would strand it, so the reel-in must be postponed this tick
    game.tether_length = 6;
    game.snake = Snake::new(Point {
        x: 21,
        y: 15,
    },);
    game.snake.direction = Direction::Left;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(Direction::Left,);
    game.food = Point {
        x: 25,
        y: 25,
    };
    game.tick_counter = 19; // next update runs tick 20 (a reel-in tick)
    game.state = GameState::Playing;
    let reels_before = game.tether_reels;
    game.update();

    assert_eq!(
        game.tether_reels, reels_before,
        "the reel-in must be postponed when it would strand a snake"
    );
    assert_eq!(
        game.tether_length, 6,
        "the leash must not shorten below the farthest snake segment"
    );
    assert!(
        game.lives > 0 && game.state == GameState::Playing,
        "the snake must survive a postponed reel-in (lives: {})",
        game.lives
    );
}

#[test]
fn test_tether_eating_food_extends_the_leash() {
    let mut game = tether_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(42,);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    game.tether_length = 10; // max for 30x30 is 15, so extension is allowed
    game.snake = Snake::new(Point {
        x: 10,
        y: 15,
    },);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right,);
    game.food = Point {
        x: 11,
        y: 15,
    }; // distance 4 <= 10: reachable
    game.auto_pilot = false;

    game.tick_counter = 0; // tick 1: no scheduled reel-in
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(game.tether_extends, 1, "eating food must extend the leash once");
    assert_eq!(game.tether_length, 11, "the leash must grow by one cell when food is eaten");
    assert!(
        manhattan(game.food, game.tether_anchor) <= game.tether_length,
        "the respawned food must never land beyond the leash (food: {:?})",
        game.food
    );
}

#[test]
fn test_tether_leash_capped_at_max_on_food() {
    let mut game = tether_game(30, 30,);
    game.rng = rand::rngs::StdRng::seed_from_u64(42,);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game,);
    game.tether_length = 15; // == max for 30x30: no further extension
    game.snake = Snake::new(Point {
        x: 10,
        y: 15,
    },);
    game.snake.direction = Direction::Right;
    game.snake.direction_queue.push_back(Direction::Right,);
    game.food = Point {
        x: 11,
        y: 15,
    };
    game.auto_pilot = false;

    game.tick_counter = 0;
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1);
    assert_eq!(game.tether_extends, 0, "the leash is already at max length");
    assert_eq!(game.tether_length, 15);
}

#[test]
fn test_tether_bot_survives_the_leash() {
    let mut game = tether_game(40, 40,);
    game.rng = rand::rngs::StdRng::seed_from_u64(99,);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing {
            let head = game.snake.head();
            assert!(
                manhattan(head, game.tether_anchor) <= game.tether_length,
                "the autopilot must never cross the leash frontier (head: {head:?}, anchor: {:?}, \
                 leash: {})",
                game.tether_anchor,
                game.tether_length
            );
        }
        keep_playing(&mut game,);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Tether (lives: {}, reels: {}, extends: {}, leash: {}, score: {})",
        game.lives,
        game.tether_reels,
        game.tether_extends,
        game.tether_length,
        game.score
    );
}

#[test]
fn test_tether_persists_through_history_rewind() {
    let mut game = tether_game(30, 30,);
    game.tether_length = 7;
    game.tether_reels = 5;
    game.tether_extends = 3;
    game.save_history_state();
    game.tether_length = 1;
    game.tether_reels = 0;
    game.tether_extends = 0;

    game.rewind_time();

    assert_eq!(
        game.tether_length, 7,
        "tether_length must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.tether_reels, 5);
    assert_eq!(game.tether_extends, 3);
    assert_eq!(
        game.tether_anchor,
        Point {
            x: 15,
            y: 15
        },
        "tether_anchor must survive a time-rewind through HistoryState"
    );
}

#[test]
fn test_tether_persists_in_save_file() {
    let mut game = tether_game(30, 30,);
    game.tether_length = 9;
    game.tether_reels = 4;
    game.tether_extends = 2;
    let path = std::env::temp_dir().join(format!(
        "tether_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ),);
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str,);
    let json = std::fs::read_to_string(&path,).expect("save file should exist",);
    let _ = std::fs::remove_file(&path,);

    assert!(
        json.contains("\"tether_length\":9")
            && json.contains("\"tether_reels\":4")
            && json.contains("\"tether_extends\":2")
            && json.contains("\"tether_anchor\""),
        "SaveState JSON must contain the tether fields, got: {}",
        &json[..json.len().min(200)]
    );
}
