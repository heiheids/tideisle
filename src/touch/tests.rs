//! 在设计坐标系直接回放同一帧的有序事件；不依赖 Macroquad 窗口或系统时钟。
use super::*;
use TouchPhase::*;
const PLAY: Screen = Screen::Play { fishing: false };
const BAG: Screen = Screen::Bag(Mode::Bag);
fn t(id: u64, phase: TouchPhase, position: Vec2) -> Touch {
    Touch {
        id,
        phase,
        position,
    }
}
fn run(
    pad: &mut Pad,
    screen: Screen,
    now: f64,
    events: impl IntoIterator<Item = Touch>,
) -> Controls {
    let mut c = Controls {
        viewport: vec2(1280., 720.),
        ..Default::default()
    };
    pad.frame(&mut c, screen, events.into_iter(), now);
    c
}
#[test]
fn rapid_taps_are_ordered_and_do_not_latch() {
    let mut pad = Pad::default();
    let a = vec2(418., 282.);
    let b = vec2(500., 360.);
    let c = run(
        &mut pad,
        Screen::Menu,
        0.,
        [
            t(3, Started, a),
            t(3, Ended, a),
            t(3, Started, b),
            t(3, Ended, b),
        ],
    );
    assert!(c.pressed && !c.held && c.pointer == a);
    let c = run(&mut pad, Screen::Menu, 0.1, []);
    assert!(c.pressed && c.pointer == b);
    assert!(!run(&mut pad, Screen::Menu, 0.2, []).pressed);
}
#[test]
fn long_touch_has_no_left_edge_and_only_one_right_edge() {
    for screen in [PLAY, Screen::Map, BAG, Screen::Menu] {
        let mut pad = Pad::default();
        let p = vec2(287., 163.);
        let c = run(&mut pad, screen, 0., [t(4, Started, p)]);
        assert!(!c.pressed && !c.held && !c.right);
        let c = run(&mut pad, screen, 0.5, []);
        assert!(c.right && c.right_held && !c.pressed);
        let c = run(&mut pad, screen, 0.7, [t(4, Moved, p + Vec2::Y * 30.)]);
        assert!(!c.right && c.right_held && !c.pressed);
        let c = run(&mut pad, screen, 0.8, [t(4, Ended, p)]);
        assert!(!c.pressed && !c.right && !c.right_held);
    }
}
#[test]
fn three_fingers_can_move_aim_and_gather_independently() {
    let mut pad = Pad::default();
    let a = vec2(207., 510.);
    let b = vec2(1171., 534.);
    let d = vec2(1204., 416.);
    let c = run(
        &mut pad,
        PLAY,
        0.,
        [t(1, Started, a), t(2, Started, b), t(3, Started, d)],
    );
    assert!(c.axis == Vec2::X && c.normal && c.action && c.sweep && !c.pressed);
    let c = run(&mut pad, PLAY, 0.1, [t(2, Moved, d - Vec2::X * 33.)]);
    assert!(c.axis == Vec2::X && c.normal && c.sweep && !c.action && c.pointer.y < 375.);
    let c = run(&mut pad, PLAY, 0.2, [t(1, Cancelled, a), t(3, Ended, d)]);
    assert!(c.axis == Vec2::ZERO && !c.sweep && c.normal);
    let c = run(&mut pad, PLAY, 0.4, [t(2, Ended, b)]);
    assert!(!c.normal && !c.pressed);
}
#[test]
fn attack_buttons_assist_until_the_finger_aims_manually() {
    for (p, heavy) in [(vec2(1171., 534.), false), (vec2(1072., 457.), true)] {
        let mut pad = Pad::default();
        let tap = run(&mut pad, PLAY, 0., [t(1, Started, p), t(1, Ended, p)]);
        assert!(tap.auto_aim && tap.heavy == heavy && tap.normal != heavy);
        let remote: Controls = serde_json::from_slice(&serde_json::to_vec(&tap).unwrap()).unwrap();
        assert!(remote.auto_aim);
        assert!(!run(&mut pad, PLAY, 0.1, []).auto_aim);
        let c = run(
            &mut pad,
            PLAY,
            0.2,
            [t(2, Started, p), t(3, Started, vec2(207., 510.))],
        );
        assert!(c.auto_aim && c.axis == Vec2::X);
        assert!(run(&mut pad, PLAY, 0.4, []).auto_aim);
        let c = run(&mut pad, PLAY, 0.5, [t(2, Moved, p - Vec2::Y * 50.)]);
        assert!(!c.auto_aim && c.pointer.y < 375. && c.axis == Vec2::X);
        assert!(!run(&mut pad, PLAY, 0.6, [t(2, Ended, p)]).auto_aim);
    }
}

#[test]
fn rapid_inventory_drag_reaches_destination_after_press() {
    let mut pad = Pad::default();
    let src = vec2(732., 146.);
    let dst = vec2(228., 163.);
    let s = Screen::Bag(Mode::Chest(2));
    let c = run(&mut pad, s, 0., [t(8, Started, src), t(8, Ended, dst)]);
    assert!(c.pressed && c.held && c.pointer == src && c.wheel == 0.);
    let c = run(&mut pad, s, 0.01, []);
    assert!(!c.pressed && !c.held && c.pointer == dst);
}
#[test]
fn scrolling_a_recipe_never_crafts_it() {
    let mut pad = Pad::default();
    let src = vec2(732., 252.);
    let dst = src - Vec2::Y * 75.;
    let c = run(
        &mut pad,
        BAG,
        0.,
        [t(8, Started, src), t(8, Moved, dst), t(8, Ended, dst)],
    );
    assert!(!c.pressed && !c.held && c.wheel < 0.);
    let c = run(&mut pad, BAG, 0.2, []);
    assert!(!c.pressed && c.wheel == 0.);
}
#[test]
fn pinch_does_not_select_a_pin_or_teleport() {
    let mut pad = Pad::default();
    let a = vec2(330., 300.);
    let b = vec2(500., 300.);
    let c = run(
        &mut pad,
        Screen::Map,
        0.,
        [t(1, Started, a), t(2, Started, b)],
    );
    assert!(c.middle_pressed && c.middle_down && !c.pressed && !c.right);
    let c = run(&mut pad, Screen::Map, 0.1, [t(2, Moved, b + Vec2::X * 58.)]);
    assert!(c.wheel > 0. && !c.pressed && !c.right && c.pointer == vec2(444., 300.));
    for c in [
        run(&mut pad, Screen::Map, 0.7, [t(1, Ended, a)]),
        run(&mut pad, Screen::Map, 1.3, [t(2, Ended, b)]),
        run(&mut pad, Screen::Map, 1.5, []),
    ] {
        assert!(!c.pressed && !c.right);
    }
}
#[test]
fn two_finger_inventory_boost_does_not_emit_a_second_tap() {
    let mut pad = Pad::default();
    let p = vec2(225., 167.);
    let q = vec2(650., 330.);
    let c = run(
        &mut pad,
        BAG,
        0.,
        [
            t(1, Started, p),
            t(2, Started, q),
            t(1, Ended, p),
            t(2, Ended, q),
        ],
    );
    assert!(c.pressed && c.shift && c.pointer == p);
    let c = run(&mut pad, BAG, 0.1, []);
    assert!(!c.pressed && !c.shift);
}
#[test]
fn place_previews_before_commit_and_does_not_fire_on_cancel() {
    let mut pad = Pad::default();
    let more = vec2(1120., 336.);
    let place = vec2(1034., 204.);
    let p = vec2(640., 325.);
    let c = run(
        &mut pad,
        PLAY,
        0.,
        [
            t(1, Started, more),
            t(1, Ended, more),
            t(2, Started, place),
            t(2, Ended, place),
            t(3, Started, p),
        ],
    );
    assert!(c.alt && !c.right && !c.pressed);
    assert!(pad.previewing());
    let moved = p + Vec2::X * 54.;
    let c = run(&mut pad, PLAY, 0.7, [t(3, Moved, moved)]);
    assert!(pad.previewing() && c.pointer == moved && !c.right && !c.pressed);
    let c = run(&mut pad, PLAY, 1., [t(3, Cancelled, p)]);
    assert!(!c.pressed && !c.right && !pad.previewing());
    let c = run(
        &mut pad,
        PLAY,
        2.,
        [t(4, Started, p), t(4, Ended, p + Vec2::X * 54.)],
    );
    assert!(c.alt && c.right && !c.pressed && c.pointer == moved && !pad.previewing());
    for end in [
        crate::hud::cell(1).center(),
        vec2(1171., 534.),
        vec2(-1., 300.),
        vec2(420., 25.),
    ] {
        run(&mut pad, PLAY, 3., [t(5, Started, p)]);
        assert!(pad.previewing());
        let c = run(&mut pad, PLAY, 4., [t(5, Moved, end), t(5, Ended, end)]);
        assert!(!c.right && !c.pressed && !c.normal && !pad.previewing());
    }
    run(&mut pad, PLAY, 5., [t(6, Started, p)]);
    run(&mut pad, PLAY, 5.5, [t(7, Started, place)]);
    let c = run(&mut pad, PLAY, 6., [t(6, Ended, moved)]);
    assert!(!c.alt && !c.right && !c.pressed && !pad.previewing());
}
#[test]
fn switching_to_harvest_tools_exits_placement_without_disabling_recovery() {
    let mut pad = Pad::default();
    run(&mut pad, PLAY, 0., []);
    for tool in [
        30,
        31,
        32,
        34,
        35,
        36,
        37,
        38,
        39,
        crate::items::LEASH,
        crate::items::RAKE,
    ] {
        pad.prepare_hand(Some(52));
        pad.place = true;
        pad.boost = true;
        pad.prepare_hand(Some(53));
        assert!(pad.place);
        pad.prepare_hand(Some(tool));
        assert!(!pad.place && pad.boost);
    }
}

#[test]
fn manual_save_restores_harvest_taps_without_reloading() {
    use crate::{game::Game, items::Stack, save, world::Node};
    let root = std::env::temp_dir();
    let id = save::new_id(&root);
    let dir = root.join(format!("tide-touch-save-{id}"));
    for (tool, kind) in [(30, 1), (31, 3)] {
        let mut g = Game::default();
        g.data.id = id;
        g.data.name = "采集".into();
        g.data.bag[56 + g.data.selected] = Stack {
            id: tool,
            n: 1,
            ..Default::default()
        };
        let p = g.data.player + Vec2::X * 60.;
        g.data.world.nodes.push(Node {
            p,
            kind,
            cooldown: 0.,
        });
        let mut pad = Pad::default();
        let more = vec2(1120., 336.);
        let place = vec2(1034., 204.);
        let save_btn = vec2(1034., 116.);
        let tap = |p| [t(1, Started, p), t(1, Ended, p)];
        run(&mut pad, PLAY, 0., tap(more));
        pad.prepare_hand(g.hand());
        assert!(run(&mut pad, PLAY, 0.1, tap(place)).alt);
        assert!(crate::persist(&mut g, &dir, false));
        assert!(pad.place, "自动保存不改变操作模式");
        pad.prepare_hand(g.hand());
        let c = run(&mut pad, PLAY, 0.2, tap(save_btn));
        assert!(c.save && !c.alt && !c.pressed && !c.right);
        g.update(&c, 0.05);
        assert!(crate::persist(&mut g, &dir, true));
        pad.prepare_hand(g.hand());
        let c = run(&mut pad, PLAY, 0.3, tap(g.origin() + p));
        assert!(c.pressed && !c.right && !c.middle_pressed);
        g.update(&c, 0.05);
        assert_eq!(g.work.as_ref().map(|w| w.tool), Some(tool));
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn switching_screens_releases_keys_and_discards_pending_pointer_events() {
    let mut pad = Pad::default();
    let a = vec2(1171., 534.);
    let b = vec2(620., 390.);
    run(
        &mut pad,
        PLAY,
        0.,
        [
            t(1, Started, a),
            t(2, Started, b),
            t(2, Ended, b + Vec2::X * 30.),
        ],
    );
    let c = run(&mut pad, BAG, 0.1, [t(1, Ended, a)]);
    assert!(!c.normal && !c.pressed && !c.held && c.pointer != b + Vec2::X * 30.);
}
#[test]
fn fishing_holds_only_while_reeling() {
    let mut pad = Pad::default();
    let p = vec2(1164., 529.);
    let s = Screen::Play { fishing: true };
    assert!(run(&mut pad, s, 0., [t(7, Started, p)]).held);
    let c = run(&mut pad, s, 1., []);
    assert!(c.held && !c.right && !c.normal);
    assert!(!run(&mut pad, s, 1.1, [t(7, Ended, p)]).held);
}
