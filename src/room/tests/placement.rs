//! 访客宽屏视野与独立吸附偏好通过输入传输，不得覆盖房主设置。
use super::*;
#[test]
fn guest_uses_own_view_and_grid() {
    let (mut room, mut g) = host();
    g.data.rules = crate::rules::Mode::Creative;
    g.data.settings.snap = false;
    let mut c = connect(&mut room, &mut g, "Builder");
    let guest = &mut g.data.others[0];
    guest.selected = 0;
    guest.bag[56] = items::Stack {
        id: 52,
        n: 1,
        ..Default::default()
    };
    let pointer = Vec2::new(1483., 400.);
    let raw = pointer + guest.player.round() - Vec2::new(640., 375.);
    let expected = crate::settlement::snap(0, raw);
    assert_ne!(raw, expected);
    c.send(&Input {
        keys: Controls {
            snap: true,
            viewport: Vec2::new(1920., 1080.),
            right: true,
            alt: true,
            pointer,
            ..Default::default()
        },
        ..Default::default()
    })
    .unwrap();
    for _ in 0..8 {
        turn(&mut room, &mut g);
        let (v, _, _, _) = rewards::receive(&mut c);
        assert!(!g.data.settings.snap);
        if g.data.world.built.len() == 2 {
            assert_eq!(g.data.world.built[1].p, expected);
            assert_eq!(v.data.world.built[1].p, expected);
            return;
        }
    }
    panic!("访客宽屏放置未同步");
}
