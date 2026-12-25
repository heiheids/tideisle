use super::*;
use crate::items::Stack;

fn alloy(n: u32) -> Stack {
    Stack {
        id: ALLOY,
        n,
        ..Default::default()
    }
}

#[test]
fn thirty_of_a_hundred_rolls_succeed_but_all_spend_the_quoted_alloy() {
    let mut d = Island::default();
    for (i, (part, cost)) in [(BEARING, 10), (SHAFT, 30)].into_iter().enumerate() {
        let mut made = 0;
        for roll in 0..100 {
            // 测试非保底时的基础概率。
            d.bearing_failures = 0;
            d.bag.fill(Stack::default());
            d.bag[0] = alloy(cost + 1);
            let code = attempt(&mut d, i, || roll);
            assert_eq!(items::count(&d.bag, ALLOY), 1);
            assert_eq!(code, if roll < 30 { MADE + i } else { FAILED });
            made += items::count(&d.bag, part);
        }
        assert_eq!(made, 30);
    }
}

#[test]
fn invalid_orders_never_roll_and_last_bar_can_free_the_output_slot() {
    let mut d = Island::default();
    d.bag.fill(Stack {
        id: 1,
        n: items::STACK_LIMIT,
        ..Default::default()
    });
    for (n, error) in [(29, MISSING), (31, FULL)] {
        d.bag[0] = alloy(n);
        let before = d.bag.clone();
        assert_eq!(attempt(&mut d, 1, || panic!("invalid roll")), error);
        assert_eq!(d.bag, before);
    }
    d.bag[0] = alloy(30);
    assert_eq!(attempt(&mut d, 1, || 0), MADE + 1);
    assert_eq!((d.bag[0].id, d.bag[0].n), (SHAFT, 1));
    d.rules = crate::rules::Mode::Creative;
    assert_eq!(attempt(&mut d, 0, || panic!()), FULL);
}

#[test]
fn creative_smith_clicks_only_make_one_part_and_do_not_trigger_hidden_trades() {
    let mut d = Island {
        rules: crate::rules::Mode::Creative,
        ..Default::default()
    };
    d.bag.fill(Stack::default());
    d.bag[0] = alloy(20);
    let town = towns(&d.world).next().unwrap();
    d.player = resident(&d, town, 2);
    let mut status = 0;
    for (r, expected) in [
        (OPEN, PAGE),
        (row(2, 0), PAGE),
        (apply(0), PAGE),
        (apply(1), PAGE),
        (BACK, 0),
    ] {
        let c = Controls {
            pressed: true,
            shift: true,
            pointer: r.center(),
            ..Default::default()
        };
        assert!(!super::super::update(
            &mut d,
            &c,
            town,
            2,
            &mut status,
            &mut None
        ));
        assert_eq!(status >> PAGE_BITS, expected);
    }
    assert_eq!(items::count(&d.bag, BEARING), 1);
    assert_eq!(items::count(&d.bag, SHAFT), 1);
    assert_eq!(items::count(&d.bag, ALLOY), 20);
    assert_eq!(d.bag.iter().map(|s| s.n).sum::<u32>(), 22);
}

#[test]
fn bearing_guarantee_survives_role_switch_and_reload_but_not_a_success() {
    let mut d = Island {
        name: "Host".into(),
        ..Default::default()
    };
    d.bag.fill(Stack::default());
    d.bag[0] = alloy(40);
    for failures in 1..=4 {
        assert_eq!(attempt(&mut d, 0, || 99), FAILED);
        assert_eq!(d.bearing_failures, failures);
    }
    assert_eq!(attempt(&mut d, 0, || panic!()), MISSING);
    assert_eq!(d.bearing_failures, 4);
    assert!(d.add_hero("Visitor".into(), 1));
    assert_eq!(d.bearing_failures, 0);
    d.bag[0] = alloy(10);
    assert_eq!(attempt(&mut d, 0, || 99), FAILED);
    let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    assert!(d.swap_hero(1));
    assert_eq!(d.bearing_failures, 4);
    d.bag[0] = alloy(80);
    assert_eq!(attempt(&mut d, 1, || 99), FAILED);
    assert_eq!(attempt(&mut d, 1, || 0), MADE + 1);
    assert_eq!(d.bearing_failures, 4);
    assert_eq!(attempt(&mut d, 0, || panic!("guaranteed")), MADE);
    assert_eq!(d.bearing_failures, 0);
    assert_eq!(items::count(&d.bag, ALLOY), 10);
    assert_eq!(items::count(&d.bag, BEARING), 1);
    assert_eq!(attempt(&mut d, 0, || 99), FAILED);
    assert_eq!(d.bearing_failures, 1);
    d.bag[0] = alloy(10);
    assert_eq!(attempt(&mut d, 0, || 0), MADE);
    assert_eq!(d.bearing_failures, 0);
    assert!(d.swap_hero(1));
    assert_eq!(d.bearing_failures, 1);
}
