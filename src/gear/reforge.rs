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

/// 所有拒绝路径都在扣料前；耗材与目标的 ID 不相交，扣料不会移动目标。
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
