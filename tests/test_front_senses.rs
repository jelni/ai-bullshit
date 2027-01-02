//! Front senses: weather bends the hunt (see
//! `src/game/season.rs` `Front::senses`, `src/game/hunt.rs`,
//! and `src/game/boss_scent.rs`). Regression context
//! (2027-01-02 audit): fronts already painted the board,
//! flooded and froze the land, grew and wilted flora, and
//! drove the wind — but no eye or nose read them. A boss
//! saw 12 cells through fog exactly as through clear noon,
//! rain never washed its scent trail, snow kept no tracks,
//! and prey sensed the head at sun-only radii in a storm.

use std::collections::HashSet;

use snake_game::game::{
    BossScent, BossScentEvent, Front, HuntEngine, Prey,
    PreyMood, PreySpecies, SHAKE_MIN_STREAK, SENSE_RADIUS,
    SIGHT_RADIUS, SunPhase, sight_radius_in_weather,
};
use snake_game::snake::Point;

fn pt(x: u16, y: u16) -> Point {
    Point { x, y }
}

#[test]
fn clear_front_is_the_baseline() {
    let senses = Front::Clear.senses(1);
    assert_eq!(senses.sight_delta, 0);
    assert_eq!(senses.prey_delta, 0);
    assert_eq!(senses.boss_nose, SENSE_RADIUS);
    assert_eq!(senses.shake_delta, 0);
    assert_eq!(senses.exposed_delta, 0);
    assert_eq!(
        sight_radius_in_weather(SunPhase::Day, senses),
        SIGHT_RADIUS
    );
    assert_eq!(
        PreySpecies::Fawn.sense_radius_in_weather(
            SunPhase::Day,
            255,
            senses
        ),
        PreySpecies::Fawn.sense_radius_in_sun(SunPhase::Day, 255)
    );
}

#[test]
fn fog_blinds_eyes_but_scent_pools() {
    let fog = Front::Fog.senses(1);
    // Boss sight collapses, prey sense shrinks...
    assert!(
        sight_radius_in_weather(SunPhase::Day, fog)
            < SIGHT_RADIUS - 2
    );
    assert!(
        PreySpecies::Fawn.sense_radius_in_weather(
            SunPhase::Day,
            255,
            fog
        ) < PreySpecies::Fawn
            .sense_radius_in_sun(SunPhase::Day, 255)
    );
    // ...but scent hangs in fog: the boss nose reaches
    // farther than on a clear day. Stealth in fog is
    // real, and so is getting smelled.
    assert!(fog.boss_nose > SENSE_RADIUS);
    // Intensity deepens the murk, never below a floor.
    let thick = Front::Fog.senses(3);
    assert!(thick.sight_delta < fog.sight_delta);
    assert!(sight_radius_in_weather(SunPhase::Night, thick) >= 4);
}

#[test]
fn rain_washes_the_trail_and_shakes_faster() {
    let rain = Front::Rain.senses(1);
    assert!(rain.boss_nose < SENSE_RADIUS);
    assert!(rain.shake_delta < 0);
    assert!(rain.exposed_delta > 0);
    let head = pt(20, 10);
    // A conceal streak one short of the clear-day shake
    // already shakes a rain-soaked boss...
    let mut wet = BossScent::default();
    assert_eq!(
        wet.observe_with_front(
            head,
            true,
            SHAKE_MIN_STREAK - 1,
            Some(10),
            false,
            sight_radius_in_weather(SunPhase::Day, rain),
            rain,
        ),
        Some(BossScentEvent::Shaken)
    );
    assert_eq!(wet.weather_shakes, 1);
    // ...and does not shake it under a clear sky.
    let mut dry = BossScent::default();
    assert_eq!(
        dry.observe_with_front(
            head,
            true,
            SHAKE_MIN_STREAK - 1,
            Some(10),
            false,
            SIGHT_RADIUS,
            Front::Clear.senses(1),
        ),
        None
    );
    assert!(!dry.searching());
}

#[test]
fn snow_keeps_tracks_and_shakes_slower() {
    let snow = Front::Snowfall.senses(1);
    assert!(snow.boss_nose > SENSE_RADIUS);
    assert!(snow.shake_delta > 0);
    let head = pt(20, 10);
    // The clear-day shake streak is not enough in snow:
    // your tracks are right there.
    let mut scent = BossScent::default();
    assert_eq!(
        scent.observe_with_front(
            head,
            true,
            SHAKE_MIN_STREAK,
            Some(10),
            false,
            sight_radius_in_weather(SunPhase::Day, snow),
            snow,
        ),
        None
    );
    assert!(!scent.searching());
    // A longer disappearance still shakes it.
    assert_eq!(
        scent.observe_with_front(
            head,
            true,
            SHAKE_MIN_STREAK + 4,
            Some(10),
            false,
            sight_radius_in_weather(SunPhase::Day, snow),
            snow,
        ),
        Some(BossScentEvent::Shaken)
    );
    // And a concealed head three cells out is smelled
    // through the snow where clear air would hide it.
    let mut nose = BossScent::default();
    nose.observe_with_front(
        head,
        true,
        SHAKE_MIN_STREAK + 4,
        Some(10),
        false,
        SIGHT_RADIUS,
        snow,
    );
    assert!(nose.searching());
    assert_eq!(
        nose.observe_with_front(
            head,
            true,
            SHAKE_MIN_STREAK + 4,
            Some(SENSE_RADIUS + 1),
            false,
            SIGHT_RADIUS,
            snow,
        ),
        Some(BossScentEvent::Reacquired)
    );
}

#[test]
fn storm_masks_an_exposed_head_longer() {
    let storm = Front::Storm.senses(2);
    let head = pt(20, 10);
    let mut scent = BossScent::default();
    assert_eq!(
        scent.observe_with_front(
            head,
            true,
            SHAKE_MIN_STREAK,
            Some(10),
            false,
            sight_radius_in_weather(SunPhase::Day, storm),
            storm,
        ),
        Some(BossScentEvent::Shaken)
    );
    // Exposed beyond storm sight: the search outlasts the
    // clear-day exposed budget.
    for _ in 0..40 {
        assert_eq!(
            scent.observe_with_front(
                head,
                false,
                0,
                Some(9),
                true,
                sight_radius_in_weather(SunPhase::Day, storm),
                storm,
            ),
            None
        );
    }
    assert!(scent.searching());
}

#[test]
fn fog_hides_the_head_from_prey_and_ledgers_it() {
    let head = pt(20, 10);
    let tick = |hunt: &mut HuntEngine, front: Front| {
        let occupied = HashSet::new();
        hunt.tick_with_weather(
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
            Some((SunPhase::Day, &|_| 255)),
            Some(front.senses(1)),
        );
    };
    // Fawn 8 cells out: alert under clear noon...
    let mut clear = HuntEngine::default();
    clear.reset(42);
    clear.prey = vec![Prey::new(pt(28, 10), PreySpecies::Fawn)];
    clear.seeded = true;
    tick(&mut clear, Front::Clear);
    assert_eq!(clear.prey[0].mood(), PreyMood::Alert);
    assert_eq!(clear.front_hidden_ticks, 0);
    // ...grazing in fog, and the weather ledger proves why.
    let mut fog = HuntEngine::default();
    fog.reset(42);
    fog.prey = vec![Prey::new(pt(28, 10), PreySpecies::Fawn)];
    fog.seeded = true;
    tick(&mut fog, Front::Fog);
    assert_eq!(fog.prey[0].mood(), PreyMood::Grazing);
    assert_eq!(fog.front_hidden_ticks, 1);
}
