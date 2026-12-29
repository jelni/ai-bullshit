//! Pollinator Engine tests: bloom capacity by kind
//! and niche, founder hives, bee foraging and
//! cross-pollination, nectar banking into honey,
//! fruit and honey harvests, swarm aggro with smoke
//! and water escapes, grounded weather, wind drift,
//! flame eating hives, prey ground reading,
//! determinism, and game-layer integration.

use snake_game::game::{
    BLOOM_OPEN_MIN, Difficulty, Front, Game, GameState,
    HONEY_HARVEST_MIN, PollenFields, PollenStage,
    PollinatorEngine, PollinatorEvent, Theme, bees_fly,
    bloom_capacity, front_pollinator,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Bare board, nothing seeded yet.
fn bare() -> PollinatorEngine {
    let mut colony = PollinatorEngine::default();
    colony.reset(7, 40, 20);
    colony.ensure(7, 40, 20);
    colony
}

/// Landscape fields for a staged colony. Kind 3 is
/// brush, the meadow's flowerbed.
struct Fields {
    density: Vec<u8>,
    kind: Vec<u8>,
    moisture: Vec<u8>,
    depth: Vec<u8>,
    flame: Vec<u8>,
    smoke: Vec<u8>,
    wind_vx: Vec<i8>,
    wind_vy: Vec<i8>,
}

impl Fields {
    fn new(density: u8, kind: u8, moisture: u8) -> Self {
        Self {
            density: vec![density; 40 * 20],
            kind: vec![kind; 40 * 20],
            moisture: vec![moisture; 40 * 20],
            depth: vec![0; 40 * 20],
            flame: vec![0; 40 * 20],
            smoke: vec![0; 40 * 20],
            wind_vx: vec![0; 40 * 20],
            wind_vy: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> PollenFields<'_> {
        PollenFields {
            density: &self.density,
            kind: &self.kind,
            moisture: &self.moisture,
            depth: &self.depth,
            flame: &self.flame,
            smoke: &self.smoke,
            wind_vx: &self.wind_vx,
            wind_vy: &self.wind_vy,
        }
    }

    fn set(&mut self, point: Point, smoke: u8, depth: u8) {
        let idx = usize::from(point.y) * 40 + usize::from(point.x);
        self.smoke[idx] = smoke;
        self.depth[idx] = depth;
    }
}

fn run_head(
    colony: &mut PollinatorEngine,
    ticks: u64,
    front: Front,
    fields: &Fields,
    head: Point,
) -> Vec<PollinatorEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(colony.on_tick(head, front, 1, &fields.view()));
    }
    events
}

fn run(
    colony: &mut PollinatorEngine,
    ticks: u64,
    front: Front,
    fields: &Fields,
) -> Vec<PollinatorEvent> {
    run_head(colony, ticks, front, fields, pt(2, 2))
}

#[test]
fn bloom_capacity_follows_kind_and_niche() {
    // Brush and grass flower; pine and reeds barely.
    assert!(bloom_capacity(7, 3, 5, 0, 0) >= BLOOM_OPEN_MIN);
    assert!(bloom_capacity(7, 1, 5, 0, 0) >= BLOOM_OPEN_MIN);
    assert!(bloom_capacity(7, 5, 5, 0, 0) < BLOOM_OPEN_MIN);
    assert!(bloom_capacity(7, 2, 5, 0, 0) < BLOOM_OPEN_MIN);
    // Water, flame, and thin growth hold no bloom.
    assert_eq!(bloom_capacity(9, 3, 5, 1, 0), 0);
    assert_eq!(bloom_capacity(9, 3, 5, 0, 4), 0);
    assert_eq!(bloom_capacity(2, 3, 5, 0, 0), 0);
    // Damp helps, parched hurts.
    assert!(
        bloom_capacity(6, 3, 8, 0, 0)
            > bloom_capacity(6, 3, 0, 0, 0)
    );
}

#[test]
fn fronts_open_and_close_the_meadow() {
    assert!(front_pollinator(Front::Bloom, 1) > 0);
    assert!(front_pollinator(Front::Clear, 1) > 0);
    assert!(front_pollinator(Front::Frost, 1) < 0);
    assert!(front_pollinator(Front::Heatwave, 2) < 0);
    assert!(bees_fly(Front::Clear));
    assert!(bees_fly(Front::Gale));
    assert!(!bees_fly(Front::Rain));
    assert!(!bees_fly(Front::Storm));
    assert!(!bees_fly(Front::Frost));
}

#[test]
fn founder_hives_hang_in_dense_brush() {
    let fields = Fields::new(8, 3, 5);
    let mut colony = bare();
    run(&mut colony, 4, Front::Clear, &fields);
    assert!(colony.hive_count() >= 1);
    assert!(colony.hive_count() <= 4);
    assert_eq!(
        colony.bees.len(),
        usize::try_from(colony.hive_count()).unwrap() * 6
    );
    assert!(colony.bloom_cells() > 100);
}

#[test]
fn no_hives_on_barren_ground() {
    let fields = Fields::new(1, 1, 5);
    let mut colony = bare();
    run(&mut colony, 100, Front::Bloom, &fields);
    assert_eq!(colony.hive_count(), 0);
    assert!(colony.bees.is_empty());
    assert_eq!(colony.bloom_cells(), 0);
}

#[test]
fn bees_pollinate_and_bank_honey() {
    let fields = Fields::new(8, 3, 5);
    let mut colony = bare();
    let events = run(&mut colony, 1200, Front::Bloom, &fields);
    assert!(colony.flower_visits > 20, "{colony:?}");
    assert!(colony.pollinated > 5);
    assert!(colony.fruit_set > 0);
    assert!(colony.nectar_deposits > 0);
    assert!(colony.honey_banked > 0);
    assert!(
        events.iter().any(|event| matches!(
            event,
            PollinatorEvent::Pollinated { .. }
        ))
    );
}

#[test]
fn rain_grounds_the_workforce() {
    let fields = Fields::new(8, 3, 5);
    let mut colony = bare();
    run(&mut colony, 200, Front::Clear, &fields);
    let visits = colony.flower_visits;
    run(&mut colony, 400, Front::Rain, &fields);
    assert_eq!(colony.flower_visits, visits);
    assert!(colony.grounded_steps > 0);
    // Every bee waited it out at home.
    assert!(
        colony.bees.iter().all(|bee| bee.pos == bee.home),
        "{:?}",
        colony.bees
    );
}

#[test]
fn frost_closes_bloom() {
    let fields = Fields::new(8, 3, 5);
    let mut colony = bare();
    run(&mut colony, 60, Front::Bloom, &fields);
    let open = colony.bloom_cells();
    assert!(open > 100);
    run(&mut colony, 600, Front::Frost, &fields);
    assert!(colony.bloom_cells() < open / 4);
}

#[test]
fn snake_carries_pollen_flower_to_flower() {
    let fields = Fields::new(8, 3, 5);
    let mut colony = bare();
    run_head(&mut colony, 4, Front::Clear, &fields, pt(10, 10));
    assert!(colony.snake_pollen_kind != 0);
    let before = colony.snake_pollinated;
    let events =
        run_head(&mut colony, 2, Front::Clear, &fields, pt(14, 10));
    assert_eq!(colony.snake_pollinated, before + 1);
    assert!(events.iter().any(|event| matches!(
        event,
        PollinatorEvent::Pollinated { by_snake: true, .. }
    )));
    assert!(colony.fruit_at(pt(14, 10)) >= 3);
}

#[test]
fn ripe_fruit_harvests_at_the_head() {
    let fields = Fields::new(8, 3, 5);
    let mut colony = bare();
    run(&mut colony, 2400, Front::Bloom, &fields);
    let ripe = (0..20u16)
        .flat_map(|y| (0..40u16).map(move |x| pt(x, y)))
        .find(|p| colony.fruit_at(*p) >= 5)
        .expect("fruit ripened");
    let before = colony.fruit_harvests;
    let events =
        run_head(&mut colony, 1, Front::Clear, &fields, ripe);
    assert_eq!(colony.fruit_harvests, before + 1);
    assert!(colony.fruit_points > 0);
    assert!(events.iter().any(|event| matches!(
        event,
        PollinatorEvent::FruitHarvest { .. }
    )));
}

/// A colony with one staged hive full of honey.
fn staged_hive() -> (PollinatorEngine, Fields, Point) {
    let fields = Fields::new(8, 3, 5);
    let mut colony = bare();
    // Seed first so founder logic does not add more.
    run(&mut colony, 2, Front::Clear, &fields);
    let home = pt(20, 10);
    if colony.hive_at(home) == 0 {
        colony.found_hive(home, 6);
    }
    let idx = 10 * 40 + 20;
    colony.honey[idx] = 6;
    colony.fruit[idx] = 0;
    (colony, fields, home)
}

#[test]
fn robbing_honey_angers_the_colony() {
    let (mut colony, fields, home) = staged_hive();
    let events =
        run_head(&mut colony, 1, Front::Clear, &fields, home);
    assert_eq!(colony.honey_harvests, 1);
    assert_eq!(colony.honey_points, 42);
    assert!(colony.aggro_ticks > 0);
    assert!(events.iter().any(|event| matches!(
        event,
        PollinatorEvent::HoneyHarvest { calm: false, .. }
    )));
}

#[test]
fn smoke_keeps_a_robbery_calm() {
    let (mut colony, mut fields, home) = staged_hive();
    fields.set(home, 6, 0);
    let events =
        run_head(&mut colony, 1, Front::Clear, &fields, home);
    assert_eq!(colony.calm_harvests, 1);
    assert_eq!(colony.aggro_ticks, 0);
    assert!(events.iter().any(|event| matches!(
        event,
        PollinatorEvent::HoneyHarvest { calm: true, .. }
    )));
}

#[test]
fn unripe_honey_is_left_alone() {
    let (mut colony, fields, home) = staged_hive();
    colony.honey[10 * 40 + 20] = HONEY_HARVEST_MIN - 1;
    run_head(&mut colony, 4, Front::Clear, &fields, home);
    assert_eq!(colony.honey_harvests, 0);
    assert_eq!(colony.aggro_ticks, 0);
}

#[test]
fn angry_bees_sting_and_water_shakes_them() {
    let (mut colony, mut fields, home) = staged_hive();
    run_head(&mut colony, 1, Front::Clear, &fields, home);
    assert!(colony.aggro_ticks > 0);
    // Stand by the hive: the colony lands stings.
    run_head(&mut colony, 300, Front::Clear, &fields, pt(22, 10));
    assert!(colony.stings > 0, "{colony:?}");
    // Dive into water: the chase cools fast.
    let (mut colony, fields2, home) = staged_hive();
    fields = fields2;
    run_head(&mut colony, 1, Front::Clear, &fields, home);
    let angry = colony.aggro_ticks;
    fields.set(pt(24, 10), 0, 2);
    run_head(&mut colony, 20, Front::Clear, &fields, pt(24, 10));
    assert!(colony.aggro_ticks < angry - 40);
    assert_eq!(colony.stings, 0);
}

#[test]
fn gale_shoves_bees_downwind() {
    let mut fields = Fields::new(8, 3, 5);
    for vx in &mut fields.wind_vx {
        *vx = 8;
    }
    let mut colony = bare();
    run(&mut colony, 600, Front::Gale, &fields);
    assert!(colony.wind_blown > 0);
}

#[test]
fn flame_eats_hives_and_bloom() {
    let mut fields = Fields::new(8, 3, 5);
    let mut colony = bare();
    run(&mut colony, 60, Front::Clear, &fields);
    assert!(colony.hive_count() >= 1);
    for flame in &mut fields.flame {
        *flame = 7;
    }
    let events = run(&mut colony, 120, Front::Clear, &fields);
    assert_eq!(colony.hive_count(), 0);
    assert!(colony.bees.is_empty());
    assert_eq!(colony.bloom_cells(), 0);
    assert!(events.iter().any(|event| matches!(
        event,
        PollinatorEvent::HiveBurned { .. }
    )));
}

#[test]
fn prey_read_fruit_bloom_and_hives() {
    let (mut colony, _fields, home) = staged_hive();
    assert!(colony.ground_score_at(home) < 0);
    let orchard = pt(5, 5);
    colony.fruit[5 * 40 + 5] = 8;
    colony.bloom[5 * 40 + 5] = 8;
    assert!(colony.ground_score_at(orchard) >= 8);
    colony.bloom[0] = 0;
    colony.fruit[0] = 0;
    assert_eq!(colony.ground_score_at(pt(0, 0)), 0);
}

#[test]
fn glyphs_and_hud_read_the_colony() {
    let (mut colony, fields, home) = staged_hive();
    run_head(&mut colony, 2, Front::Clear, &fields, pt(2, 2));
    assert_eq!(colony.glyph_at(home), Some('⬢'));
    assert!(colony.color_at(home).is_some());
    assert!(colony.wash_at(home).is_some());
    assert_eq!(colony.stage_at(home), PollenStage::Hive);
    assert!(colony.hud_label().contains("hives"));
    assert!(!colony.summary_lines().is_empty());
}

#[test]
fn same_meadow_same_colony() {
    let fields = Fields::new(8, 3, 5);
    let mut a = bare();
    let mut b = bare();
    run(&mut a, 800, Front::Bloom, &fields);
    run(&mut b, 800, Front::Bloom, &fields);
    assert_eq!(a.bloom, b.bloom);
    assert_eq!(a.fruit, b.fruit);
    assert_eq!(a.honey, b.honey);
    assert_eq!(a.pollinated, b.pollinated);
    assert_eq!(
        a.bees.iter().map(|bee| bee.pos).collect::<Vec<_>>(),
        b.bees.iter().map(|bee| bee.pos).collect::<Vec<_>>()
    );
}

#[test]
fn toggle_view_flips_and_counts() {
    let mut colony = bare();
    assert!(colony.view);
    assert!(!colony.toggle_view());
    assert!(colony.toggle_view());
    assert_eq!(colony.toggles, 2);
}

#[test]
fn game_layer_flies_the_colony() {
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
    game.auto_pilot = true;
    for _ in 0..600 {
        if game.state == GameState::Playing {
            game.update();
        } else {
            break;
        }
    }
    assert!(game.pollinator.ticks > 0);
    assert!(game.pollinator.is_generated());
    assert!(!game.pollinator.hud_label().is_empty());
    let view = game.toggle_pollinator_view();
    assert!(!view);
    assert!(game.toggle_pollinator_view());
}
