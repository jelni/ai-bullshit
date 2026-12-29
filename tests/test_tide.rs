//! Tide Engine tests: lunar phase, spring/neap
//! amplitude, surge, inundation, mudflat and pools,
//! wrack, gifts and wash-away, determinism, and
//! game-layer integration.

use snake_game::game::{
    Difficulty, Front, Game, GameState, GiftKind, MoonPhase, Theme,
    TideEngine, TideEvent, TideFields, front_surge_milli,
    inundation_strength, moon_phase_at, mudflat_strength,
    tide_level_milli, tide_rising, ticks_to_turn,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn bare() -> TideEngine {
    let mut tide = TideEngine::default();
    tide.reset(7, 40, 20);
    tide.ensure(7, 40, 20);
    tide
}

/// A river down x=5, shallows at x=6..=7, ground
/// rising away from the water, damp near shore.
struct Fields {
    depth: Vec<u8>,
    ground: Vec<u8>,
    moisture: Vec<u8>,
    density: Vec<u8>,
    flame: Vec<u8>,
}

impl Fields {
    fn new() -> Self {
        let mut depth = vec![0u8; 40 * 20];
        let mut ground = vec![0u8; 40 * 20];
        let mut moisture = vec![0u8; 40 * 20];
        for y in 0..20usize {
            for x in 0..40usize {
                let idx = y * 40 + x;
                let dist = x.abs_diff(5);
                depth[idx] = match x {
                    5 => 3,
                    6 | 7 => 1,
                    _ => 0,
                };
                ground[idx] =
                    u8::try_from(dist.min(9)).unwrap_or(9);
                moisture[idx] =
                    if dist <= 3 { 8 } else { 2 };
            }
        }
        Self {
            depth,
            ground,
            moisture,
            density: vec![3; 40 * 20],
            flame: vec![0; 40 * 20],
        }
    }

    fn view(&self) -> TideFields<'_> {
        TideFields {
            depth: &self.depth,
            ground: &self.ground,
            moisture: &self.moisture,
            density: &self.density,
            flame: &self.flame,
        }
    }
}

fn run(
    engine: &mut TideEngine,
    ticks: u32,
    front: Front,
    fields: &Fields,
) -> Vec<TideEvent> {
    let mut all = Vec::new();
    for _ in 0..ticks {
        all.extend(engine.on_tick(pt(20, 10), front, &fields.view()));
    }
    all
}

#[test]
fn moon_turns_through_eight_phases() {
    assert_eq!(moon_phase_at(0), MoonPhase::New);
    assert_eq!(moon_phase_at(600), MoonPhase::WaxingCrescent);
    assert_eq!(moon_phase_at(1_200), MoonPhase::FirstQuarter);
    assert_eq!(moon_phase_at(2_400), MoonPhase::Full);
    assert_eq!(moon_phase_at(4_200), MoonPhase::WaningCrescent);
    assert_eq!(moon_phase_at(4_800), MoonPhase::New);
    assert_eq!(MoonPhase::Full.illumination_permille(), 1_000);
    assert_eq!(MoonPhase::New.illumination_permille(), 0);
}

#[test]
fn spring_pulls_harder_than_neap() {
    let spring =
        tide_level_milli(300, MoonPhase::Full, Front::Clear);
    let neap =
        tide_level_milli(300, MoonPhase::FirstQuarter, Front::Clear);
    assert_eq!(spring, 2_600);
    assert_eq!(neap, 910);
    assert!(MoonPhase::New.is_spring());
    assert!(MoonPhase::LastQuarter.is_neap());
}

#[test]
fn low_slack_is_the_mirror_of_high() {
    assert_eq!(
        tide_level_milli(0, MoonPhase::Full, Front::Clear),
        -2_600
    );
    assert!(tide_rising(100));
    assert!(!tide_rising(400));
    assert_eq!(ticks_to_turn(0), 300);
    assert_eq!(ticks_to_turn(300), 300);
    assert_eq!(ticks_to_turn(599), 1);
}

#[test]
fn storm_front_piles_on_surge() {
    assert_eq!(front_surge_milli(Front::Storm), 900);
    assert_eq!(front_surge_milli(Front::Gale), 600);
    assert!(front_surge_milli(Front::Frost) < 0);
    assert_eq!(
        tide_level_milli(300, MoonPhase::Full, Front::Storm),
        3_500
    );
}

#[test]
fn inundation_needs_low_ground_near_water() {
    // Low dry shore at spring high water floods deep.
    assert!(inundation_strength(2_600, 0, 0, 0, 1) >= 6);
    // High ground stays dry.
    assert_eq!(inundation_strength(2_600, 6, 0, 0, 1), 0);
    // Far inland stays dry.
    assert_eq!(inundation_strength(2_600, 0, 0, 0, 5), 0);
    // Open water and flame take no new flooding.
    assert_eq!(inundation_strength(2_600, 0, 2, 0, 0), 0);
    assert_eq!(inundation_strength(2_600, 0, 0, 3, 1), 0);
    // Neap high water barely fingers the shore.
    assert!(
        inundation_strength(910, 0, 0, 0, 1)
            < inundation_strength(2_600, 0, 0, 0, 1)
    );
}

#[test]
fn mudflat_only_at_low_water() {
    assert!(mudflat_strength(-2_600, 1, 1, 8, 0, 1) >= 6);
    assert_eq!(mudflat_strength(0, 1, 1, 8, 0, 1), 0);
    // Deep water never drains bare.
    assert_eq!(mudflat_strength(-2_600, 0, 4, 8, 0, 0), 0);
    // Dry high ground is not flat.
    assert_eq!(mudflat_strength(-2_600, 6, 0, 2, 0, 5), 0);
}

#[test]
fn gift_kinds_pay_by_rarity() {
    assert_eq!(GiftKind::Shell.points(), 8);
    assert!(GiftKind::Amber.points() > GiftKind::Shell.points());
    assert!(
        GiftKind::GlassFloat.points() > GiftKind::Amber.points()
    );
    assert_eq!(GiftKind::from_roll(0), GiftKind::GlassFloat);
    assert_eq!(GiftKind::from_roll(2), GiftKind::Amber);
    assert_eq!(GiftKind::from_roll(9), GiftKind::Shell);
}

#[test]
fn spring_tide_announces_itself() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(0);
    let events = run(&mut engine, 5, Front::Clear, &fields);
    assert!(
        events.iter().any(|event| matches!(
            event,
            TideEvent::SpringTide { .. }
        )),
        "spring tide announced: {events:?}"
    );
    assert_eq!(engine.spring_tides, 1);
}

#[test]
fn high_water_floods_the_low_shore() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(250);
    let events = run(&mut engine, 10, Front::Clear, &fields);
    assert!(
        events.iter().any(|event| matches!(
            event,
            TideEvent::HighWater { .. }
        )),
        "high water announced: {events:?}"
    );
    assert!(engine.flooded_cells > 0);
    assert!(engine.inundation_at(pt(8, 10)) > 0);
    assert_eq!(engine.display_state(), "high water");
}

#[test]
fn storm_surge_event_on_high_water() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(250);
    let events = run(&mut engine, 10, Front::Storm, &fields);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, TideEvent::Surge { .. })),
        "surge announced: {events:?}"
    );
    assert_eq!(engine.surges, 1);
}

#[test]
fn low_water_exposes_flat_and_leaves_gifts() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(480);
    let events = run(&mut engine, 60, Front::Clear, &fields);
    assert!(
        events.iter().any(|event| matches!(
            event,
            TideEvent::LowWater { .. }
        )),
        "low water announced: {events:?}"
    );
    assert!(engine.mudflat_cells > 0);
    assert!(engine.peak_mudflat > 0);
    assert!(
        engine.gifts_spawned >= 1,
        "the ebb left gifts on the flat"
    );
}

#[test]
fn ebb_lays_a_wrack_line() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(250);
    run(&mut engine, 200, Front::Clear, &fields);
    assert!(
        engine.wrack_cells > 0 || engine.high_waters >= 1,
        "wrack or high water recorded"
    );
}

#[test]
fn head_collects_a_gift() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(100);
    engine.add_gift(pt(20, 10), GiftKind::Amber);
    let events = engine.on_tick(pt(20, 10), Front::Clear, &fields.view());
    assert!(
        events.iter().any(|event| matches!(
            event,
            TideEvent::Gift { points: 18, .. }
        )),
        "gift collected: {events:?}"
    );
    assert_eq!(engine.gifts_collected, 1);
    assert_eq!(engine.gift_points, 18);
}

#[test]
fn returning_flood_washes_gifts_away() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(290);
    // x=8 is dry low shore: deep under spring high.
    engine.add_gift(pt(8, 10), GiftKind::Shell);
    let events = run(&mut engine, 5, Front::Clear, &fields);
    assert!(
        events.iter().any(|event| matches!(
            event,
            TideEvent::WashedAway { .. }
        )),
        "gift washed away: {events:?}"
    );
    assert!(engine.gifts.is_empty());
}

#[test]
fn full_cycle_turns_both_ways() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(0);
    run(&mut engine, 1_200, Front::Clear, &fields);
    assert!(engine.high_waters >= 1);
    assert!(engine.low_waters >= 1);
    assert!(engine.peak_level_milli >= 1_500);
    assert!(engine.lowest_level_milli <= -1_200);
}

#[test]
fn glyphs_and_wash_speak() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(290);
    run(&mut engine, 5, Front::Clear, &fields);
    assert!(engine.inundation_at(pt(8, 10)) > 0);
    assert!(engine.inundation_at(pt(4, 10)) >= 3);
    assert_eq!(engine.glyph_at(pt(4, 10)), Some('≋'));
    assert!(engine.color_at(pt(4, 10)).is_some());
    assert!(engine.wash_at(pt(4, 10)).is_some());
    engine.add_gift(pt(20, 10), GiftKind::Shell);
    assert_eq!(engine.glyph_at(pt(20, 10)), Some('🐚'));
}

#[test]
fn deterministic_same_shore_same_tide() {
    let fields = Fields::new();
    let mut a = bare();
    let mut b = bare();
    run(&mut a, 1_800, Front::Rain, &fields);
    run(&mut b, 1_800, Front::Rain, &fields);
    assert_eq!(a.level_milli, b.level_milli);
    assert_eq!(a.inundation, b.inundation);
    assert_eq!(a.mudflat, b.mudflat);
    assert_eq!(a.gifts_spawned, b.gifts_spawned);
    assert_eq!(a.high_waters, b.high_waters);
}

#[test]
fn reset_keeps_view_and_clears_ledger() {
    let fields = Fields::new();
    let mut engine = bare();
    engine.set_clock(250);
    run(&mut engine, 60, Front::Clear, &fields);
    engine.toggle_view();
    let view = engine.view;
    engine.reset(9, 40, 20);
    assert_eq!(engine.view, view);
    assert_eq!(engine.high_waters, 0);
    assert!(engine.gifts.is_empty());
}

#[test]
fn hud_and_summary_speak() {
    let fields = Fields::new();
    let mut engine = bare();
    run(&mut engine, 60, Front::Clear, &fields);
    assert!(engine.hud_label().contains("[~]"));
    assert!(engine.hud_label().contains("turn"));
    assert!(engine.summary_lines()[0].contains("Tide"));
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
    game.ensure_tide();
    assert!(game.tide.is_generated());
    let before = game.tide.view;
    assert_eq!(game.toggle_tide_view(), !before);
    for _ in 0..600 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
    }
    assert!(game.tide.ticks > 0, "tide ticked in a real game");
    assert!(game.tide.hud_label().contains("[~]"));
}

#[test]
fn tide_engine_serde_round_trips() {
    let fields = Fields::new();
    let mut engine = bare();
    run(&mut engine, 300, Front::Clear, &fields);
    let json = serde_json::to_string(&engine).expect("serialize");
    let back: TideEngine =
        serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back.level_milli, engine.level_milli);
    assert_eq!(back.inundation, engine.inundation);
    assert_eq!(back.high_waters, engine.high_waters);
}
