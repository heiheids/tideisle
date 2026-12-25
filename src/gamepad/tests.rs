use super::*;

fn simulate(pad: &mut Pad, playing: bool, state: State) -> Controls {
    let mut c = Controls::default();
    pad.apply(&mut c, playing, true, 0.02, Some(state));
    c
}

#[test]
fn move_aim_attack_and_switch_slots() {
    let mut pad = Pad::default();
    let s = State {
        left: Vec2::ONE,
        right: Vec2::X,
        buttons: RT | DOWN | RB,
        ..State::default()
    };
    let c = simulate(&mut pad, true, s);
    assert!((c.axis.length() - 1.).abs() < 0.001 && c.pointer.x > 640.);
    assert!(c.normal && c.action && c.sweep && c.wheel < 0.);
    let next = simulate(&mut pad, true, s);
    assert!(next.normal && next.sweep && !next.action && next.wheel == 0.);
    let c = simulate(
        &mut pad,
        true,
        State {
            buttons: LT | UP | L3 | R3,
            ..State::default()
        },
    );
    assert!(c.heavy && !c.normal && c.eat && c.map && c.pointer == c.visible().center());
}

#[test]
fn click_drag_menu_and_mode_transition() {
    let mut pad = Pad::default();
    let s = State {
        buttons: Y | RT,
        ..State::default()
    };
    assert!(simulate(&mut pad, true, s).bag);
    let c = simulate(&mut pad, false, s);
    assert!(!c.bag && !c.normal);
    let drag = State {
        left: Vec2::Y,
        buttons: A,
        ..State::default()
    };
    let c = simulate(&mut pad, false, drag);
    assert!(c.pressed && c.held && c.axis == Vec2::ZERO);
    let next = simulate(&mut pad, false, drag);
    assert!(!next.pressed && next.held && next.pointer.y > c.pointer.y);
    assert!(!simulate(&mut pad, false, State::default()).held);
    assert!(
        simulate(
            &mut pad,
            false,
            State {
                buttons: B,
                ..State::default()
            }
        )
        .back
    );
    let c = simulate(
        &mut pad,
        true,
        State {
            buttons: RIGHT | X,
            ..State::default()
        },
    );
    assert!(c.alt && c.right && c.right_held);
    let c = simulate(
        &mut pad,
        true,
        State {
            buttons: LEFT | A,
            ..State::default()
        },
    );
    assert!(c.shift && c.pressed);
    let c = simulate(
        &mut pad,
        true,
        State {
            buttons: START,
            ..State::default()
        },
    );
    assert!(c.back);
}

#[test]
fn no_drift_mouse_conflict_or_stuck_input() {
    let mut pad = Pad::default();
    let idle = State {
        left: Vec2::splat(0.12),
        right: Vec2::splat(0.01),
        ..State::default()
    };
    let c = simulate(&mut pad, true, idle);
    assert!(pad.cursor.is_none() && c.axis == Vec2::ZERO && c.pointer == Vec2::ZERO);
    let s = State {
        right: Vec2::X,
        buttons: X,
        ..State::default()
    };
    for _ in 0..100 {
        let c = simulate(&mut pad, true, s);
        assert!(c.visible().contains(c.pointer));
    }
    let mouse = vec2(29., 43.);
    let mut c = Controls {
        pointer: mouse,
        ..Default::default()
    };
    pad.apply(&mut c, true, true, 0.02, Some(s));
    assert_eq!(c.pointer, mouse);
    assert!(pad.cursor.is_none() && !c.right_held);
    pad.apply(&mut c, true, false, 0.02, Some(s));
    pad.apply(&mut c, true, true, 0.02, Some(s));
    assert!(!c.right && !c.right_held);
    let mut c = Controls::default();
    pad.apply(&mut c, true, true, 0.02, None);
    assert!(pad.cursor.is_none() && !c.right_held && pad.last == 0);
}

#[test]
fn android_short_press_delivered_once_and_disconnect_clears_state() {
    let send = |mask| {
        android::Java_quad_1native_QuadNative_padState(
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            mask,
            0.,
            0.,
            0.,
            0.,
        )
    };
    send(A as i32);
    send(0);
    let mut pad = Pad::default();
    assert!(simulate(&mut pad, false, android::poll().unwrap()).pressed);
    let c = simulate(&mut pad, false, android::poll().unwrap());
    assert!(!c.pressed && !c.held);
    send(X as i32);
    send(-1);
    assert!(android::poll().is_none());
}
