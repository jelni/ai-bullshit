use std::path::{Path, PathBuf};

use snake_game::game::{Difficulty, Game, GameMode, HeroClass, Statistics, Theme};

struct CurrentDirGuard {
    original: PathBuf,
    temporary: PathBuf,
}

impl Drop for CurrentDirGuard {
    fn drop(&mut self) {
        let _ = std::env::set_current_dir(&self.original);
        let _ = std::fs::remove_dir_all(&self.temporary);
    }
}

#[test]
fn isolated_construction_and_implicit_writes_do_not_touch_player_files() {
    let original = std::env::current_dir().expect("current directory");
    let temporary = std::env::temp_dir()
        .join(format!("snake_game_persistence_isolation_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temporary);
    std::fs::create_dir_all(&temporary).expect("temporary directory");
    std::env::set_current_dir(&temporary).expect("change to temporary directory");
    let _guard = CurrentDirGuard {
        original,
        temporary,
    };

    let mut stored = Statistics::default();
    stored.equipped_class = Some(HeroClass::Druid);
    stored.upgrade_extra_lives = 2;
    stored.player_elo = 1400;
    std::fs::write("stats.json", serde_json::to_vec(&stored).expect("stats JSON"))
        .expect("write stats");
    std::fs::write("highscore_normal.txt", "Alice 999\n").expect("write high scores");
    let stats_before = std::fs::read("stats.json").expect("read stats");
    let scores_before = std::fs::read("highscore_normal.txt").expect("read high scores");

    let mut isolated = Game::new(20, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    assert_eq!(isolated.stats.equipped_class, None);
    assert_eq!(isolated.stats.player_elo, Statistics::default().player_elo);
    assert_eq!(isolated.lives, 3);
    assert!(isolated.high_scores.is_empty());

    isolated.stats.coins = 12_345;
    isolated.save_stats();
    isolated.save_high_score("Mallory".to_string(), 1000);
    assert_eq!(std::fs::read("stats.json").expect("read stats"), stats_before);
    assert_eq!(std::fs::read("highscore_normal.txt").expect("read high scores"), scores_before);
    assert!(!Path::new("ghost.json").exists());

    isolated.save_stats_to_file("explicit.json");
    assert!(Path::new("explicit.json").exists());

    let persistent =
        Game::new_with_persistence(20, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    assert_eq!(persistent.stats.equipped_class, Some(HeroClass::Druid));
    assert_eq!(persistent.stats.player_elo, 1400);
    assert_eq!(persistent.lives, 5);
    assert_eq!(persistent.high_scores.first(), Some(&("Alice".to_string(), 999)));

    let isolated_again = Game::new(20, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    assert_eq!(isolated_again.stats.equipped_class, None);
    assert!(isolated_again.high_scores.is_empty());
    assert_eq!(isolated_again.food, isolated.food);
    assert_eq!(isolated_again.obstacles, isolated.obstacles);

    let mut reset_first = Game::new(20, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    reset_first.mode = GameMode::SinglePlayer;
    reset_first.reset();
    let mut reset_second = Game::new(20, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    reset_second.mode = GameMode::SinglePlayer;
    reset_second.reset();
    assert_eq!(reset_first.food, reset_second.food);
    assert_eq!(reset_first.obstacles, reset_second.obstacles);
}

#[test]
fn isolated_updates_ignore_wall_clock_chat_schedule() {
    let mut chat_due = Game::new(20, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    let mut chat_recent = Game::new(20, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    chat_due.last_chat_time = Some(web_time::Instant::now() - web_time::Duration::from_secs(10));
    chat_recent.last_chat_time = Some(web_time::Instant::now());

    chat_due.update();
    chat_recent.update();

    let mut due_rng = chat_due.rng.clone();
    let mut recent_rng = chat_recent.rng.clone();
    assert_eq!(
        rand::RngCore::next_u64(&mut due_rng),
        rand::RngCore::next_u64(&mut recent_rng),
        "wall-clock chat scheduling must not change an isolated game's RNG stream"
    );
    assert_eq!(chat_due.chat_log.len(), chat_recent.chat_log.len());
}
