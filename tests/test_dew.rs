//! Dew Engine tests: condensation physics, hoarfrost
//! and melt, fog pooling, gossamer pearls, drinking,
//! frostbite, burn-off, determinism, and game-layer
//! integration.

use snake_game::game::{
    DEW_HEAVY_MIN, DewEngine, DewEvent, DewFields, Difficulty,
    Front, Game, GameState, SunPhase, Theme, dew_gathers,
    dew_target, front_humidity,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn bare() -> DewEngine {
    let mut dew = DewEngine::default();
    dew.reset(7, 40, 20);
    dew.ensure(7, 40, 20);
    dew
}

struct Fields {
    density: Vec<u8>,
    moisture: Vec<u8>,
    depth: Vec<u8>,
    flame: Vec<u8>,
    shelter: Vec<u8>,
    level: Vec<u8>,
    ambient: Vec<i32>,
}

impl Fields {
    fn new(density: u8, moisture: u8, ambient: i32) -> Self {
        Self {
            density: vec![density; 40 * 20],
            moisture: vec![moisture; 40 * 20],
            depth: vec![0; 40 * 20],
            flame: vec![0; 40 * 20],
            shelter: vec![6; 40 * 20],
            level: vec![3; 40 * 20],
            ambient: vec![ambient; 40 * 20],
        }
    }

    fn view(&self) -> DewFields<'_> {
        DewFields {
            density: &self.density,
            moisture: &self.moisture,
            depth: &self.depth,
            flame: &self.flame,
            shelter: &self.shelter,
            level: &self.level,
            ambient_milli: &self.ambient,
        }
    }
}

fn run(
    dew: &mut DewEngine,
    ticks: u64,
    head: Point,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<DewEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(dew.on_tick(
            head,
            false,
            phase,
            front,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn phases_and_fronts_read_honestly() {
    assert!(dew_gathers(SunPhase::Night));
    assert!(dew_gathers(SunPhase::Dawn));
    assert!(dew_gathers(SunPhase::Dusk));
    assert!(!dew_gathers(SunPhase::Day));
    assert!(front_humidity(Front::Fog) > front_humidity(Front::Rain));
    assert!(front_humidity(Front::Heatwave) < 0);
    assert!(front_humidity(Front::Gale) < 0);
}

#[test]
fn target_rewards_damp_still_hollows_at_night() {
    let night_hollow = dew_target(
        6, 8, 0, 0, 9, 1, 10_000, Front::Clear, SunPhase::Night,
    );
    let day_ridge = dew_target(
        6, 8, 0, 0, 0, 9, 10_000, Front::Clear, SunPhase::Day,
    );
    assert!(night_hollow >= DEW_HEAVY_MIN);
    assert!(day_ridge < night_hollow);
}

#[test]
fn flame_and_open_water_hold_no_dew() {
    assert_eq!(
        dew_target(9, 9, 0, 3, 9, 1, 10_000, Front::Fog, SunPhase::Night),
        0
    );
    assert_eq!(
        dew_target(9, 9, 2, 0, 9, 1, 10_000, Front::Fog, SunPhase::Night),
        0
    );
}

#[test]
fn heatwave_and_gale_strip_the_meadow() {
    let calm = dew_target(
        6, 6, 0, 0, 6, 3, 15_000, Front::Clear, SunPhase::Night,
    );
    let heat = dew_target(
        6, 6, 0, 0, 6, 3, 30_000, Front::Heatwave, SunPhase::Night,
    );
    let gale = dew_target(
        6, 6, 0, 0, 0, 3, 15_000, Front::Gale, SunPhase::Night,
    );
    assert!(heat < calm);
    assert!(gale < calm);
}

#[test]
fn night_condenses_a_dewfall() {
    let mut dew = bare();
    let fields = Fields::new(6, 8, 10_000);
    let events = run(
        &mut dew,
        240,
        pt(1, 1),
        SunPhase::Night,
        Front::Clear,
        &fields,
    );
    assert!(dew.heavy_cells >= 24, "heavy={}", dew.heavy_cells);
    assert!(dew.dewfalls >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, DewEvent::Dewfall { .. })));
    assert!(matches!(
        dew.morning_state(),
        "dewfall" | "pearls beaded"
    ));
}

#[test]
fn day_burns_the_dew_off() {
    let mut dew = bare();
    let fields = Fields::new(6, 8, 10_000);
    run(&mut dew, 240, pt(1, 1), SunPhase::Night, Front::Clear, &fields);
    assert!(dew.heavy_cells >= 24);
    let warm = Fields::new(6, 8, 22_000);
    let events = run(
        &mut dew,
        400,
        pt(1, 1),
        SunPhase::Day,
        Front::Clear,
        &warm,
    );
    assert!(dew.heavy_cells < 6, "heavy={}", dew.heavy_cells);
    assert!(dew.burn_offs >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, DewEvent::BurnOff { .. })));
}

#[test]
fn freezing_night_grows_hoarfrost_not_dew() {
    let mut dew = bare();
    let fields = Fields::new(6, 8, -4_000);
    let events = run(
        &mut dew,
        240,
        pt(1, 1),
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert!(dew.frost_cells >= 24, "frost={}", dew.frost_cells);
    assert_eq!(dew.heavy_cells, 0);
    assert!(dew.hoarfrosts >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, DewEvent::Hoarfrost { .. })));
}

#[test]
fn warm_morning_melts_frost_into_dew() {
    let mut dew = bare();
    let cold = Fields::new(6, 8, -4_000);
    run(&mut dew, 240, pt(1, 1), SunPhase::Night, Front::Frost, &cold);
    assert!(dew.frost_cells >= 24);
    let warm = Fields::new(6, 8, 8_000);
    let events = run(
        &mut dew,
        240,
        pt(1, 1),
        SunPhase::Dawn,
        Front::Clear,
        &warm,
    );
    assert!(dew.melts >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, DewEvent::Melt { .. })));
    assert!(dew.heavy_cells > 0);
}

#[test]
fn fog_pools_in_still_hollows() {
    let mut dew = bare();
    let mut fields = Fields::new(6, 9, 9_000);
    fields.shelter = vec![9; 40 * 20];
    fields.level = vec![1; 40 * 20];
    let events = run(
        &mut dew,
        400,
        pt(1, 1),
        SunPhase::Night,
        Front::Fog,
        &fields,
    );
    assert!(dew.fog_cells >= 16, "fog={}", dew.fog_cells);
    assert!(dew.fog_banks >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, DewEvent::FogBank { .. })));
    assert_eq!(dew.morning_state(), "fog bank");
}

#[test]
fn fog_thins_by_day() {
    let mut dew = bare();
    let mut fields = Fields::new(6, 9, 9_000);
    fields.shelter = vec![9; 40 * 20];
    fields.level = vec![1; 40 * 20];
    run(&mut dew, 400, pt(1, 1), SunPhase::Night, Front::Fog, &fields);
    assert!(dew.fog_cells >= 16);
    run(&mut dew, 400, pt(1, 1), SunPhase::Day, Front::Clear, &fields);
    assert_eq!(dew.fog_cells, 0);
}

#[test]
fn head_drinks_heavy_dew_on_cooldown() {
    let mut dew = bare();
    let fields = Fields::new(6, 8, 10_000);
    let head = pt(20, 10);
    dew.set_dew(head, 8);
    let events = run(
        &mut dew,
        1,
        head,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert_eq!(dew.drinks, 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, DewEvent::Drank { .. })));
    assert!(dew.dew_at(head) < 8);
}

#[test]
fn gossamer_pearl_collects_once_per_beading() {
    let mut dew = bare();
    let fields = Fields::new(6, 8, 10_000);
    let head = pt(20, 10);
    dew.set_gossamer(head);
    dew.set_dew(head, 9);
    assert!(dew.pearl_at(head));
    let events = run(
        &mut dew,
        1,
        head,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert_eq!(dew.pearls, 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, DewEvent::Pearl { .. })));
    assert!(!dew.pearl_at(head));
}

#[test]
fn frost_bites_a_lingering_head() {
    let mut dew = bare();
    let fields = Fields::new(6, 8, -4_000);
    let head = pt(20, 10);
    // Freeze the whole board, head included.
    let events = run(
        &mut dew,
        400,
        head,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert!(dew.frost_at(head) >= 5);
    assert!(dew.frostbites >= 1);
    assert!(events
        .iter()
        .any(|e| matches!(e, DewEvent::Frostbite { .. })));
}

#[test]
fn gossamer_anchors_seed_in_standing_flora() {
    let mut dew = bare();
    let fields = Fields::new(8, 8, 10_000);
    run(&mut dew, 1, pt(1, 1), SunPhase::Night, Front::Clear, &fields);
    let anchors = (1..19)
        .flat_map(|y| (1..39).map(move |x| pt(x, y)))
        .filter(|&p| dew.gossamer_at(p))
        .count();
    assert!(anchors >= 3, "anchors={anchors}");
    // Bare ground grows no webs.
    let mut bare_dew = bare();
    let bare_fields = Fields::new(0, 8, 10_000);
    run(
        &mut bare_dew,
        1,
        pt(1, 1),
        SunPhase::Night,
        Front::Clear,
        &bare_fields,
    );
    assert!(!(1..19)
        .flat_map(|y| (1..39).map(move |x| pt(x, y)))
        .any(|p| bare_dew.gossamer_at(p)));
}

#[test]
fn glyphs_and_wash_read_the_morning() {
    let mut dew = bare();
    let head = pt(20, 10);
    assert_eq!(dew.glyph_at(head), None);
    dew.set_dew(head, 8);
    assert_eq!(dew.glyph_at(head), Some('💧'));
    assert!(dew.wash_at(head).is_some());
    dew.set_gossamer(head);
    assert_eq!(dew.glyph_at(head), Some('✦'));
    assert!(dew.color_at(head).is_some());
}

#[test]
fn deterministic_same_meadow_same_morning() {
    let fields = Fields::new(6, 8, 10_000);
    let mut a = bare();
    let mut b = bare();
    run(&mut a, 300, pt(5, 5), SunPhase::Night, Front::Rain, &fields);
    run(&mut b, 300, pt(5, 5), SunPhase::Night, Front::Rain, &fields);
    assert_eq!(a.dew, b.dew);
    assert_eq!(a.fog, b.fog);
    assert_eq!(a.heavy_cells, b.heavy_cells);
}

#[test]
fn reset_keeps_view_and_clears_ledger() {
    let mut dew = bare();
    let fields = Fields::new(6, 8, 10_000);
    run(&mut dew, 240, pt(1, 1), SunPhase::Night, Front::Clear, &fields);
    assert!(dew.dewfalls >= 1);
    assert!(!dew.toggle_view());
    dew.reset(9, 40, 20);
    assert!(!dew.view);
    assert_eq!(dew.dewfalls, 0);
    assert_eq!(dew.heavy_cells, 0);
}

#[test]
fn hud_and_summary_speak() {
    let mut dew = bare();
    let fields = Fields::new(6, 8, 10_000);
    run(&mut dew, 240, pt(1, 1), SunPhase::Night, Front::Clear, &fields);
    assert!(dew.hud_label().contains("heavy"));
    assert!(dew.hud_label().contains("[{]"));
    assert!(dew.summary_lines()[0].contains("Dew:"));
}

#[test]
fn game_layer_ticks_and_toggles() {
    let mut game =
        Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.ensure_dew();
    assert!(game.dew.is_generated());
    let before = game.dew.view;
    assert_eq!(game.toggle_dew_view(), !before);
    for _ in 0..600 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
    }
    assert!(game.dew.ticks > 0, "dew ticked in a real game");
    assert!(game.dew.hud_label().contains("heavy"));
}

#[test]
fn dew_engine_serde_round_trips() {
    let mut dew = bare();
    dew.set_dew(pt(10, 10), 7);
    dew.drinks = 3;
    let json = serde_json::to_string(&dew).expect("serialize");
    let restored: DewEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(restored.dew_at(pt(10, 10)), 7);
    assert_eq!(restored.drinks, 3);
}
