use rand::SeedableRng;
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme, Weather};
use snake_game::snake::{Direction, Point, Snake};

fn searchlight_game(width: u16, height: u16) -> Game {
    let mut game = Game::new(width, height, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::Searchlight;
    game.reset();
    game.xp_to_next_level = u32::MAX; // keep the game in Playing state while the bot eats
    game
}

fn keep_playing(game: &mut Game) {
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
fn pin_ambient_spawners(game: &mut Game) {
    game.portals = Some((Point { x: 27, y: 27 }, Point { x: 28, y: 28 }));
    game.mines.insert(Point { x: 23, y: 1 });
    game.mines.insert(Point { x: 24, y: 1 });
    game.mines.insert(Point { x: 25, y: 1 });
    game.mines.insert(Point { x: 26, y: 1 });
    game.mines.insert(Point { x: 27, y: 1 });
}

fn park_snake(game: &mut Game, head: Point, dir: Direction) {
    game.snake = Snake::new(head);
    game.snake.direction = dir;
    game.snake.direction_queue.clear();
    game.snake.direction_queue.push_back(dir);
    game.auto_pilot = false;
}

fn rotate_cw(dir: Direction) -> Direction {
    match dir {
        Direction::Up => Direction::Right,
        Direction::Right => Direction::Down,
        Direction::Down => Direction::Left,
        Direction::Left => Direction::Up,
    }
}

#[test]
fn test_searchlight_reset_seeds_tower_fairly() {
    let game = searchlight_game(30, 30);

    assert_eq!(game.searchlight_sweeps, 0);
    assert_eq!(game.searchlight_dazzles, 0);
    assert_eq!(game.searchlight_dazzle, 0);
    assert_eq!(game.weather, Weather::Clear, "the skies stay clear");
    let tower = game.searchlight.expect("a lighthouse must be seeded");
    let spawn = Point {
        x: 30 / 2,
        y: 30 / 2,
    };
    assert!(
        game.obstacles.contains(&tower),
        "the tower must be a hard obstacle: {tower:?}"
    );
    assert!(
        !game.snake.body_map.contains_key(&tower),
        "the tower must never sit on the snake: {tower:?}"
    );
    assert_ne!(tower, game.food, "the tower must never sit on the food");
    assert!(
        tower.x.abs_diff(spawn.x).saturating_add(tower.y.abs_diff(spawn.y)) >= 5,
        "the tower must spawn at least 5 cells from the spawn point: {tower:?}"
    );
    assert!(
        matches!(
            game.searchlight_dir,
            Direction::Up | Direction::Down | Direction::Left | Direction::Right
        ),
        "the beam must start in a valid direction: {:?}",
        game.searchlight_dir
    );
    for cell in game.searchlight_beam_cells() {
        assert!(
            !game.snake.body_map.contains_key(&cell),
            "the initial beam must never cover the snake: {cell:?}"
        );
        assert!(
            !game.obstacles.contains(&cell),
            "the beam must stop at obstacles, so beam cells are clear: {cell:?}"
        );
    }
}

#[test]
fn test_searchlight_entering_the_beam_kills() {
    let mut game = searchlight_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.searchlight = Some(Point { x: 10, y: 10 });
    game.obstacles.insert(Point { x: 10, y: 10 });
    game.searchlight_dir = Direction::Right; // beam: (11..20, 10)
    game.searchlight_dazzle = 0;
    park_snake(&mut game, Point { x: 12, y: 10 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };

    game.tick_counter = 0; // tick 1: no scheduled sweep
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.lives, 0,
        "entering the active beam must kill like a wall (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state != GameState::Playing,
        "the snake must be dead after driving into the searchlight beam"
    );
}

#[test]
fn test_searchlight_moving_off_beam_survives() {
    let mut game = searchlight_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.searchlight = Some(Point { x: 10, y: 10 });
    game.obstacles.insert(Point { x: 10, y: 10 });
    game.searchlight_dir = Direction::Right; // beam: (11..20, 10)
    game.searchlight_dazzle = 0;
    // The snake crosses the beam row one cell below the beam: safe
    park_snake(&mut game, Point { x: 12, y: 11 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };

    game.tick_counter = 0; // tick 1: no scheduled sweep
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.snake.head(),
        Point { x: 13, y: 11 },
        "moving next to the beam must be safe (head: {:?})",
        game.snake.head()
    );
    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "crossing beside the beam must never kill (lives: {})",
        game.lives
    );
}

#[test]
fn test_searchlight_beam_stops_at_obstacles() {
    let mut game = searchlight_game(30, 30);
    game.obstacles.clear();
    game.searchlight = Some(Point { x: 10, y: 10 });
    game.obstacles.insert(Point { x: 10, y: 10 });
    game.obstacles.insert(Point { x: 13, y: 10 });
    game.searchlight_dir = Direction::Right;
    game.searchlight_dazzle = 0;

    let beam = game.searchlight_beam_cells();
    assert_eq!(
        beam,
        vec![Point { x: 11, y: 10 }, Point { x: 12, y: 10 }],
        "the beam must stop right before the obstacle at (13,10): {beam:?}"
    );
    assert!(game.searchlight_on_beam(Point { x: 12, y: 10 }));
    assert!(
        !game.searchlight_on_beam(Point { x: 14, y: 10 }),
        "cells beyond an obstacle are not on the beam"
    );
    assert!(
        !game.searchlight_on_beam(Point { x: 10, y: 11 }),
        "cells off the ray are not on the beam"
    );
}

#[test]
fn test_searchlight_sweep_every_6_ticks_stays_fair() {
    let mut game = searchlight_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.obstacles.clear();
    game.searchlight = Some(Point { x: 5, y: 5 });
    game.obstacles.insert(Point { x: 5, y: 5 });
    game.searchlight_dir = Direction::Up;
    game.searchlight_dazzle = 0;

    // update() increments tick_counter first, so 5 makes the next update run
    // tick 6. The sweep fires at the start of that tick, so the fairness
    // guarantees must be checked against the pre-update board state.
    for tick in [5_u32, 11, 17, 23, 29] {
        game.state = GameState::Playing;
        park_snake(&mut game, Point { x: 20, y: 20 }, Direction::Right);
        game.food = Point { x: 35, y: 35 };
        game.tick_counter = tick;
        let pre_body: Vec<Point> = game.snake.body.iter().copied().collect();
        let pre_head = game.snake.head();
        let pre_next =
            snake_game::game::Game::calculate_next_head_dir(pre_head, game.snake.direction);
        let sweeps_before = game.searchlight_sweeps;
        let dir_before = game.searchlight_dir;
        game.update();
        assert_eq!(game.tick_counter, tick + 1);
        assert!(
            game.searchlight_sweeps > sweeps_before,
            "a beam sweep must happen on tick {}",
            tick + 1
        );
        assert_eq!(
            game.searchlight_dir,
            rotate_cw(dir_before),
            "the beam must rotate 90 degrees clockwise on a sweep"
        );
        for cell in game.searchlight_beam_cells() {
            assert!(
                !pre_body.contains(&cell),
                "a swept beam must not land on a snake body cell: {cell:?}"
            );
            assert_ne!(
                cell, pre_next,
                "a swept beam must not land on the cell the snake is about to enter"
            );
            assert!(
                cell.x.abs_diff(pre_head.x).saturating_add(cell.y.abs_diff(pre_head.y)) > 0,
                "the beam never covers the tower itself: {cell:?}"
            );
        }
    }
    assert_eq!(game.searchlight_sweeps, 5);
}

#[test]
fn test_searchlight_sweep_holds_when_it_would_cover_a_snake() {
    let mut game = searchlight_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(7);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.searchlight = Some(Point { x: 20, y: 10 });
    game.obstacles.insert(Point { x: 20, y: 10 });
    game.searchlight_dir = Direction::Left; // next sweep rotates to Up: ray x=20, y<10
    game.searchlight_dazzle = 0;
    // The snake sits on the would-be Up ray and is about to move along it
    park_snake(&mut game, Point { x: 20, y: 8 }, Direction::Up);
    game.food = Point { x: 25, y: 25 };

    game.tick_counter = 5; // tick 6: scheduled sweep
    game.state = GameState::Playing;
    game.update();

    assert_eq!(
        game.searchlight_dir,
        Direction::Left,
        "the beam must hold (not sweep) when the new ray would cover a snake"
    );
    assert_eq!(
        game.searchlight_sweeps, 0,
        "a held beam is not counted as a sweep"
    );
    assert!(
        game.lives > 0 && game.state == GameState::Playing,
        "the held beam must never kill the snake (lives: {})",
        game.lives
    );
}

#[test]
fn test_searchlight_eating_food_dazzles_the_light() {
    let mut game = searchlight_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.searchlight = Some(Point { x: 10, y: 10 });
    game.obstacles.insert(Point { x: 10, y: 10 });
    game.searchlight_dir = Direction::Right;
    game.searchlight_dazzle = 0;
    park_snake(&mut game, Point { x: 10, y: 11 }, Direction::Right);
    game.food = Point { x: 11, y: 11 };

    game.tick_counter = 0; // tick 1: no scheduled sweep
    game.state = GameState::Playing;
    game.update();

    assert_eq!(game.food_eaten_session, 1, "the snake should have eaten the food");
    assert_eq!(
        game.searchlight_dazzles, 1,
        "eating food must dazzle the light once"
    );
    assert!(
        game.searchlight_dazzle > 0,
        "the dazzle timer must be running after eating (dazzle: {})",
        game.searchlight_dazzle
    );
    assert!(
        !game.searchlight_on_beam(Point { x: 15, y: 10 }),
        "the beam is off while the light is dazzled"
    );
}

#[test]
fn test_searchlight_dazzled_beam_does_not_kill() {
    let mut game = searchlight_game(30, 30);
    game.rng = rand::rngs::StdRng::seed_from_u64(42);
    game.obstacles.clear();
    pin_ambient_spawners(&mut game);
    game.lives = 1;
    game.searchlight = Some(Point { x: 10, y: 10 });
    game.obstacles.insert(Point { x: 10, y: 10 });
    game.searchlight_dir = Direction::Right; // beam: (11..20, 10)
    game.searchlight_dazzle = 6; // dazzled: beam off this tick
    park_snake(&mut game, Point { x: 12, y: 10 }, Direction::Right);
    game.food = Point { x: 25, y: 25 };

    game.tick_counter = 0; // tick 1: no scheduled sweep
    game.state = GameState::Playing;
    game.update();

    assert!(
        game.lives > 0 && game.state == GameState::Playing,
        "a dazzled beam must not kill (head: {:?}, lives: {})",
        game.snake.head(),
        game.lives
    );
    assert_eq!(
        game.snake.head(),
        Point { x: 13, y: 10 },
        "the snake crosses the (dark) beam freely while dazzled"
    );
}

#[test]
fn test_searchlight_bot_survives_the_beam() {
    let mut game = searchlight_game(40, 40);
    game.rng = rand::rngs::StdRng::seed_from_u64(99);
    game.auto_pilot = true;

    for _ in 0..200 {
        game.update();
        if game.state == GameState::Playing && game.searchlight_dazzle == 0 {
            assert!(
                !game.searchlight_on_beam(game.snake.head()),
                "the autopilot must never end a tick on the active beam (head: {:?})",
                game.snake.head()
            );
            assert!(
                !game
                    .searchlight_beam_cells()
                    .contains(&game.snake.head()),
                "beam cells and head must never coincide (head: {:?})",
                game.snake.head()
            );
        }
        keep_playing(&mut game);
        if game.lives == 0 {
            break;
        }
    }

    assert!(
        game.state == GameState::Playing && game.lives > 0,
        "Autopilot should survive Searchlight mode (lives: {}, sweeps: {}, score: {})",
        game.lives,
        game.searchlight_sweeps,
        game.score
    );
}

#[test]
fn test_searchlight_persists_through_history_rewind() {
    let mut game = searchlight_game(30, 30);
    game.searchlight = Some(Point { x: 12, y: 12 });
    game.searchlight_dir = Direction::Down;
    game.searchlight_dazzle = 4;
    game.searchlight_sweeps = 7;
    game.searchlight_dazzles = 3;
    game.save_history_state();
    game.searchlight = None;
    game.searchlight_dir = Direction::Up;
    game.searchlight_dazzle = 0;
    game.searchlight_sweeps = 0;
    game.searchlight_dazzles = 0;

    game.rewind_time();

    assert_eq!(
        game.searchlight,
        Some(Point { x: 12, y: 12 }),
        "the tower must survive a time-rewind through HistoryState"
    );
    assert_eq!(game.searchlight_dir, Direction::Down);
    assert_eq!(game.searchlight_dazzle, 4);
    assert_eq!(game.searchlight_sweeps, 7);
    assert_eq!(game.searchlight_dazzles, 3);
}

#[test]
fn test_searchlight_persists_in_save_file() {
    let mut game = searchlight_game(30, 30);
    game.searchlight = Some(Point { x: 12, y: 12 });
    game.searchlight_dir = Direction::Down;
    game.searchlight_sweeps = 9;
    game.searchlight_dazzles = 4;
    let path = std::env::temp_dir().join(format!(
        "searchlight_save_test_{}_{}.json",
        std::process::id(),
        9_u32
    ));
    let path_str = path.to_string_lossy().to_string();
    game.save_game_to_file(&path_str);
    let json = std::fs::read_to_string(&path).expect("save file should exist");
    let _ = std::fs::remove_file(&path);

    assert!(
        json.contains("\"searchlight_sweeps\":9")
            && json.contains("\"searchlight_dazzles\":4")
            && json.contains("\"searchlight_dir\":\"Down\"")
            && json.contains("\"searchlight\":{\"x\":12,\"y\":12}"),
        "SaveState JSON must contain the searchlight fields, got: {}",
        &json[..json.len().min(200)]
    );
}
