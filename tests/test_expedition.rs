//! Expedition Campaign tests (see `src/game/expedition.rs`).
//!
//! Regression target: Campaign Mode was a corridor — silent
//! obstacle swaps, food counter reset, no route/reward/endpoint,
//! and none of the arena/contracts/rivals systems. Campaign must
//! now deal a seeded branching route, carry run state between
//! nodes, wake the right systems per node kind, offer relics, and
//! persist progress.

use std::collections::HashSet;

use snake_game::audio::AudioEvent;
use snake_game::game::{
    Difficulty, ExpeditionInput, ExpeditionMap, ExpeditionNode, ExpeditionNodeKind,
    ExpeditionProgress, ExpeditionRelic, Game, GameMode, GameState, InGameUpgrade, MenuAction,
    Theme,
};

fn new_game() -> Game {
    Game::new(40, 20, false, 'O', Theme::Classic, Difficulty::Normal)
}

/// Put the game's expedition one step before a node of `kind` and
/// select it, so `start_selected_expedition_node` can enter it.
fn stage_node(game: &mut Game, kind: ExpeditionNodeKind) -> ExpeditionNode {
    game.stats.expedition.start_new(42);
    let map = game.stats.expedition.map();
    let node = map
        .nodes
        .iter()
        .find(|node| node.kind == kind && node.depth > 0)
        .unwrap_or_else(|| panic!("map has a {kind:?} node"))
        .clone();
    let predecessor = map
        .nodes
        .iter()
        .find(|candidate| candidate.links.contains(&node.id))
        .expect("node has a predecessor")
        .clone();
    game.stats.expedition.completed = vec![predecessor.id];
    game.stats.expedition.current = Some(predecessor.id);
    game.stats.expedition.selected = Some(node.id);
    node
}

#[test]
fn map_is_deterministic_and_fully_routable() {
    let a = ExpeditionMap::generate(42, 1);
    let b = ExpeditionMap::generate(42, 1);
    assert_eq!(a, b, "same seed/act must deal the same route");
    assert_eq!(a.nodes.len(), 23, "1 start + 7x3 lanes + 1 boss");
    assert_eq!(a.start().kind, ExpeditionNodeKind::Forage);
    assert_eq!(a.boss().kind, ExpeditionNodeKind::Boss);
    assert_eq!(a.boss().depth, 8);

    // Every node can reach the boss by following links.
    for node in &a.nodes {
        let mut seen = HashSet::new();
        let mut stack = vec![node.id];
        let mut reached_boss = false;
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            if id == a.boss().id {
                reached_boss = true;
                break;
            }
            stack.extend(a.node(id).expect("node").links.iter().copied());
        }
        assert!(reached_boss, "node {} ({}) dead-ends", node.id, node.name);
    }

    // Guaranteed beats: midpoint rest, an elite before the boss.
    assert!(a
        .nodes
        .iter()
        .any(|n| n.depth == 4 && n.lane == 1 && n.kind == ExpeditionNodeKind::Rest));
    assert!(a
        .nodes
        .iter()
        .any(|n| n.depth == 7 && n.kind == ExpeditionNodeKind::Elite));
    // Different seeds deal different routes.
    assert_ne!(
        ExpeditionMap::generate(1, 1).nodes,
        ExpeditionMap::generate(2, 1).nodes
    );
}

#[test]
fn progress_routes_and_cycles_selection() {
    let mut progress = ExpeditionProgress::default();
    progress.start_new(7);
    assert!(progress.active);
    assert_eq!(progress.reachable_ids(), vec![0]);
    let start = progress.map().start().clone();
    assert!(!progress.complete_node(&start, 30));
    let reachable = progress.reachable_ids();
    assert_eq!(reachable.len(), 3, "all three first lanes open");
    let first = progress.selected_node().expect("selected").id;
    progress.move_selection(1);
    let second = progress.selected_node().expect("selected").id;
    assert_ne!(first, second);
    progress.move_selection(-1);
    assert_eq!(progress.selected_node().expect("selected").id, first);
    assert_eq!(progress.nodes_cleared, 1);
    assert_eq!(progress.best_depth, 1);
}

#[test]
fn relic_choices_block_routing_and_apply_effects() {
    let mut progress = ExpeditionProgress::default();
    progress.start_new(9);
    let cache = progress
        .map()
        .nodes
        .iter()
        .find(|n| n.kind == ExpeditionNodeKind::Cache)
        .expect("cache node")
        .clone();
    progress.complete_node(&cache, 90);
    assert_eq!(progress.pending_relics.len(), 3);
    assert!(
        progress.reachable_ids().is_empty(),
        "relic choice blocks route selection"
    );
    let chosen = progress.pending_relics[progress.relic_selection];
    assert_eq!(progress.choose_relic(), Some(chosen));
    assert!(progress.has_relic(chosen));
    assert!(!progress.reachable_ids().is_empty());

    // Relic math: Long Table shortens, Coin Compass enriches.
    let mut progress = ExpeditionProgress::default();
    progress.start_new(9);
    let node = progress.map().boss().clone();
    let base_goal = progress.adjusted_food_goal(&node);
    let base_coins = progress.adjusted_coins(&node);
    progress.relics = vec![
        ExpeditionRelic::LongTable,
        ExpeditionRelic::StarChart,
        ExpeditionRelic::CoinCompass,
        ExpeditionRelic::RivalBane,
    ];
    assert_eq!(progress.adjusted_food_goal(&node), base_goal - 2);
    assert!(progress.adjusted_coins(&node) > base_coins);
    assert!(progress.adjusted_xp(&node) > node.reward_xp);
}

#[test]
fn boss_clear_completes_act_and_failure_records_outcome() {
    let mut progress = ExpeditionProgress::default();
    progress.start_new(11);
    let boss = progress.map().boss().clone();
    assert!(progress.complete_node(&boss, 300));
    assert!(!progress.active);
    assert_eq!(progress.expeditions_completed, 1);
    assert_eq!(progress.act, 2, "next expedition is a deeper act");
    assert!(progress.outcome_pending);
    assert!(progress.last_outcome.contains("Act 1 cleared"));

    progress.start_new(12);
    assert_eq!(progress.act, 2);
    progress.fail("The Gauntlet");
    assert!(!progress.active);
    assert_eq!(progress.expeditions_failed, 1);
    assert!(progress.last_outcome.contains("fell at The Gauntlet"));
    // A failed act is retried, not advanced.
    progress.start_new(13);
    assert_eq!(progress.act, 2);
}

#[test]
fn campaign_menu_opens_route_map_not_a_board() {
    let mut game = new_game();
    game.activate_menu_action(MenuAction::Start(GameMode::Campaign));
    assert_eq!(game.mode, GameMode::Campaign);
    assert_eq!(game.state, GameState::ExpeditionMap);
    assert!(game.stats.expedition.active);
    assert_eq!(game.stats.expedition.reachable_ids(), vec![0]);
    // Back returns to the menu with the route intact.
    game.handle_expedition_input(ExpeditionInput::Back);
    assert_eq!(game.state, GameState::Menu);
    assert!(game.stats.expedition.active);
    // Reopening resumes the same route.
    let seed = game.stats.expedition.seed;
    game.open_expedition_map();
    assert_eq!(game.stats.expedition.seed, seed);
}

#[test]
fn starting_node_carries_score_lives_length_and_upgrades() {
    let mut game = new_game();
    game.stats.expedition.start_new(42);
    game.stats.expedition.carried_score = 1234;
    game.stats.expedition.carried_lives = 2;
    game.stats.expedition.carried_length = 14;
    game.stats.expedition.carried_player_level = 4;
    game.stats.expedition.carried_xp = 3;
    game.stats
        .expedition
        .carried_upgrades
        .insert(InGameUpgrade::Magnet, 2);
    assert!(game.start_selected_expedition_node());
    assert_eq!(game.state, GameState::Playing);
    assert!(game.expedition.is_active());
    assert_eq!(game.score, 1234);
    assert_eq!(game.lives, 2);
    assert_eq!(game.snake.body.len(), 14);
    assert_eq!(game.player_level, 4);
    assert_eq!(game.in_game_upgrades.get(&InGameUpgrade::Magnet), Some(&2));
    // The carried coil must not overlap obstacles or food.
    assert!(game.snake.body.iter().all(|p| !game.obstacles.contains(p)));
    assert!(!game.snake.body_map.contains_key(&game.food));
    let hud = game
        .expedition
        .hud_label(game.food_eaten_session)
        .expect("hud label");
    assert!(hud.contains("food 0/"), "{hud}");
}

#[test]
fn clearing_objective_pays_rewards_and_returns_to_map() {
    let mut game = new_game();
    let node = stage_node(&mut game, ExpeditionNodeKind::Forage);
    assert!(game.start_selected_expedition_node());
    let coins_before = game.stats.coins;
    game.food_eaten_session = game.expedition.food_goal;
    game.update_expedition_objective();
    assert_eq!(game.state, GameState::ExpeditionMap);
    assert!(!game.expedition.is_active());
    assert!(game.stats.coins > coins_before, "node pays coins");
    assert_eq!(game.stats.expedition.current, Some(node.id));
    assert!(game.stats.expedition.completed.contains(&node.id));
    assert_eq!(game.stats.expedition.carried_length, game.snake.body.len());
    assert!(game
        .drain_audio_events()
        .iter()
        .any(|event| matches!(event, AudioEvent::ExpeditionNode { .. })));
    assert!(game
        .announcer
        .latest()
        .is_some_and(|a| a.text.contains("cleared")));
}

#[test]
fn elite_node_fields_rivals_and_primes_arena() {
    let mut game = new_game();
    stage_node(&mut game, ExpeditionNodeKind::Elite);
    assert!(game.start_selected_expedition_node());
    assert_eq!(
        game.rivals.entry_food_floor,
        snake_game::game::rivals::ENTRY_FOOD[1],
        "Vex and Moss are fielded immediately"
    );
    assert_eq!(game.arena.next_phase_food, 3, "arena escalates early");
    game.auto_pilot = true;
    game.update();
    assert!(
        game.rivals.rivals.len() >= 2,
        "rivals entered the elite board: {}",
        game.rivals.rivals.len()
    );
}

#[test]
fn contract_node_issues_contracts() {
    let mut game = new_game();
    stage_node(&mut game, ExpeditionNodeKind::Contract);
    assert!(game.start_selected_expedition_node());
    assert!(game.expedition_fields_contracts());
    game.auto_pilot = true;
    game.update();
    assert!(
        game.contracts.active.is_some(),
        "a contract issued on the contract node"
    );
}

#[test]
fn cache_node_guarantees_merchant_bonus_and_powerup() {
    let mut game = new_game();
    stage_node(&mut game, ExpeditionNodeKind::Cache);
    assert!(game.start_selected_expedition_node());
    assert!(game.merchant.is_some(), "merchant waits in the cache");
    assert!(game.bonus_food.is_some(), "bonus food guaranteed");
    assert!(game.power_up.is_some(), "power-up guaranteed");
    // Clearing a cache offers a relic choice on the map.
    game.food_eaten_session = game.expedition.food_goal;
    game.update_expedition_objective();
    assert_eq!(game.state, GameState::ExpeditionMap);
    assert_eq!(game.stats.expedition.pending_relics.len(), 3);
    game.handle_expedition_input(ExpeditionInput::Activate);
    assert_eq!(game.stats.expedition.relics.len(), 1);
    assert!(game.stats.expedition.pending_relics.is_empty());
}

#[test]
fn rest_node_heals_on_clear() {
    let mut game = new_game();
    stage_node(&mut game, ExpeditionNodeKind::Rest);
    game.stats.expedition.carried_lives = 1;
    assert!(game.start_selected_expedition_node());
    assert_eq!(game.lives, 1);
    game.food_eaten_session = game.expedition.food_goal;
    game.update_expedition_objective();
    assert_eq!(game.lives, 2, "rest restored a life");
    assert_eq!(game.stats.expedition.carried_lives, 2);
}

#[test]
fn boss_node_spawns_boss_and_full_rival_pack() {
    let mut game = new_game();
    stage_node(&mut game, ExpeditionNodeKind::Boss);
    assert!(game.start_selected_expedition_node());
    assert_eq!(game.bosses.len(), 1, "the gatekeeper is on the board");
    assert_eq!(
        game.rivals.entry_food_floor,
        snake_game::game::rivals::ENTRY_FOOD[2],
        "all three rivals fielded"
    );
    assert!(game.expedition_fields_contracts());
    // Clearing the boss completes the expedition.
    game.food_eaten_session = game.expedition.food_goal;
    game.update_expedition_objective();
    assert_eq!(game.state, GameState::ExpeditionMap);
    assert_eq!(game.stats.expedition.expeditions_completed, 1);
    assert!(game.stats.expedition.outcome_pending);
    // Enter deals the next act.
    game.handle_expedition_input(ExpeditionInput::Activate);
    assert!(game.stats.expedition.active);
    assert_eq!(game.stats.expedition.act, 2);
    assert_eq!(game.state, GameState::ExpeditionMap);
}

#[test]
fn final_death_fails_expedition_and_second_wind_saves_once() {
    let mut game = new_game();
    stage_node(&mut game, ExpeditionNodeKind::Forage);
    assert!(game.start_selected_expedition_node());
    game.lives = 1;
    game.score = 0;
    game.handle_death("test death");
    assert_eq!(game.state, GameState::GameOver);
    assert!(!game.stats.expedition.active);
    assert_eq!(game.stats.expedition.expeditions_failed, 1);
    assert!(game.stats.expedition.outcome_pending);

    // Second Wind: the first fatal death leaves 1 life and play
    // continues on the same node.
    let mut saved = new_game();
    stage_node(&mut saved, ExpeditionNodeKind::Forage);
    saved.stats.expedition.relics = vec![ExpeditionRelic::SecondWind];
    assert!(saved.start_selected_expedition_node());
    saved.lives = 1;
    saved.handle_death("test death");
    assert_eq!(saved.lives, 1);
    assert_eq!(saved.state, GameState::Playing);
    assert!(saved.expedition.is_active());
    assert!(saved.stats.expedition.second_wind_used);
    // The second fatal death is final.
    saved.handle_death("test death again");
    assert_eq!(saved.stats.expedition.expeditions_failed, 1);
}

#[test]
fn progress_and_run_persist_in_saves() {
    let mut game = new_game();
    stage_node(&mut game, ExpeditionNodeKind::Elite);
    game.stats.expedition.relics = vec![ExpeditionRelic::CoinCompass];
    assert!(game.start_selected_expedition_node());
    let path = std::env::temp_dir().join(format!(
        "snake_expedition_save_{}.json",
        std::process::id()
    ));
    game.save_game_to_file(path.to_str().expect("utf8 path"));
    let json = std::fs::read_to_string(&path).expect("save written");
    let _ = std::fs::remove_file(&path);
    let value: serde_json::Value = serde_json::from_str(&json).expect("save json");
    assert_eq!(value["expedition"]["kind"], "Elite");
    assert_eq!(value["expedition_progress"]["seed"], 42);
    assert_eq!(
        value["expedition_progress"]["relics"][0], "CoinCompass",
        "relics persist: {json}"
    );

    // Statistics round-trip keeps the route.
    let stats_json = serde_json::to_string(&game.stats).expect("stats json");
    let restored: snake_game::game::Statistics =
        serde_json::from_str(&stats_json).expect("stats restore");
    assert_eq!(restored.expedition.seed, 42);
    assert!(restored.expedition.active);
    assert!(restored.expedition.has_relic(ExpeditionRelic::CoinCompass));
}

#[test]
fn map_lines_show_route_state() {
    let mut progress = ExpeditionProgress::default();
    progress.start_new(42);
    let lines = progress.map_lines();
    assert_eq!(lines.len(), 9, "one row per depth");
    assert!(lines[0].contains("[BBoss"), "boss gate on top: {}", lines[0]);
    assert!(
        lines[8].contains(">[FForage]"),
        "start highlighted: {}",
        lines[8]
    );
    let start = progress.map().start().clone();
    progress.complete_node(&start, 30);
    let lines = progress.map_lines();
    assert!(lines[8].contains("@[FForage]"), "current marked: {}", lines[8]);
    assert!(lines[7].contains("*["), "reachable marked: {}", lines[7]);
    assert!(progress.carried_label().contains("Act 1"));
}
