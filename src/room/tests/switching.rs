//! 切换以房主为准；即使访客停在旧背包，也要收到新的规则和关闭面板的快照。
use super::*;

#[test]
fn host_switch_applies_to_open_guest_inventory_and_every_seat() {
    let (mut r, mut g) = host();
    g.data.rules = crate::rules::Mode::Creative;
    let mut a = connect(&mut r, &mut g, "A");
    let mut b = connect(&mut r, &mut g, "B");
    for expected in [crate::rules::Mode::Survival, crate::rules::Mode::Creative] {
        r.begin(&mut g);
        r.peers[0].actor.mode = Some(Mode::Bag);
        assert!(g.data.switch_rules());
        r.step(&mut g, 0.01);
        for client in [&mut a, &mut b] {
            let (mut view, _, _, seat) = rewards::receive(client);
            assert_eq!(view.data.rules, expected);
            assert!(view.mode.is_none());
            assert!(save::valid(&view.data));
            view.data.seat = seat;
            assert!(!view.data.switch_rules());
        }
        assert_eq!(g.data.rules, expected);
    }
}
