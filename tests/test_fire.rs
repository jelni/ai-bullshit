//! Fire Engine tests: burn stages, flammability from
//! fuel/moisture/heat/wind/front, downwind spread, water
//! firebreaks, rain dousing, smoke drift, prey ground
//! reading, ember bonus, friction sparks, natural
//! ignition, determinism, and game-layer integration.

use snake_game::game::{
    BurnStage, Difficulty, EMBER_BONUS_CAP, FireEngine,
    FireEvent, Front, Game, GameState, SCAR_FRESH_STEPS,
    SMOKE_MASK_MIN, Theme, flammability, front_fire,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Bare board, nothing burning.
fn bare() -> FireEngine {
    let mut fire = FireEngine::default();
    fire.reset(7, 40, 20);
    fire.ensure(7, 40, 20);
    fire
}

/// Landscape fields for a staged burn.
struct Fields {
    ambient: Vec<i32>,
    density: Vec<u8>,
    moisture: Vec<u8>,
    depth: Vec<u8>,
    vx: Vec<i8>,
    vy: Vec<i8>,
}

fn fields(
    ambient_deg: i32,
    density: u8,
    moisture: u8,
    air_x: i8,
) -> Fields {
    Fields {
        ambient: vec![ambient_deg * 1000; 40 * 20],
        density: vec![density; 40 * 20],
        moisture: vec![moisture; 40 * 20],
        depth: vec![0; 40 * 20],
        vx: vec![air_x; 40 * 20],
        vy: vec![0; 40 * 20],
    }
}

/// Tick the engine at a fixed landscape, head parked.
fn run(
    fire: &mut FireEngine,
    ticks: u64,
    front: Front,
    fields: &Fields,
) -> Vec<FireEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(fire.on_tick(
            pt(2, 2),
            front,
            1,
            &fields.ambient,
            &fields.density,
            &fields.moisture,
            &fields.depth,
            &fields.vx,
            &fields.vy,
            false,
            false,
        ));
    }
    events
}

#[test]
fn stages_cover_the_burn() {
    assert_eq!(BurnStage::of(0, 0, 0, 0), BurnStage::Clear);
    assert_eq!(
        BurnStage::of(0, 0, SCAR_FRESH_STEPS, 0),
        BurnStage::Ash
    );
    assert_eq!(BurnStage::of(0, 0, 1, 0), BurnStage::Scar);
    assert_eq!(
        BurnStage::of(0, SMOKE_MASK_MIN, 0, 0),
        BurnStage::Smoke
    );
    assert_eq!(BurnStage::of(0, 0, 0, 3), BurnStage::Warmth);
    assert_eq!(BurnStage::of(5, 9, 9, 9), BurnStage::Flame);
    assert_eq!(BurnStage::Flame.name(), "Flame");
}

#[test]
fn fronts_feed_and_fight_fire() {
    assert!(front_fire(Front::Heatwave, 1) > front_fire(Front::Gale, 1));
    assert!(front_fire(Front::Gale, 1) > front_fire(Front::Clear, 1));
    assert!(front_fire(Front::Clear, 1) > front_fire(Front::Fog, 1));
    assert!(front_fire(Front::Rain, 1) > front_fire(Front::Storm, 1));
    // Intensity deepens the wet fronts' fight.
    assert!(front_fire(Front::Rain, 3) < front_fire(Front::Rain, 1));
}

#[test]
fn flammability_reads_fuel_wetness_heat_and_wind() {
    // Open water and sparse ground never catch.
    assert_eq!(
        flammability(9, 0, 1, 36, 6, Front::Heatwave, 1, false),
        0
    );
    assert_eq!(
        flammability(3, 0, 0, 36, 6, Front::Heatwave, 1, false),
        0
    );
    let downwind =
        flammability(9, 0, 0, 36, 6, Front::Heatwave, 1, false);
    let still =
        flammability(9, 0, 0, 36, 0, Front::Heatwave, 1, false);
    let upwind =
        flammability(9, 0, 0, 36, -6, Front::Heatwave, 1, false);
    assert!(downwind > still && still > upwind);
    let wet =
        flammability(9, 9, 0, 36, 6, Front::Heatwave, 1, false);
    assert!(wet < downwind);
    let cold =
        flammability(9, 0, 0, -2, 6, Front::Frost, 1, true);
    assert!(cold < upwind);
}

#[test]
fn ignite_counts_once_and_caps() {
    let mut fire = bare();
    assert_eq!(fire.ignite(pt(10, 10), 5), 5);
    assert_eq!(fire.ignite(pt(10, 10), 99), 9);
    assert_eq!(fire.ignitions, 1);
    assert_eq!(fire.burning_cells(), 1);
    assert_eq!(fire.ignite(pt(99, 99), 5), 0);
}

#[test]
fn fire_spreads_downwind_faster_than_upwind() {
    let mut fire = bare();
    let fields = fields(36, 9, 0, 6);
    fire.ignite(pt(20, 10), 6);
    run(&mut fire, 64, Front::Heatwave, &fields);
    let east = (21..40u16)
        .map(|x| {
            u32::from(fire.flame_at(pt(x, 10)) > 0)
                + u32::from(fire.scar_at(pt(x, 10)) > 0)
        })
        .sum::<u32>();
    let west = (0..20u16)
        .map(|x| {
            u32::from(fire.flame_at(pt(x, 10)) > 0)
                + u32::from(fire.scar_at(pt(x, 10)) > 0)
        })
        .sum::<u32>();
    assert!(east > west, "east {east} should outrun west {west}");
    assert!(fire.burning_cells() > 1);
}

#[test]
fn water_is_a_firebreak() {
    let mut fire = bare();
    let mut fields = fields(36, 9, 0, 6);
    for y in 0..20usize {
        fields.depth[y * 40 + 25] = 2;
    }
    fire.ignite(pt(20, 10), 7);
    run(&mut fire, 480, Front::Clear, &fields);
    for x in 25..40u16 {
        for y in 0..20u16 {
            assert_eq!(fire.flame_at(pt(x, y)), 0);
            assert_eq!(fire.scar_at(pt(x, y)), 0);
        }
    }
    assert!(fire.cells_burned + fire.burning_cells() > 0);
}

#[test]
fn rain_douses_and_leaves_ash() {
    let mut fire = bare();
    let fields = fields(20, 8, 6, 0);
    fire.ignite(pt(20, 10), 6);
    run(&mut fire, 160, Front::Rain, &fields);
    assert_eq!(fire.flame_at(pt(20, 10)), 0);
    assert!(fire.doused >= 1);
    assert!(fire.scar_at(pt(20, 10)) > 0);
    assert!(fire.ash_cells.contains(&pt(20, 10)));
}

#[test]
fn flame_starves_on_bare_ground() {
    let mut fire = bare();
    let fields = fields(24, 0, 0, 0);
    fire.ignite(pt(20, 10), 5);
    run(&mut fire, 160, Front::Clear, &fields);
    assert_eq!(fire.flame_at(pt(20, 10)), 0);
    assert_eq!(fire.cells_burned, 1);
}

#[test]
fn smoke_drifts_downwind() {
    let mut fire = bare();
    let fields = fields(36, 9, 0, 7);
    fire.ignite(pt(10, 10), 8);
    run(&mut fire, 120, Front::Heatwave, &fields);
    let east: u32 = (11..30u16)
        .map(|x| u32::from(fire.smoke_at(pt(x, 10))))
        .sum();
    let west: u32 = (0..10u16)
        .map(|x| u32::from(fire.smoke_at(pt(x, 10))))
        .sum();
    assert!(east > west, "smoke east {east} vs west {west}");
}

#[test]
fn prey_read_flame_smoke_and_ash() {
    let mut fire = bare();
    fire.ignite(pt(10, 10), 7);
    assert!(fire.ground_score_at(pt(10, 10)) < -20);
    // Neighbouring heat repels too.
    assert!(fire.ground_score_at(pt(11, 10)) < 0);
    let idx = 10 * 40 + 20;
    fire.smoke[idx] = 8;
    assert!(fire.ground_score_at(pt(20, 10)) < 0);
    fire.scar[idx] = 1;
    fire.smoke[idx] = 0;
    assert!(fire.ground_score_at(pt(20, 10)) < 0);
    fire.scar[idx] = SCAR_FRESH_STEPS + 10;
    assert!(fire.ground_score_at(pt(20, 10)) > 0);
    assert_eq!(fire.ground_score_at(pt(30, 15)), 0);
}

#[test]
fn ember_bonus_needs_a_real_screen() {
    assert_eq!(FireEngine::ember_points(0), 0);
    assert_eq!(FireEngine::ember_points(SMOKE_MASK_MIN - 1), 0);
    assert!(FireEngine::ember_points(SMOKE_MASK_MIN) > 0);
    assert_eq!(FireEngine::ember_points(99), EMBER_BONUS_CAP);
    let mut fire = bare();
    assert_eq!(fire.note_eat(), None);
    fire.head_smoke = 8;
    let (smoke, points) = fire.note_eat().expect("ember pays");
    assert_eq!(smoke, 8);
    assert!(points > 0 && points <= EMBER_BONUS_CAP);
    assert_eq!(fire.ember_eats, 1);
}

#[test]
fn sprinting_dry_brush_in_heat_sparks() {
    let mut fire = bare();
    let fields = fields(36, 9, 0, 0);
    let mut sparked = false;
    for _ in 0..2_000 {
        let events = fire.on_tick(
            pt(20, 10),
            Front::Heatwave,
            1,
            &fields.ambient,
            &fields.density,
            &fields.moisture,
            &fields.depth,
            &fields.vx,
            &fields.vy,
            true,
            false,
        );
        if events.iter().any(|event| {
            matches!(
                event,
                FireEvent::Ignition { spark: true, .. }
            )
        }) {
            sparked = true;
            break;
        }
        // Keep the head cell unburned so the spark check
        // keeps rolling; spread is not under test here.
        fire.flame.fill(0);
    }
    assert!(sparked, "friction spark never struck");
    assert!(fire.sparks >= 1);
}

#[test]
fn no_spark_when_wet_cool_or_cruising() {
    for (ambient, moisture, sprinting) in
        [(36, 9, true), (20, 0, true), (36, 0, false)]
    {
        let mut fire = bare();
        let fields = fields(ambient, 9, moisture, 0);
        for _ in 0..400 {
            fire.on_tick(
                pt(20, 10),
                Front::Clear,
                1,
                &fields.ambient,
                &fields.density,
                &fields.moisture,
                &fields.depth,
                &fields.vx,
                &fields.vy,
                sprinting,
                false,
            );
        }
        assert_eq!(fire.sparks, 0);
        assert_eq!(fire.ignitions, 0);
    }
}

#[test]
fn heatwave_sun_ignites_dry_brush() {
    let mut fire = bare();
    let fields = fields(38, 9, 0, 3);
    let events = run(&mut fire, 800, Front::Heatwave, &fields);
    assert!(fire.ignitions >= 1);
    assert!(events.iter().any(|event| {
        matches!(
            event,
            FireEvent::Ignition { spark: false, .. }
        )
    }));
}

#[test]
fn burn_is_deterministic() {
    let fields = fields(36, 9, 1, 5);
    let mut first = bare();
    let mut second = bare();
    first.ignite(pt(15, 10), 6);
    second.ignite(pt(15, 10), 6);
    run(&mut first, 400, Front::Gale, &fields);
    run(&mut second, 400, Front::Gale, &fields);
    assert_eq!(first.flame, second.flame);
    assert_eq!(first.smoke, second.smoke);
    assert_eq!(first.scar, second.scar);
    assert_eq!(first.cells_burned, second.cells_burned);
}

#[test]
fn glyphs_colors_and_wash_read_the_burn() {
    let mut fire = bare();
    assert_eq!(fire.glyph_at(pt(5, 5)), None);
    assert_eq!(fire.color_at(pt(5, 5)), None);
    assert_eq!(fire.wash_at(pt(5, 5)), None);
    fire.ignite(pt(5, 5), 8);
    assert_eq!(fire.glyph_at(pt(5, 5)), Some('▲'));
    assert!(fire.color_at(pt(5, 5)).is_some());
    let (_, alpha) = fire.wash_at(pt(5, 5)).expect("flame wash");
    assert!(alpha > 0.4);
    fire.flame[5 * 40 + 5] = 0;
    fire.smoke[5 * 40 + 5] = 8;
    assert_eq!(fire.glyph_at(pt(5, 5)), Some('▓'));
    fire.smoke[5 * 40 + 5] = 0;
    fire.scar[5 * 40 + 5] = 2;
    assert_eq!(fire.glyph_at(pt(5, 5)), Some('░'));
}

#[test]
fn hud_summary_and_rank_report_the_burn() {
    let mut fire = bare();
    assert_eq!(fire.summary_lines().len(), 0);
    let fields = fields(36, 9, 0, 4);
    fire.ignite(pt(20, 10), 7);
    run(&mut fire, 80, Front::Heatwave, &fields);
    assert!(fire.hud_label().contains("flames"));
    assert!(fire.hud_label().contains("[-]"));
    let lines = fire.summary_lines();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("Fire:"));
    assert_ne!(fire.rank(), "Cold Hearth");
    assert!(!fire.toggle_view());
    assert!(fire.toggle_view());
}

#[test]
fn game_integration_ember_ash_and_toggle() {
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
    game.ensure_fire();
    assert!(game.fire.is_generated());
    // Smoke over the head pays the ember bonus on the eat
    // tick.
    let head = game.snake.head();
    game.fire.head_smoke = 8;
    let score_before = game.score;
    game.food_eaten_session += 1;
    game.update_fire(0, 0);
    assert_eq!(game.fire.ember_eats, 1);
    assert!(game.score > score_before);
    // Ash from a burned-out cell lands as soil fertility.
    let fert_before = game.decay.fertility_at(head);
    game.fire.ash_cells.push(head);
    game.update_fire(1, 0);
    assert!(game.decay.fertility_at(head) >= fert_before);
    assert_eq!(game.fire.ash_made, 1);
    // Toggle verb flips.
    assert!(!game.toggle_fire_view());
    assert!(game.toggle_fire_view());
}
