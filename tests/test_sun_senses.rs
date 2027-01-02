//! Sun senses: eyes follow the sun (see `src/game/hunt.rs`
//! chronotypes and `src/game/boss_scent.rs`
//! `sight_radius_in_sun`). Regression context (2027-01-02
//! playtest, `SinglePlayer` seeds 1-5): runs crossed dusk
//! and night (up to 6 phase changes, head_sun 63-78 at
//! night) yet prey sense radii and boss sight were the
//! noon values all run — the sun cycle turned over the
//! board and no eye read it.

use std::collections::HashSet;

use snake_game::game::{
    BossScent, BossScentEvent, HuntEngine, Prey, PreyMood,
    PreySpecies, SHAKE_MIN_STREAK, SIGHT_RADIUS, SunPhase,
    sight_radius_in_sun,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn engine_with(prey: Vec<Prey>) -> HuntEngine {
    let mut hunt = HuntEngine::default();
    hunt.reset(42);
    hunt.prey = prey;
    hunt.seeded = true;
    hunt
}

fn tick_in_sun(
    hunt: &mut HuntEngine,
    head: Point,
    phase: SunPhase,
    local_sun: u8,
) {
    let occupied = HashSet::new();
    hunt.tick_with_sun(
        40,
        20,
        &occupied,
        &[head],
        head,
        None,
        None,
        None,
        None,
        false,
        None,
        (0, 0),
        None,
        None,
        Some((phase, &|_| local_sun)),
    );
}

#[test]
fn chronotypes_bend_sense_radius_by_phase() {
    // Mouse (nocturnal): keenest at night, dullest at noon.
    assert_eq!(
        PreySpecies::Mouse.sense_radius_in_sun(SunPhase::Night, 40),
        7
    );
    assert_eq!(
        PreySpecies::Mouse.sense_radius_in_sun(SunPhase::Day, 255),
        3
    );
    // Hare (crepuscular): dawn/dusk are its hours.
    assert_eq!(
        PreySpecies::Hare.sense_radius_in_sun(SunPhase::Dusk, 120),
        8
    );
    assert_eq!(
        PreySpecies::Hare.sense_radius_in_sun(SunPhase::Night, 40),
        4
    );
    // Fawn (diurnal): sharp by day, near-blind at night —
    // the alert band vanishes, radius meets flee radius.
    assert_eq!(
        PreySpecies::Fawn.sense_radius_in_sun(SunPhase::Day, 255),
        9
    );
    assert_eq!(
        PreySpecies::Fawn.sense_radius_in_sun(SunPhase::Night, 40),
        PreySpecies::Fawn.flee_radius()
    );
    assert_eq!(PreySpecies::Mouse.chronotype(), "nocturnal");
    assert_eq!(PreySpecies::Hare.chronotype(), "crepuscular");
    assert_eq!(PreySpecies::Fawn.chronotype(), "diurnal");
}

#[test]
fn deep_shade_at_the_prey_cell_bends_eyes_further() {
    // Same noon, prey standing in deep shade: the fawn
    // loses a cell, the mouse gains one.
    assert_eq!(
        PreySpecies::Fawn.sense_radius_in_sun(SunPhase::Day, 30),
        8
    );
    assert_eq!(
        PreySpecies::Mouse.sense_radius_in_sun(SunPhase::Day, 30),
        4
    );
    // Radius never drops below the flee radius.
    for species in [
        PreySpecies::Mouse,
        PreySpecies::Hare,
        PreySpecies::Fawn,
    ] {
        for phase in [
            SunPhase::Dawn,
            SunPhase::Day,
            SunPhase::Dusk,
            SunPhase::Night,
        ] {
            assert!(
                species.sense_radius_in_sun(phase, 0)
                    >= species.flee_radius()
            );
        }
    }
}

#[test]
fn mood_for_sun_moves_the_alert_band() {
    // A head 7 cells out alerts a day fawn, not a night one.
    assert_eq!(
        HuntEngine::mood_for_sun(
            PreySpecies::Fawn,
            7,
            100.0,
            SunPhase::Day,
            255
        ),
        PreyMood::Alert
    );
    assert_eq!(
        HuntEngine::mood_for_sun(
            PreySpecies::Fawn,
            7,
            100.0,
            SunPhase::Night,
            40
        ),
        PreyMood::Grazing
    );
    // A head 6 cells out is invisible to a noon mouse and
    // plain to a midnight one.
    assert_eq!(
        HuntEngine::mood_for_sun(
            PreySpecies::Mouse,
            6,
            100.0,
            SunPhase::Day,
            255
        ),
        PreyMood::Grazing
    );
    assert_eq!(
        HuntEngine::mood_for_sun(
            PreySpecies::Mouse,
            6,
            100.0,
            SunPhase::Night,
            40
        ),
        PreyMood::Alert
    );
}

#[test]
fn night_hides_the_head_from_a_fawn_and_ledgers_it() {
    let head = pt(20, 10);
    // Fawn 7 cells away: alert by day...
    let mut day =
        engine_with(vec![Prey::new(pt(27, 10), PreySpecies::Fawn)]);
    tick_in_sun(&mut day, head, SunPhase::Day, 255);
    assert_eq!(day.prey[0].mood(), PreyMood::Alert);
    // ...grazing at night, and the sun ledger proves why.
    let mut night =
        engine_with(vec![Prey::new(pt(27, 10), PreySpecies::Fawn)]);
    tick_in_sun(&mut night, head, SunPhase::Night, 40);
    assert_eq!(night.prey[0].mood(), PreyMood::Grazing);
    assert_eq!(night.sun_hidden_ticks, 1);
    assert_eq!(night.sun_keen_ticks, 0);
}

#[test]
fn midnight_sharpens_a_mouse_and_ledgers_it() {
    let head = pt(20, 10);
    let mut noon =
        engine_with(vec![Prey::new(pt(26, 10), PreySpecies::Mouse)]);
    tick_in_sun(&mut noon, head, SunPhase::Day, 255);
    assert_eq!(noon.prey[0].mood(), PreyMood::Grazing);
    let mut midnight =
        engine_with(vec![Prey::new(pt(26, 10), PreySpecies::Mouse)]);
    tick_in_sun(&mut midnight, head, SunPhase::Night, 40);
    assert_eq!(midnight.prey[0].mood(), PreyMood::Alert);
    assert_eq!(midnight.sun_keen_ticks, 1);
    assert_eq!(midnight.sun_hidden_ticks, 0);
}

#[test]
fn boss_sight_radius_shrinks_after_dark() {
    assert_eq!(sight_radius_in_sun(SunPhase::Day), SIGHT_RADIUS);
    assert!(sight_radius_in_sun(SunPhase::Dawn) < SIGHT_RADIUS);
    assert!(
        sight_radius_in_sun(SunPhase::Night)
            < sight_radius_in_sun(SunPhase::Dusk)
    );
}

#[test]
fn exposed_head_at_night_keeps_a_searching_boss_searching() {
    let head = pt(20, 10);
    let shake = |scent: &mut BossScent| {
        scent.observe_with_sun(
            head,
            true,
            SHAKE_MIN_STREAK,
            Some(10),
            false,
            SIGHT_RADIUS,
        )
    };
    // By day, breaking cover 9 cells out reacquires at once.
    let mut day = BossScent::default();
    assert_eq!(shake(&mut day), Some(BossScentEvent::Shaken));
    assert_eq!(
        day.observe_with_sun(
            head,
            false,
            0,
            Some(9),
            true,
            sight_radius_in_sun(SunPhase::Day),
        ),
        Some(BossScentEvent::Reacquired)
    );
    // At night the same exposed head is beyond boss sight:
    // the search continues instead of snapping back.
    let mut night = BossScent::default();
    assert_eq!(shake(&mut night), Some(BossScentEvent::Shaken));
    assert_eq!(
        night.observe_with_sun(
            head,
            false,
            0,
            Some(9),
            true,
            sight_radius_in_sun(SunPhase::Night),
        ),
        None
    );
    assert!(night.searching());
}
