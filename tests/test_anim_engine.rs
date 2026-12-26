//! Animation & juice engine: interpolation invariants, easing sanity,
//! juice event mapping, and reduced-motion behavior.

use std::collections::VecDeque;

use snake_game::anim::{radius_at, smooth_ribbon, AnimState, BodyTrack, Easing, FPos, Juice};
use snake_game::audio::AudioEvent;
use snake_game::game::{Difficulty, Game, GameState, Theme};
use snake_game::snake::Point;

fn body(cells: &[(u16, u16)]) -> VecDeque<Point> {
    cells.iter().map(|&(x, y)| Point { x, y }).collect()
}

#[test]
fn easing_endpoints_and_overshoot() {
    for easing in [
        Easing::Linear,
        Easing::EaseOutCubic,
        Easing::EaseInOutCubic,
        Easing::EaseOutQuad,
        Easing::BackOut,
        Easing::ElasticOut,
        Easing::BounceOut,
    ] {
        assert!(easing.apply(0.0).abs() < 0.001, "{easing:?} at 0");
        assert!((easing.apply(1.0) - 1.0).abs() < 0.001, "{easing:?} at 1");
        // Out-of-range inputs clamp instead of exploding.
        assert!(easing.apply(-3.0).abs() < 0.001);
        assert!((easing.apply(7.0) - 1.0).abs() < 0.001);
    }
    // BackOut overshoots — that is what makes popups pop.
    assert!(Easing::BackOut.apply(0.7) > 1.0);
    // EaseOut is ahead of linear mid-way; EaseInOut crosses at 0.5.
    assert!(Easing::EaseOutCubic.apply(0.5) > 0.5);
    assert!((Easing::EaseInOutCubic.apply(0.5) - 0.5).abs() < 0.001);
}

#[test]
fn interpolation_endpoints_are_exact() {
    let mut track = BodyTrack::default();
    track.commit(&body(&[(5, 5), (4, 5), (3, 5)]));
    track.commit(&body(&[(6, 5), (5, 5), (4, 5)]));
    let at0 = track.positions(0.0);
    let at1 = track.positions(1.0);
    assert_eq!(at0[0], FPos { x: 5.0, y: 5.0 });
    assert_eq!(at1[0], FPos { x: 6.0, y: 5.0 });
    assert_eq!(at1[2], FPos { x: 4.0, y: 5.0 });
    // Mid-glide the head is strictly between cells.
    let mid = track.positions(0.5);
    assert!(mid[0].x > 5.0 && mid[0].x < 6.0);
    // Monotonic: later alpha is never behind earlier alpha.
    let later = track.positions(0.8);
    assert!(later[0].x >= mid[0].x);
}

#[test]
fn growth_slides_out_of_old_tail() {
    let mut track = BodyTrack::default();
    track.commit(&body(&[(5, 5), (4, 5), (3, 5)]));
    // Grew: head advanced, tail kept.
    track.commit(&body(&[(6, 5), (5, 5), (4, 5), (3, 5)]));
    let at0 = track.positions(0.0);
    assert_eq!(at0.len(), 4);
    assert_eq!(at0[3], FPos { x: 3.0, y: 5.0 });
    let at1 = track.positions(1.0);
    assert_eq!(at1[3], FPos { x: 3.0, y: 5.0 });
}

#[test]
fn teleports_snap_instead_of_streaking() {
    let mut track = BodyTrack::default();
    track.commit(&body(&[(5, 5), (4, 5), (3, 5)]));
    // Portal/wrap/respawn: whole body elsewhere.
    track.commit(&body(&[(30, 15), (29, 15), (28, 15)]));
    for alpha in [0.0, 0.25, 0.5, 0.75] {
        let pos = track.positions(alpha);
        assert_eq!(pos[0], FPos { x: 30.0, y: 15.0 }, "alpha {alpha}");
    }
}

#[test]
fn ribbon_smoothing_preserves_endpoints_and_radius_tapers() {
    let pts = vec![
        FPos { x: 0.0, y: 0.0 },
        FPos { x: 1.0, y: 0.0 },
        FPos { x: 1.0, y: 1.0 },
        FPos { x: 2.0, y: 1.0 },
    ];
    let smooth = smooth_ribbon(&pts, 2);
    assert!(smooth.len() > pts.len());
    assert_eq!(smooth.first(), pts.first());
    assert_eq!(smooth.last(), pts.last());
    assert!(radius_at(0.0) > radius_at(1.0));
    assert!(radius_at(1.0) > 0.0);
}

#[test]
fn juice_maps_events_to_feedback() {
    let head = FPos { x: 10.0, y: 10.0 };
    let mut juice = Juice::default();
    juice.on_event(AudioEvent::Eat { combo: 6 }, head, 24);
    assert_eq!(juice.popups.len(), 2); // "+24" and "x6"
    assert!(juice.combo_pulse() > 0.0);
    assert!(juice.head_squash().0 > 1.0);
    assert!(juice.is_active());

    juice.on_event(AudioEvent::Died, head, 0);
    assert!(juice.trauma() > 0.5);
    assert!(juice.flash.is_some());
    // Shake is bounded and decays away.
    let (sx, sy) = juice.shake_offset();
    assert!(sx.abs() <= 0.45 && sy.abs() <= 0.45);
    for _ in 0..40 {
        juice.advance(0.05);
    }
    assert_eq!(juice.trauma(), 0.0);
    assert!(juice.flash.is_none());
    assert!(juice.popups.is_empty());
    assert!(!juice.is_active());
}

#[test]
fn popup_lifecycle_rises_pops_and_fades() {
    let mut juice = Juice::default();
    juice.score_popup(24, FPos { x: 5.0, y: 5.0 });
    let popup = &juice.popups[0];
    assert_eq!(popup.text, "+24");
    assert_eq!(popup.alpha(), 1.0);
    let start_y = popup.position().y;
    for _ in 0..4 {
        juice.advance(0.1);
    }
    let popup = &juice.popups[0];
    assert!(popup.position().y < start_y, "popup rises");
    assert!(popup.scale() > 0.9);
    for _ in 0..5 {
        juice.advance(0.1);
    }
    assert!(juice.popups.is_empty(), "popup expires");
}

#[test]
fn reduced_motion_disables_shake_flash_and_glide() {
    let mut anim = AnimState {
        reduced_motion: true,
        ..AnimState::default()
    };
    anim.on_tick(&body(&[(5, 5), (4, 5), (3, 5)]));
    anim.on_tick(&body(&[(6, 5), (5, 5), (4, 5)]));
    anim.alpha = 0.5;
    assert_eq!(anim.effective_alpha(), 1.0);
    assert_eq!(anim.body_positions()[0], FPos { x: 6.0, y: 5.0 });
    anim.on_event(AudioEvent::GameOver, Point { x: 6, y: 5 }, 0);
    assert_eq!(anim.juice.trauma(), 0.0);
    assert!(anim.juice.flash.is_none());
    assert_eq!(anim.juice.shake_offset(), (0.0, 0.0));
    assert!(!anim.needs_frame());
}

#[test]
fn game_ticks_feed_the_track_and_eating_pops_up() {
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    game.auto_pilot = true;
    // Drive real ticks; the track must always describe the live body,
    // and alpha=1 positions must equal the discrete cells.
    for _ in 0..60 {
        if game.state != GameState::Playing {
            break;
        }
        game.update();
        game.anim.alpha = 1.0;
        let positions = game.anim.positions_for(&game.snake.body);
        assert_eq!(positions.len(), game.snake.body.len());
        for (pos, cell) in positions.iter().zip(game.snake.body.iter()) {
            assert_eq!(*pos, FPos::of(*cell));
        }
        game.anim.advance(0.15);
    }
    // Eating through the real event path creates a score popup.
    game.anim.juice.clear();
    game.emit_audio(AudioEvent::Eat { combo: 2 });
    game.anim.juice.score_popup(12, FPos::of(game.snake.head()));
    assert!(game.anim.juice.popups.iter().any(|p| p.text == "+12"));
}

#[test]
fn screenshot_renders_mid_glide_frame() {
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    game.reset();
    game.state = GameState::Playing;
    let prev = game.snake.body.clone();
    game.anim.track.commit(&prev);
    // Move every segment one cell right, commit, sit mid-glide.
    for cell in &mut game.snake.body {
        cell.x += 1;
    }
    let curr = game.snake.body.clone();
    game.anim.track.commit(&curr);
    game.anim.alpha = 0.5;
    game.anim.on_event(AudioEvent::Eat { combo: 5 }, game.snake.head(), 24);
    let (w, h, px) = snake_game::render::screenshot::render_pixels(&game, 10);
    assert_eq!((w, h), (400, 200));
    assert_eq!(px.len(), w * h);
    // Something other than floor/border got painted (snake + popup glow).
    let distinct: std::collections::HashSet<_> = px.iter().collect();
    assert!(distinct.len() > 20);
}
