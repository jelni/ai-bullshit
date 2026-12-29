//! Mycelium Engine tests: web stages, suitability from
//! moisture/fertility/flora/water/flame/ash, founder
//! colonies, spread, rain fruiting, ash morels, harvest
//! and spore planting, mycorrhiza feeding, flame
//! sterilization, prey ground reading, tremor bonus,
//! determinism, and game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, MyceliumEngine,
    MyceliumEvent, SCAR_FRESH_STEPS, Theme, WEB_BONUS_CAP,
    WebStage, front_mycelium, fruiting_front, suitability,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Bare board, nothing seeded yet.
fn bare() -> MyceliumEngine {
    let mut web = MyceliumEngine::default();
    web.reset(7, 40, 20);
    web.ensure(7, 40, 20);
    web
}

/// Landscape fields for a staged web.
struct Fields {
    density: Vec<u8>,
    moisture: Vec<u8>,
    fertility: Vec<u8>,
    depth: Vec<u8>,
    flame: Vec<u8>,
    scar: Vec<u16>,
}

fn fields(density: u8, moisture: u8, fertility: u8) -> Fields {
    Fields {
        density: vec![density; 40 * 20],
        moisture: vec![moisture; 40 * 20],
        fertility: vec![fertility; 40 * 20],
        depth: vec![0; 40 * 20],
        flame: vec![0; 40 * 20],
        scar: vec![0; 40 * 20],
    }
}

/// Tick the engine at a fixed landscape, head parked.
fn run(
    web: &mut MyceliumEngine,
    ticks: u64,
    front: Front,
    fields: &Fields,
) -> Vec<MyceliumEvent> {
    run_head(web, ticks, front, fields, pt(2, 2))
}

fn run_head(
    web: &mut MyceliumEngine,
    ticks: u64,
    front: Front,
    fields: &Fields,
    head: Point,
) -> Vec<MyceliumEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(web.on_tick(
            head,
            front,
            1,
            &fields.density,
            &fields.moisture,
            &fields.fertility,
            &fields.depth,
            &fields.flame,
            &fields.scar,
        ));
    }
    events
}

#[test]
fn stages_cover_the_web() {
    assert_eq!(WebStage::of(0, 0), WebStage::Bare);
    assert_eq!(WebStage::of(3, 0), WebStage::Threads);
    assert_eq!(WebStage::of(6, 0), WebStage::Web);
    assert_eq!(WebStage::of(6, 4), WebStage::Fruiting);
    assert_eq!(WebStage::of(2, 9), WebStage::Fruiting);
}

#[test]
fn fronts_wake_or_sleep_the_web() {
    assert!(front_mycelium(Front::Rain, 1) > 0);
    assert!(front_mycelium(Front::LeafFall, 1) > 0);
    assert!(front_mycelium(Front::Heatwave, 1) < 0);
    assert!(front_mycelium(Front::Frost, 1) < 0);
    assert!(
        front_mycelium(Front::Rain, 3)
            > front_mycelium(Front::Rain, 1)
    );
    assert!(fruiting_front(Front::Rain));
    assert!(fruiting_front(Front::Storm));
    assert!(fruiting_front(Front::LeafFall));
    assert!(!fruiting_front(Front::Heatwave));
    assert!(!fruiting_front(Front::Clear));
}

#[test]
fn suitability_reads_the_ground() {
    // Damp, fertile, vegetated: a web belongs here.
    assert!(suitability(8, 8, 8, 0, 0, 0) >= 9);
    // Dry bare ground carries almost nothing.
    assert!(suitability(0, 1, 0, 0, 0, 0) <= 1);
    // Open water and flame carry nothing at all.
    assert_eq!(suitability(9, 9, 9, 2, 0, 0), 0);
    assert_eq!(suitability(9, 9, 9, 0, 5, 0), 0);
    // Old ash is morel ground even when sparse.
    assert!(
        suitability(2, 5, 2, 0, 0, SCAR_FRESH_STEPS)
            > suitability(2, 5, 2, 0, 0, 0)
    );
}

#[test]
fn founder_colonies_seed_damp_ground() {
    let mut web = bare();
    let damp = fields(8, 8, 6);
    run(&mut web, 1, Front::Clear, &damp);
    assert!(web.colonies_seeded > 0);
    assert!(web.web_cells() > 0);

    let mut dry = bare();
    let parched = fields(2, 0, 0);
    run(&mut dry, 1, Front::Clear, &parched);
    assert_eq!(dry.colonies_seeded, 0);
    assert_eq!(dry.web_cells(), 0);
}

#[test]
fn web_thickens_and_spreads_on_good_ground() {
    let mut web = bare();
    web.colonize(pt(20, 10), 6);
    // Pre-seed so founder seeding does not add noise.
    web.generated = true;
    let good = fields(8, 8, 6);
    run(&mut web, 1_200, Front::Rain, &good);
    assert!(web.hyphae_at(pt(20, 10)) >= 6);
    assert!(web.web_cells() > 20, "web={}", web.web_cells());
    assert!(web.spread_cells > 0);
}

#[test]
fn rain_fruits_a_mature_web() {
    let mut web = bare();
    web.generated = true;
    for x in 10..30 {
        web.colonize(pt(x, 10), 8);
    }
    let good = fields(8, 8, 6);
    let events = run(&mut web, 600, Front::Rain, &good);
    assert!(web.fruiting_cells() >= 10);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, MyceliumEvent::Flush { .. }))
    );
    assert!(web.flushes >= 1);
}

#[test]
fn dry_heat_rots_caps_and_thins_threads() {
    let mut web = bare();
    web.generated = true;
    for x in 10..30 {
        web.colonize(pt(x, 10), 8);
    }
    let good = fields(8, 8, 6);
    run(&mut web, 600, Front::Rain, &good);
    assert!(web.fruiting_cells() > 0);
    let parched = fields(2, 0, 0);
    run(&mut web, 1_200, Front::Heatwave, &parched);
    assert_eq!(web.fruiting_cells(), 0);
}

#[test]
fn harvest_pays_and_loads_spores() {
    let mut web = bare();
    web.generated = true;
    web.colonize(pt(20, 10), 8);
    let good = fields(8, 8, 6);
    run(&mut web, 600, Front::Rain, &good);
    assert!(web.fruit_at(pt(20, 10)) >= 4);
    let events =
        run_head(&mut web, 1, Front::Rain, &good, pt(20, 10));
    assert!(events.iter().any(|e| matches!(
        e,
        MyceliumEvent::Harvest { .. }
    )));
    assert_eq!(web.harvests, 1);
    assert!(web.harvest_points >= 12);
    assert!(web.spores_carried > 0);
    assert_eq!(web.fruit_at(pt(20, 10)), 0);
}

#[test]
fn spores_plant_on_damp_bare_ground() {
    let mut web = bare();
    web.generated = true;
    web.spores_carried = 3;
    let damp = fields(4, 8, 2);
    let events =
        run_head(&mut web, 1, Front::Clear, &damp, pt(20, 10));
    assert!(events.iter().any(|e| matches!(
        e,
        MyceliumEvent::Planted { .. }
    )));
    assert_eq!(web.colonies_planted, 1);
    assert!(web.hyphae_at(pt(20, 10)) > 0);

    // Dry ground refuses the planting.
    let mut dry_web = bare();
    dry_web.generated = true;
    dry_web.spores_carried = 3;
    let parched = fields(4, 1, 2);
    run_head(&mut dry_web, 1, Front::Clear, &parched, pt(20, 10));
    assert_eq!(dry_web.colonies_planted, 0);
    assert_eq!(dry_web.spores_carried, 3);
}

#[test]
fn mature_web_feeds_flora() {
    let mut web = bare();
    web.generated = true;
    for x in 5..35 {
        for y in 5..15 {
            web.colonize(pt(x, y), 8);
        }
    }
    let good = fields(8, 8, 6);
    run(&mut web, 600, Front::Clear, &good);
    assert!(
        !web.fed_cells.is_empty(),
        "mycorrhiza never fed"
    );
}

#[test]
fn flame_sterilizes_the_web() {
    let mut web = bare();
    web.generated = true;
    web.colonize(pt(20, 10), 9);
    let mut burning = fields(8, 8, 6);
    burning.flame[10 * 40 + 20] = 7;
    run(&mut web, 24, Front::Clear, &burning);
    assert_eq!(web.hyphae_at(pt(20, 10)), 0);
    assert!(web.sterilized >= 1);
}

#[test]
fn old_ash_fruits_morels() {
    let mut web = bare();
    web.generated = true;
    web.colonize(pt(20, 10), 8);
    web.colonize(pt(10, 10), 8);
    let mut ground = fields(4, 6, 2);
    ground.scar[10 * 40 + 20] = SCAR_FRESH_STEPS + 10;
    run(&mut web, 60, Front::Rain, &ground);
    assert!(
        web.fruit_at(pt(20, 10)) > web.fruit_at(pt(10, 10)),
        "ash={} plain={}",
        web.fruit_at(pt(20, 10)),
        web.fruit_at(pt(10, 10))
    );
}

#[test]
fn prey_graze_toward_caps() {
    let mut web = bare();
    web.generated = true;
    web.colonize(pt(20, 10), 8);
    let good = fields(8, 8, 6);
    run(&mut web, 600, Front::Rain, &good);
    assert!(web.ground_score_at(pt(20, 10)) > 0);
    assert_eq!(web.ground_score_at(pt(1, 1)), 0);
}

#[test]
fn tremor_bonus_needs_a_sustained_web() {
    let mut web = bare();
    web.generated = true;
    web.colonize(pt(20, 10), 8);
    let good = fields(8, 8, 6);
    // Short rest: no bonus yet.
    run_head(&mut web, 10, Front::Clear, &good, pt(20, 10));
    assert!(web.note_eat().is_none());
    // Sustained listening pays, capped.
    run_head(&mut web, 400, Front::Clear, &good, pt(20, 10));
    let (streak, points) = web.note_eat().expect("tremor pays");
    assert!(streak >= 30);
    assert!(points > 0 && points <= WEB_BONUS_CAP);
    assert_eq!(web.web_eats, 1);
}

#[test]
fn same_seed_same_underground() {
    let good = fields(8, 8, 6);
    let mut a = bare();
    let mut b = bare();
    run(&mut a, 900, Front::Rain, &good);
    run(&mut b, 900, Front::Rain, &good);
    assert_eq!(a.hyphae, b.hyphae);
    assert_eq!(a.fruit, b.fruit);
    assert_eq!(a.colonies_seeded, b.colonies_seeded);
}

#[test]
fn glyphs_colors_and_hud_read() {
    let mut web = bare();
    web.generated = true;
    web.colonize(pt(20, 10), 8);
    let good = fields(8, 8, 6);
    run(&mut web, 600, Front::Rain, &good);
    assert!(web.glyph_at(pt(20, 10)).is_some());
    assert!(web.color_at(pt(20, 10)).is_some());
    assert!(web.wash_at(pt(20, 10)).is_some());
    assert!(web.hud_label().contains("[=]"));
    assert_eq!(web.summary_lines().len(), 1);
    assert!(web.coverage_percent() > 0);
}

#[test]
fn reset_keeps_view_clears_web() {
    let mut web = bare();
    web.generated = true;
    web.colonize(pt(20, 10), 8);
    assert!(!web.toggle_view());
    web.reset(9, 40, 20);
    assert!(!web.view);
    assert_eq!(web.web_cells(), 0);
    assert_eq!(web.harvests, 0);
}

#[test]
fn game_layer_wires_the_web() {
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
    game.ensure_mycelium();
    game.update_mycelium(0, 0);
    assert!(game.mycelium.is_generated());
    assert!(!game.toggle_mycelium_view());
    assert!(game.toggle_mycelium_view());
    // A few real ticks keep the web live without panic.
    for _ in 0..120 {
        game.update();
        if game.state != GameState::Playing {
            break;
        }
    }
    assert!(game.mycelium.ticks > 0);
}
