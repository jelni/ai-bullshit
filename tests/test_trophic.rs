//! Trophic Engine tests: census, pyramid ratios,
//! balance, keystone, hotspots, harmony, fragile
//! and recovery arcs, disturbance, determinism,
//! and game-layer integration.

use snake_game::game::{
    Difficulty, Game, GameState, Theme, TrophicCensus,
    TrophicEngine, TrophicEvent, TrophicGroup,
    TrophicLevel, TrophicSighting, TrophicState,
    trophic_balance_permille, trophic_harmony_points,
    trophic_keystone, trophic_ratio_score, trophic_state,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// A whole living meadow: every group present,
/// most of them active, pyramid near its ideals.
fn meadow() -> TrophicCensus {
    let mut census = TrophicCensus::default();
    let rows = [
        (TrophicGroup::Flora, 80, 40),
        (TrophicGroup::Pollinator, 6, 6),
        (TrophicGroup::Butterfly, 5, 4),
        (TrophicGroup::Cricket, 6, 3),
        (TrophicGroup::Snail, 6, 2),
        (TrophicGroup::Rabbit, 6, 5),
        (TrophicGroup::Deer, 5, 2),
        (TrophicGroup::Frog, 5, 2),
        (TrophicGroup::Dragonfly, 6, 2),
        (TrophicGroup::Hedgehog, 5, 1),
        (TrophicGroup::Aviary, 6, 3),
        (TrophicGroup::Firefly, 4, 0),
        (TrophicGroup::Fox, 4, 1),
        (TrophicGroup::Owl, 4, 0),
        (TrophicGroup::Mycelium, 12, 3),
        (TrophicGroup::Decay, 8, 2),
    ];
    for (group, abundance, activity) in rows {
        census.abundance[group.index()] = abundance;
        census.activity[group.index()] = activity;
    }
    census
}

fn bare() -> TrophicEngine {
    let mut engine = TrophicEngine::default();
    engine.reset(7, 40, 20);
    engine.ensure(7, 40, 20);
    engine
}

fn run(
    engine: &mut TrophicEngine,
    ticks: u32,
    head: Point,
    sprinting: bool,
    census: TrophicCensus,
    sightings: &[TrophicSighting],
) -> Vec<TrophicEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(
            engine.on_tick(head, sprinting, census, sightings),
        );
    }
    events
}

/// Sightings of every level meeting near (20, 10).
fn meeting() -> Vec<TrophicSighting> {
    TrophicLevel::ALL
        .into_iter()
        .map(|level| TrophicSighting {
            pos: pt(20, 10),
            level,
        })
        .collect()
}

#[test]
fn groups_map_to_levels_and_census_sums() {
    let census = meadow();
    assert_eq!(census.diversity(), 16);
    assert_eq!(census.active_groups(), 14);
    let levels = census.levels();
    assert_eq!(levels[TrophicLevel::Producer.index()], 80);
    assert_eq!(levels[TrophicLevel::Herbivore.index()], 34);
    assert_eq!(
        levels[TrophicLevel::Mesopredator.index()],
        26
    );
    assert_eq!(levels[TrophicLevel::Apex.index()], 8);
    assert_eq!(levels[TrophicLevel::Decomposer.index()], 20);
    assert_eq!(
        TrophicGroup::Rabbit.level(),
        TrophicLevel::Herbivore
    );
    assert_eq!(TrophicGroup::Fox.level(), TrophicLevel::Apex);
    assert_eq!(
        TrophicGroup::Mycelium.level(),
        TrophicLevel::Decomposer
    );
}

#[test]
fn ratio_score_peaks_at_the_ideal() {
    assert_eq!(trophic_ratio_score(45, 100, 450), 100);
    assert_eq!(trophic_ratio_score(0, 100, 450), 0);
    assert_eq!(trophic_ratio_score(90, 100, 450), 0);
    assert_eq!(trophic_ratio_score(10, 0, 450), 0);
    let near = trophic_ratio_score(40, 100, 450);
    let far = trophic_ratio_score(20, 100, 450);
    assert!(near > far && far > 0);
}

#[test]
fn whole_meadow_balances_and_thrives() {
    let census = meadow();
    let balance = trophic_balance_permille(&census);
    assert!(balance >= 750, "balance {balance}");
    assert_eq!(
        trophic_state(balance, &census),
        TrophicState::Thriving
    );
    assert_eq!(trophic_balance_permille(&TrophicCensus::default()), 0);
}

#[test]
fn missing_levels_cost_balance() {
    let whole = trophic_balance_permille(&meadow());
    let mut no_apex = meadow();
    no_apex.abundance[TrophicGroup::Fox.index()] = 0;
    no_apex.abundance[TrophicGroup::Owl.index()] = 0;
    assert!(trophic_balance_permille(&no_apex) < whole);
    let mut only_flora = TrophicCensus::default();
    only_flora.abundance[TrophicGroup::Flora.index()] = 80;
    only_flora.activity[TrophicGroup::Flora.index()] = 40;
    assert!(
        trophic_balance_permille(&only_flora) < whole / 2
    );
    assert_eq!(
        trophic_state(
            trophic_balance_permille(&only_flora),
            &only_flora
        ),
        TrophicState::Dormant
    );
}

#[test]
fn sleeping_web_scores_below_working_web() {
    let mut asleep = meadow();
    asleep.activity = [0; 16];
    assert!(
        trophic_balance_permille(&asleep)
            < trophic_balance_permille(&meadow())
    );
    assert_eq!(asleep.active_groups(), 0);
    assert_eq!(asleep.diversity(), 16);
}

#[test]
fn inverted_pyramid_outranks_the_score() {
    let mut census = meadow();
    census.abundance[TrophicGroup::Fox.index()] = 40;
    census.abundance[TrophicGroup::Owl.index()] = 40;
    let balance = trophic_balance_permille(&census);
    assert_eq!(
        trophic_state(balance, &census),
        TrophicState::Inverted
    );
}

#[test]
fn keystone_is_the_group_the_web_leans_on() {
    let census = meadow();
    let (group, drop) =
        trophic_keystone(&census).expect("a keystone");
    assert!(drop > 0);
    // Removing the keystone really does cost that.
    let without = trophic_balance_permille(
        &census.without(group),
    );
    assert_eq!(
        trophic_balance_permille(&census) - without,
        drop
    );
    // Flora carries the pyramid's base here.
    assert_eq!(group, TrophicGroup::Flora);
    assert!(trophic_keystone(&TrophicCensus::default()).is_none());
}

#[test]
fn harmony_points_scale_with_balance_and_diversity() {
    assert_eq!(trophic_harmony_points(800, 16), 36);
    assert!(
        trophic_harmony_points(800, 16)
            > trophic_harmony_points(620, 9)
    );
}

#[test]
fn hotspots_mark_where_levels_meet() {
    let mut engine = bare();
    run(&mut engine, 1, pt(1, 1), false, meadow(), &meeting());
    assert_eq!(engine.hotspot_at(pt(20, 10)), 5);
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('✦'));
    assert!(engine.hotspot_cells > 0);
    assert!(engine.color_at(pt(20, 10)).is_some());
    assert!(engine.wash_at(pt(20, 10)).is_some());
    // Far from the meeting, nothing meets.
    assert_eq!(engine.hotspot_at(pt(38, 18)), 0);
    assert_eq!(engine.glyph_at(pt(38, 18)), None);
}

#[test]
fn two_levels_do_not_make_a_hotspot() {
    let mut engine = bare();
    let sightings = vec![
        TrophicSighting {
            pos: pt(20, 10),
            level: TrophicLevel::Herbivore,
        },
        TrophicSighting {
            pos: pt(20, 10),
            level: TrophicLevel::Apex,
        },
    ];
    run(&mut engine, 1, pt(1, 1), false, meadow(), &sightings);
    assert_eq!(engine.hotspot_cells, 0);
}

#[test]
fn quiet_balanced_web_pays_harmony() {
    let mut engine = bare();
    let events =
        run(&mut engine, 400, pt(1, 1), false, meadow(), &[]);
    assert!(engine.harmonies >= 1, "{events:?}");
    assert!(engine.harmony_points > 0);
    assert!(events.iter().any(|event| matches!(
        event,
        TrophicEvent::Harmony { .. }
    )));
    assert_eq!(engine.state, TrophicState::Thriving);
    assert!(engine.thriving_ticks > 0);
}

#[test]
fn sprinting_pauses_harmony_without_resetting() {
    let mut engine = bare();
    run(&mut engine, 100, pt(1, 1), false, meadow(), &[]);
    let streak = engine.harmony_streak;
    assert!(streak > 0);
    run(&mut engine, 50, pt(1, 1), true, meadow(), &[]);
    assert_eq!(engine.harmony_streak, streak);
    assert_eq!(engine.harmonies, 0);
    run(&mut engine, 200, pt(1, 1), false, meadow(), &[]);
    assert!(engine.harmonies >= 1);
}

#[test]
fn sprinting_through_hotspot_scatters_it() {
    let mut engine = bare();
    let events = run(
        &mut engine,
        5,
        pt(20, 10),
        true,
        meadow(),
        &meeting(),
    );
    assert_eq!(engine.disturbances, 1);
    assert!(events.iter().any(|event| matches!(
        event,
        TrophicEvent::Disturbed { hotspot: 5, .. }
    )));
    // Crossing gently does not.
    let mut gentle = bare();
    run(
        &mut gentle,
        5,
        pt(20, 10),
        false,
        meadow(),
        &meeting(),
    );
    assert_eq!(gentle.disturbances, 0);
}

#[test]
fn fragile_web_warns_once_then_recovers() {
    let mut engine = bare();
    // A strained census: producers and herbivores
    // only, nothing above or below them.
    let mut thin = TrophicCensus::default();
    thin.abundance[TrophicGroup::Flora.index()] = 80;
    thin.activity[TrophicGroup::Flora.index()] = 10;
    thin.abundance[TrophicGroup::Rabbit.index()] = 6;
    thin.abundance[TrophicGroup::Deer.index()] = 5;
    thin.abundance[TrophicGroup::Cricket.index()] = 6;
    thin.abundance[TrophicGroup::Snail.index()] = 6;
    let balance = trophic_balance_permille(&thin);
    assert!(balance < 320, "thin balance {balance}");
    let events =
        run(&mut engine, 700, pt(1, 1), false, thin, &[]);
    assert_eq!(engine.fragile_episodes, 1);
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(
                event,
                TrophicEvent::Fragile { .. }
            ))
            .count(),
        1
    );
    assert!(engine.was_fragile);
    let events =
        run(&mut engine, 10, pt(1, 1), false, meadow(), &[]);
    assert_eq!(engine.recoveries, 1);
    assert!(!engine.was_fragile);
    assert!(events.iter().any(|event| matches!(
        event,
        TrophicEvent::Recovery { .. }
    )));
}

#[test]
fn keystone_shift_is_announced() {
    let mut engine = bare();
    run(&mut engine, 5, pt(1, 1), false, meadow(), &[]);
    assert_eq!(engine.keystone, Some(TrophicGroup::Flora));
    // Fell the flora: something else must carry
    // the web, and the shift is an event.
    let mut felled = meadow();
    felled.abundance[TrophicGroup::Flora.index()] = 0;
    felled.activity[TrophicGroup::Flora.index()] = 0;
    let events =
        run(&mut engine, 5, pt(1, 1), false, felled, &[]);
    assert_ne!(engine.keystone, Some(TrophicGroup::Flora));
    assert!(engine.keystone_shifts >= 1);
    assert!(events.iter().any(|event| matches!(
        event,
        TrophicEvent::Keystone { .. }
    )));
}

#[test]
fn diversity_peak_and_trend_are_tracked() {
    let mut engine = bare();
    let mut few = TrophicCensus::default();
    few.abundance[TrophicGroup::Flora.index()] = 80;
    few.activity[TrophicGroup::Flora.index()] = 40;
    run(&mut engine, 50, pt(1, 1), false, few, &[]);
    let events =
        run(&mut engine, 50, pt(1, 1), false, meadow(), &[]);
    assert_eq!(engine.diversity_peak, 16);
    assert!(events.iter().any(|event| matches!(
        event,
        TrophicEvent::DiversityPeak { diversity: 16 }
    )));
    assert!(engine.trend > 0, "trend {}", engine.trend);
    assert!(engine.mean_balance() > 0);
    assert!(engine.balance_peak >= 750);
}

#[test]
fn toggle_view_survives_reset() {
    let mut engine = bare();
    assert!(engine.view);
    assert!(!engine.toggle_view());
    engine.reset(9, 40, 20);
    assert!(!engine.view);
    engine.ensure(9, 40, 20);
    assert!(engine.is_generated());
    assert_eq!(engine.ticks, 0);
}

#[test]
fn deterministic_same_meadow_same_web() {
    let mut a = bare();
    let mut b = bare();
    run(&mut a, 300, pt(3, 3), false, meadow(), &meeting());
    run(&mut b, 300, pt(3, 3), false, meadow(), &meeting());
    assert_eq!(a.balance, b.balance);
    assert_eq!(a.harmonies, b.harmonies);
    assert_eq!(a.hotspot_cells, b.hotspot_cells);
    assert_eq!(a.keystone, b.keystone);
    assert_eq!(a.hud_label(), b.hud_label());
}

#[test]
fn hud_and_summary_name_the_web() {
    let mut engine = bare();
    run(&mut engine, 200, pt(1, 1), false, meadow(), &meeting());
    let hud = engine.hud_label();
    assert!(hud.contains("thriving"), "{hud}");
    assert!(hud.contains("keystone flora"), "{hud}");
    assert!(hud.contains("[$]"), "{hud}");
    let summary = engine.summary_lines().join("\n");
    assert!(summary.contains("Trophic"), "{summary}");
    assert!(summary.contains(engine.rank()), "{summary}");
}

#[test]
fn game_layer_ticks_and_toggles() {
    let mut game = Game::new(
        40,
        20,
        false,
        'x',
        Theme::Classic,
        Difficulty::Normal,
    );
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    for _ in 0..30 {
        game.update_trophic();
    }
    assert!(game.trophic.ticks > 0);
    assert!(game.trophic.is_generated());
    let view = game.trophic.view;
    assert_eq!(game.toggle_trophic_view(), !view);
    assert_eq!(game.toggle_trophic_view(), view);
}
