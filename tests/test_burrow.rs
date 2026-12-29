//! Burrow Engine tests: founder systems, worm soil
//! dynamics, digging and molehills, vibration and
//! concealment, the concealed catch, worm feasts,
//! shelter, flood collapse and relocation, prey
//! dives, recolonization, determinism, and game-layer
//! integration.

use snake_game::game::{
    BurrowEngine, BurrowEvent, BurrowFields, Difficulty, Front,
    Game, GameState, MoleState, SunPhase, Theme, worms_surface,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

/// Bare board, nothing seeded yet.
fn bare() -> BurrowEngine {
    let mut burrow = BurrowEngine::default();
    burrow.reset(7, 40, 20);
    burrow.ensure(7, 40, 20);
    burrow
}

/// Landscape fields for a staged burrow. Kind 1 is
/// grass, 3 brush, 4 canopy.
struct Fields {
    density: Vec<u8>,
    kind: Vec<u8>,
    moisture: Vec<u8>,
    depth: Vec<u8>,
    flame: Vec<u8>,
    fertility: Vec<u8>,
    hyphae: Vec<u8>,
    level: Vec<u8>,
}

impl Fields {
    fn new(density: u8, kind: u8, moisture: u8) -> Self {
        Self {
            density: vec![density; 40 * 20],
            kind: vec![kind; 40 * 20],
            moisture: vec![moisture; 40 * 20],
            depth: vec![0; 40 * 20],
            flame: vec![0; 40 * 20],
            fertility: vec![4; 40 * 20],
            hyphae: vec![3; 40 * 20],
            level: vec![4; 40 * 20],
        }
    }

    fn view(&self) -> BurrowFields<'_> {
        BurrowFields {
            density: &self.density,
            kind: &self.kind,
            moisture: &self.moisture,
            depth: &self.depth,
            flame: &self.flame,
            fertility: &self.fertility,
            hyphae: &self.hyphae,
            level: &self.level,
        }
    }

    fn idx(&self, point: Point) -> usize {
        usize::from(point.y) * 40 + usize::from(point.x)
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "test driver mirrors the tick signature"
)]
fn run(
    burrow: &mut BurrowEngine,
    ticks: u64,
    head: Point,
    concealed: bool,
    sprinting: bool,
    phase: SunPhase,
    front: Front,
    fields: &Fields,
) -> Vec<BurrowEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        events.extend(burrow.on_tick(
            head,
            concealed,
            sprinting,
            phase,
            front,
            &fields.view(),
        ));
    }
    events
}

#[test]
fn worms_surface_in_rain_and_at_night() {
    assert!(worms_surface(Front::Rain, SunPhase::Day));
    assert!(worms_surface(Front::Storm, SunPhase::Day));
    assert!(worms_surface(Front::Clear, SunPhase::Night));
    assert!(worms_surface(Front::Clear, SunPhase::Dawn));
    assert!(!worms_surface(Front::Clear, SunPhase::Day));
    assert!(!worms_surface(Front::Heatwave, SunPhase::Day));
}

#[test]
fn founder_systems_raise_tenants() {
    let mut burrow = bare();
    let fields = Fields::new(4, 1, 5);
    run(
        &mut burrow,
        30,
        pt(39, 19),
        false,
        false,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert!(burrow.system_count() >= 1, "systems seeded");
    assert!(!burrow.moles.is_empty(), "tenants moved in");
    assert!(burrow.tunnel_cells() >= 5, "starter tunnels");
    assert!(
        burrow.worm.iter().any(|&w| w >= 5),
        "worm field seeded in damp grass"
    );
}

#[test]
fn barren_board_still_gets_a_fallback_system() {
    let mut burrow = bare();
    // Bare, dry, infertile: the fallback still digs.
    let mut fields = Fields::new(0, 0, 0);
    fields.fertility = vec![0; 40 * 20];
    fields.hyphae = vec![0; 40 * 20];
    run(
        &mut burrow,
        10,
        pt(39, 19),
        false,
        false,
        SunPhase::Dawn,
        Front::Clear,
        &fields,
    );
    assert!(burrow.system_count() >= 1);
    assert_eq!(burrow.moles.len() as u32, burrow.system_count());
}

#[test]
fn moles_dig_tunnels_and_raise_molehills() {
    let mut burrow = bare();
    let fields = Fields::new(4, 1, 6);
    burrow.found_system(pt(10, 10), 6);
    // Pre-seed worms so the first tick does not reseed.
    burrow.generated = true;
    for cell in &mut burrow.worm {
        *cell = 8;
    }
    let before = burrow.tunnel_cells();
    let events = run(
        &mut burrow,
        3000,
        pt(39, 19),
        false,
        false,
        SunPhase::Dusk,
        Front::Clear,
        &fields,
    );
    assert!(
        burrow.tunnel_cells() > before + 10,
        "tunnel network grew: {} -> {}",
        before,
        burrow.tunnel_cells()
    );
    assert!(burrow.mounds_raised >= 1, "molehills raised");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BurrowEvent::MoundRaised { .. })),
        "mound event fired"
    );
    assert!(burrow.mole_meals >= 1, "mole ate worms it dug up");
}

#[test]
fn sprinting_head_is_a_drum_concealed_is_a_rumour() {
    let fields = Fields::new(4, 1, 5);
    // Sprinting at distance 7: felt, mole flees.
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    burrow.moles[0].state = MoleState::Digging;
    run(
        &mut burrow,
        3,
        pt(17, 10),
        false,
        true,
        SunPhase::Dusk,
        Front::Clear,
        &fields,
    );
    assert!(burrow.fled >= 1, "sprint vibration felt");
    // Concealed at distance 4: not felt.
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    burrow.moles[0].state = MoleState::Digging;
    run(
        &mut burrow,
        3,
        pt(14, 10),
        true,
        false,
        SunPhase::Dusk,
        Front::Clear,
        &fields,
    );
    assert_eq!(burrow.fled, 0, "concealment gets closer");
}

#[test]
fn concealed_head_catches_the_mole_it_reaches() {
    let fields = Fields::new(4, 1, 5);
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    let events = run(
        &mut burrow,
        3,
        pt(10, 10),
        true,
        false,
        SunPhase::Dusk,
        Front::Clear,
        &fields,
    );
    assert_eq!(burrow.caught, 1);
    assert!(burrow.moles.is_empty());
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BurrowEvent::MoleCaught { .. }))
    );
}

#[test]
fn unconcealed_head_does_not_catch() {
    let fields = Fields::new(4, 1, 5);
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    burrow.moles[0].state = MoleState::Digging;
    // Head on the mole but visible: it bolts instead.
    run(
        &mut burrow,
        3,
        pt(10, 10),
        false,
        false,
        SunPhase::Dusk,
        Front::Clear,
        &fields,
    );
    assert_eq!(burrow.caught, 0);
}

#[test]
fn rain_brings_worms_up_and_head_eats() {
    let fields = Fields::new(4, 1, 6);
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    for cell in &mut burrow.worm {
        *cell = 8;
    }
    let events = run(
        &mut burrow,
        30,
        pt(20, 10),
        false,
        false,
        SunPhase::Day,
        Front::Rain,
        &fields,
    );
    assert!(burrow.worms_up);
    assert!(burrow.surface_worms >= 8);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BurrowEvent::WormsSurfaced { .. }))
    );
    assert!(burrow.worms_eaten >= 1, "head ate surface worms");
    assert!(burrow.worm_points >= 3);
}

#[test]
fn frost_drives_worms_down() {
    let fields = Fields::new(4, 1, 6);
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    for cell in &mut burrow.worm {
        *cell = 8;
    }
    run(
        &mut burrow,
        30,
        pt(39, 19),
        false,
        false,
        SunPhase::Night,
        Front::Frost,
        &fields,
    );
    assert!(!burrow.worms_up, "frost keeps worms deep");
    assert_eq!(burrow.surface_worms, 0);
}

#[test]
fn tunnel_shelters_the_head() {
    let fields = Fields::new(4, 1, 5);
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    let events = run(
        &mut burrow,
        20,
        pt(10, 10),
        false,
        false,
        SunPhase::Day,
        Front::Clear,
        &fields,
    );
    assert!(burrow.head_sheltered);
    assert!(burrow.shelter_ticks >= 20);
    assert_eq!(burrow.shelter_entries, 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BurrowEvent::Sheltered { .. }))
    );
}

#[test]
fn flood_collapses_tunnels_and_relocates_mole() {
    let mut fields = Fields::new(4, 1, 5);
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    // Drown the home cell; high dry ground elsewhere.
    let home_idx = fields.idx(pt(10, 10));
    fields.depth[home_idx] = 5;
    for cell in &mut fields.level {
        *cell = 8;
    }
    fields.level[home_idx] = 0;
    let events = run(
        &mut burrow,
        64,
        pt(39, 19),
        false,
        false,
        SunPhase::Dusk,
        Front::Storm,
        &fields,
    );
    assert!(
        burrow.flooded >= 1 || burrow.relocated >= 1,
        "flood edited the system"
    );
    assert!(
        events.iter().any(|e| matches!(
            e,
            BurrowEvent::Flooded { .. }
                | BurrowEvent::Relocated { .. }
        ))
    );
    if burrow.relocated >= 1 {
        assert_ne!(burrow.moles[0].home, pt(10, 10));
    }
}

#[test]
fn flame_kills_worms_and_scorches_mounds() {
    let mut fields = Fields::new(4, 1, 5);
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    for cell in &mut burrow.worm {
        *cell = 8;
    }
    let idx = fields.idx(pt(10, 10));
    fields.flame[idx] = 6;
    let mound_before = burrow.mound_at(pt(10, 10));
    run(
        &mut burrow,
        32,
        pt(39, 19),
        false,
        false,
        SunPhase::Dusk,
        Front::Clear,
        &fields,
    );
    assert_eq!(burrow.worm_at(pt(10, 10)), 0);
    assert!(burrow.mound_at(pt(10, 10)) < mound_before);
}

#[test]
fn prey_can_dive_at_entrances_with_cooldown() {
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    assert!(burrow.prey_can_dive(pt(10, 10)));
    assert!(!burrow.prey_can_dive(pt(30, 15)));
    burrow.note_prey_escape();
    assert_eq!(burrow.prey_escapes, 1);
    assert!(
        !burrow.prey_can_dive(pt(10, 10)),
        "cooldown after a dive"
    );
}

#[test]
fn empty_system_is_recolonized() {
    let fields = Fields::new(4, 1, 5);
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    // Catch the tenant, then wait out the vacancy.
    run(
        &mut burrow,
        3,
        pt(10, 10),
        true,
        false,
        SunPhase::Dusk,
        Front::Clear,
        &fields,
    );
    assert!(burrow.moles.is_empty());
    let events = run(
        &mut burrow,
        1000,
        pt(39, 19),
        false,
        false,
        SunPhase::Dusk,
        Front::Clear,
        &fields,
    );
    assert_eq!(burrow.recolonized, 1);
    assert_eq!(burrow.moles.len(), 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BurrowEvent::Recolonized { .. }))
    );
}

#[test]
fn moles_sleep_in_bouts_and_deep_in_frost() {
    let fields = Fields::new(4, 1, 5);
    // Polyphasic: over a long day the mole both digs
    // and sleeps, so a run that dies before dusk
    // still meets a working tenant.
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    let mut slept = false;
    let mut dug = false;
    for _ in 0..1200 {
        burrow.on_tick(
            pt(39, 19),
            false,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields.view(),
        );
        slept |= burrow.moles[0].state == MoleState::Sleeping;
        dug |= burrow.tunnels_dug > 0;
    }
    assert!(slept, "day sleep bouts happen");
    assert!(dug, "day digging bouts happen");
    // Frost is deep sleep.
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    run(
        &mut burrow,
        30,
        pt(39, 19),
        false,
        false,
        SunPhase::Day,
        Front::Frost,
        &fields,
    );
    assert_eq!(burrow.moles[0].state, MoleState::Sleeping);
    assert_eq!(burrow.colony_state(), "sleeping");
}

#[test]
fn leaf_fall_stores_food() {
    let fields = Fields::new(4, 1, 6);
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    burrow.generated = true;
    for cell in &mut burrow.worm {
        *cell = 9;
    }
    run(
        &mut burrow,
        600,
        pt(39, 19),
        false,
        false,
        SunPhase::Day,
        Front::LeafFall,
        &fields,
    );
    assert!(
        burrow.moles[0].store >= 1,
        "winter larder stocked: {}",
        burrow.moles[0].store
    );
}

#[test]
fn glyphs_and_hud_read_the_tenants() {
    let mut burrow = bare();
    burrow.found_system(pt(10, 10), 6);
    assert_eq!(burrow.glyph_at(pt(10, 10)), Some('M'));
    burrow.moles[0].pos = pt(12, 10);
    assert_eq!(burrow.glyph_at(pt(10, 10)), Some('◎'));
    assert!(burrow.hud_label().contains("[}]"));
    assert!(burrow.color_at(pt(10, 10)).is_some());
    assert!(burrow.wash_at(pt(10, 10)).is_some());
    assert!(!burrow.summary_lines().is_empty());
}

#[test]
fn same_meadow_same_tenants() {
    let fields = Fields::new(4, 1, 5);
    let mut a = bare();
    let mut b = bare();
    for burrow in [&mut a, &mut b] {
        run(
            burrow,
            600,
            pt(39, 19),
            false,
            false,
            SunPhase::Dusk,
            Front::Clear,
            &fields,
        );
    }
    assert_eq!(a.moles.len(), b.moles.len());
    assert_eq!(a.tunnel, b.tunnel);
    assert_eq!(a.worm, b.worm);
    assert_eq!(a.mounds_raised, b.mounds_raised);
}

#[test]
fn toggle_view_flips_and_counts() {
    let mut burrow = bare();
    assert!(burrow.view);
    assert!(!burrow.toggle_view());
    assert!(burrow.toggle_view());
    assert_eq!(burrow.toggles, 2);
}

#[test]
fn game_layer_digs_the_tenants() {
    let mut game =
        Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(42);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    for _ in 0..600 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
    }
    assert!(
        game.burrow.system_count() >= 1,
        "systems founded in a real game"
    );
    assert!(
        game.burrow.tunnel_cells() >= 5,
        "tunnels dug in a real game: {}",
        game.burrow.tunnel_cells()
    );
    assert!(game.burrow.hud_label().contains("moles"));
}
