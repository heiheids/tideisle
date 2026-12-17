use super::*;
use crate::items::{self, Stack};

#[test]
fn industrial_chain_starts_without_power_or_machine_parts() {
    let mut known = [false; END];
    known[..BEARING].fill(true);
    // 铁匠和自然采集绕开机床依赖；其他非配方产物来自炭窑和蒸馏器。
    for id in [BEARING, SHAFT, RUBBER_TREE] {
        known[id] = true;
    }
    for _ in 0..END - BEARING {
        let before = known;
        known[OIL] |= known[BARREL];
        known[LATEX] |= known[TAP] && known[RUBBER_TREE];
        known[CHARCOAL] |= known[KILN];
        for id in [ASPHALT, FUEL, LUBE] {
            known[id] |= known[OIL] && known[STILL];
        }
        for station in [1, 4] {
            if station == 4 && !known[LATHE] {
                continue;
            }
            for r in recipes(station) {
                if r.cost.iter().all(|&(id, _)| known[id]) {
                    known[r.out] = true;
                }
            }
        }
        if before == known {
            break;
        }
    }
    for (id, ok) in known.into_iter().enumerate().skip(BEARING) {
        assert!(ok, "unreachable: {id}");
        assert_ne!(name(id, true), "Unknown");
        assert_ne!(name(id, false), "未知物品");
    }
}

#[test]
fn workshop_costs_and_belt_yield_are_exact() {
    let bench = recipes(1);
    let lathe = bench.iter().find(|r| r.out == LATHE).unwrap();
    assert!(lathe.cost.contains(&(BEARING, 2)) && lathe.cost.contains(&(SHAFT, 1)));
    assert_eq!(
        bench.iter().find(|r| r.out == STILL).unwrap().cost,
        [(BARREL, 2)]
    );
    assert!(bench.iter().all(|r| !matches!(r.out, BEARING | SHAFT)));
    let machine = recipes(4);
    assert!(machine.iter().all(|r| r.out != SHAFT));
    let belt = machine.iter().find(|r| r.out == BELT).unwrap();
    assert_eq!(belt.cost, [(RUBBER, 2), (BEARING, 2), (19, 2), (18, 1)]);
    assert_eq!(belt.n, 10);
    for r in bench.iter().chain(&machine) {
        let mut bag = [Stack::default(); 8];
        for &(id, n) in &r.cost {
            assert!(items::add(&mut bag, id, n));
        }
        assert!(r.make(&mut bag));
        assert_eq!(items::count(&bag, r.out), r.n);
        assert_eq!(bag.iter().map(|s| s.n).sum::<u32>(), r.n);
    }
}
