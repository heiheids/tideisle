//! 铁匠只改写选中实例的品质与词条，既不产出新武器也不改变固有元素。
use super::*;

pub const REFORGE_LIMIT: u8 = 30;

/// 前四套与制造配方一致；星陨、怪物专属装备改用可采集材料。
pub fn price(s: Stack) -> Option<(usize, u32)> {
    if s.n != 1 || s.reforges >= REFORGE_LIMIT || !valid(s) {
        return None;
    }
    let material = match s.id {
        222..=241 => [18, 19, 20, 24, 17][(s.id - 222) / 4],
        360 => 19,
        361 => 20,
        362 => 21,
        363 => 24,
        364 => 23,
        365 => 17,
        _ => return None,
    };
    Some((material, u32::from(s.reforges) + 1))
}

/// 可制造装备读取真实配方，限定掉落品按材质折算。
fn materials(id: usize) -> Option<Vec<(usize, u32)>> {
    if let Some(r) = items::recipes(1).into_iter().find(|r| r.out == id) {
        return Some(r.cost);
    }
    let material = match id {
        27..=29 => (17, 4),
        238..=241 | 275..=278 => (17, 8),
        360 => (19, 8),
        361 => (20, 8),
        362 => (21, 10),
        363 => (24, 10),
        364 => (23, 12),
        365 => (17, 12),
        _ => return None,
    };
    Some(vec![material])
}

pub fn salvage(bag: &mut [Stack], slot: usize) -> Option<u32> {
    salvage_at(bag, slot, rand::gen_range(0, 31))
}
fn salvage_at(bag: &mut [Stack], slot: usize, rate: u32) -> Option<u32> {
    let s = *bag.get(slot)?;
    let mut next = bag.to_vec();
    next[slot] = Stack::default();
    let n = recover(&mut next, s, rate)?;
    bag.copy_from_slice(&next);
    Some(n)
}

/// 仅接受普通背包格，验证点选快照后一次腾出全部格子，再按原规则逐件回收。
/// 原包在全部材料装入前不变，换装、重复槽位或容量不足都不会拆掉其中一部分。
pub fn salvage_batch(bag: &mut [Stack], selection: &[(usize, Stack)]) -> Option<u32> {
    if selection.is_empty() || selection.len() > 56 {
        return None;
    }
    let mut next = bag.to_vec();
    for &(slot, expected) in selection {
        if slot >= 56 || expected.n != 1 || *next.get(slot)? != expected {
            return None;
        }
        next[slot] = Stack::default();
    }
    let mut recovered = 0;
    for &(_, s) in selection {
        recovered += recover(&mut next, s, rand::gen_range(0, 31))?;
    }
    bag.copy_from_slice(&next);
    Some(recovered)
}

fn recover(next: &mut [Stack], s: Stack, rate: u32) -> Option<u32> {
    if s.n != 1 || !equipment(s.id) || !valid(s) || rate > 30 {
        return None;
    }
    let costs = materials(s.id)?;
    let total: u32 = costs.iter().map(|&(_, n)| n).sum();
    let mut n = total * rate / 100;
    // 不足四份的小配方以相应概率返还一份，否则永远无法拆出原料。
    if total < 4 && rand::gen_range(0, 100) < total * rate {
        n = 1;
    }
    let mut pool: Vec<_> = costs
        .into_iter()
        .flat_map(|(id, count)| std::iter::repeat_n(id, count as usize))
        .collect();
    for _ in 0..n {
        let id = pool.swap_remove(rand::gen_range(0, pool.len()));
        if !items::add(next, id, 1) {
            return None;
        }
    }
    Some(n)
}

pub fn reforge(bag: &mut [Stack], slot: usize, free: bool) -> bool {
    let Some(&s) = bag.get(slot) else {
        return false;
    };
    let Some((id, n)) = price(s) else {
        return false;
    };
    if !free && !items::take(bag, id, n) {
        return false;
    }
    // 专属装备保留稀有掉落池；基础装备也有机会晋升史诗或传说。
    let rare = matches!(s.id, 238..=241 | 360..=365) || rand::gen_range(0, 4) == 0;
    let mut next = roll(s.id, rare);
    if next == s.roll {
        // 同池内切换品质，避免付费后没有任何变化；两池分别至少支持一、两个词条。
        next.grade = if rare {
            7 - next.grade
        } else {
            (next.grade + 1) % 3
        };
    }
    bag[slot].roll = next;
    bag[slot].reforges += 1;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_weapon_has_an_individual_hard_limit() {
        for id in (222..=241).chain(360..=365) {
            let s = Stack {
                id,
                n: 1,
                ..Default::default()
            };
            let material = price(s).unwrap().0;
            let mut bag = [
                s,
                s,
                Stack {
                    id: material,
                    n: 466,
                    ..Default::default()
                },
            ];
            for round in 1..=30 {
                let before = bag;
                assert_eq!(price(bag[0]), Some((material, round)));
                assert!(reforge(&mut bag, 0, false));
                assert_eq!(bag[2].n, before[2].n - round);
                assert_ne!(bag[0].roll, before[0].roll);
                assert!(valid(bag[0]));
                assert_eq!(bag[1], s);
            }
            assert_eq!(bag[2].n, 1);
            let before = bag;
            assert!(!reforge(&mut bag, 0, false));
            assert_eq!(bag, before);
            let json = serde_json::to_string(&bag).unwrap();
            assert_eq!(serde_json::from_str::<[Stack; 3]>(&json).unwrap(), bag);
        }
    }

    #[test]
    fn salvage_all_equipment_uses_actual_inputs_and_never_duplicates() {
        for id in (0..items::LIMIT).filter(|&id| equipment(id)) {
            let costs = materials(id).unwrap();
            let total: u32 = costs.iter().map(|&(_, n)| n).sum();
            for rate in [0, 15, 30] {
                let mut bag = [Stack::default(); 8];
                bag[0] = Stack {
                    id,
                    n: 1,
                    ..Default::default()
                };
                let n = salvage_at(&mut bag, 0, rate).unwrap();
                assert_eq!(items::count(&bag, id), 0);
                assert_eq!(bag.iter().map(|s| s.n).sum::<u32>(), n);
                assert!(n <= (total * rate).div_ceil(100));
                for s in bag.iter().filter(|s| s.n > 0) {
                    assert!(costs.iter().any(|&(k, max)| k == s.id && s.n <= max));
                }
            }
        }
    }
    #[test]
    fn salvage_rejects_stacks_and_non_equipment_without_mutation() {
        for (id, n) in [(222, 2), (5, 1), (274, 1), (items::CANTEEN, 1)] {
            let mut bag = [Stack {
                id,
                n,
                ..Default::default()
            }];
            let before = bag;
            assert!(salvage(&mut bag, 0).is_none());
            assert_eq!(bag, before);
        }
    }

    #[test]
    fn batch_is_atomic_and_rejects_stale_duplicate_or_hotbar_slots() {
        let armor = Stack {
            id: 40,
            n: 1,
            ..Default::default()
        };
        let weapon = Stack {
            id: 360,
            n: 1,
            ..Default::default()
        };
        let mut bag = [Stack::default(); 64];
        bag[0] = armor;
        bag[1] = weapon;
        bag[56] = weapon;
        let before = bag;
        for invalid in [
            (0, armor),
            (1, armor),
            (56, weapon),
            (99, weapon),
            (
                1,
                Stack {
                    reforges: 1,
                    ..weapon
                },
            ),
        ] {
            assert_eq!(salvage_batch(&mut bag, &[(0, armor), invalid]), None);
            assert_eq!(bag, before);
        }
        let n = salvage_batch(&mut bag, &[(0, armor), (1, weapon)]).unwrap();
        assert_eq!(bag[56], weapon);
        assert_eq!(bag[..56].iter().map(|s| s.n).sum::<u32>(), n);
        assert!(!bag[..56].iter().any(|s| equipment(s.id)));
    }

    #[test]
    fn legacy_and_invalid_cases() {
        let mut s: Stack = serde_json::from_str(r#"{"id":222,"n":1}"#).unwrap();
        assert_eq!(s.reforges, 0);
        let mut bag = [s];
        assert!(!reforge(&mut bag, 0, false));
        assert!(!reforge(&mut bag, 1, true));
        assert_eq!(bag, [s]);
        assert!(reforge(&mut bag, 0, true));
        assert_eq!(bag[0].reforges, 1);
        s.reforges = 31;
        assert!(!valid(s));
        s.reforges = 1;
        s.id = 40;
        assert!(!valid(s));
    }
}
