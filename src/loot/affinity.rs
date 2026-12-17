//! 只偏置原有词条的种类，不改变装备品级、词条阶数或玩家之间的掉落数量。
use super::*;

#[derive(Clone, Copy)]
enum Bias {
    Speed,
    Lightning,
    Nova,
    Chill,
}
impl Bias {
    fn local(b: Biome) -> Option<Self> {
        Some(match b {
            Dune => Self::Speed,
            Mangrove => Self::Lightning,
            Caldera => Self::Nova,
            Cedar | Snow => Self::Chill,
            Grove => Self::Lightning,
            Meadow => return None,
        })
    }
    fn group(self) -> u8 {
        match self {
            Self::Speed => 2,
            Self::Lightning => 6,
            Self::Chill => 7,
            Self::Nova => 8,
        }
    }
    fn apply(self, roll: &mut gear::Roll, coin: u8) {
        if coin >= 40 {
            return;
        }
        let group = self.group();
        // 沙漠偏置基础词条，其余群系偏置元素；已命中时不重复添加。
        if roll.mods.iter().any(|&v| v != 0 && (v - 1) / 5 == group) {
            return;
        }
        if let Some(v) = roll
            .mods
            .iter_mut()
            // 触发词条不是元素，不能把眩晕等随机转换为雷、冰或火。
            .find(|v| match **v {
                1..=30 => group < 6,
                31..=45 => group >= 6,
                _ => false,
            })
        {
            *v = group * 5 + (*v - 1) % 5 + 1;
        }
    }
}
pub(super) fn local_roll(id: usize, rare: bool, b: Biome) -> gear::Roll {
    let mut roll = gear::roll(id, rare);
    if let Some(bias) = Bias::local(b) {
        bias.apply(&mut roll, rand::gen_range(0, 100));
    }
    roll
}
/// 宝匣提供定向入门符文，不再额外抽装备或消耗随机序列。草地没有遗迹。
pub(crate) fn vault_rune(b: Biome, outer: bool) -> Option<items::Stack> {
    let group = Bias::local(b)?.group();
    let grade = u8::from(outer);
    Some(items::Stack {
        id: 274,
        n: 1,
        reforges: 0,
        roll: gear::Roll {
            grade,
            mods: [group * 5 + grade + 1, 0, 0],
        },
    })
}

#[test]
fn vault_runes_fit_forge_and_remain_low_tier() {
    assert!(vault_rune(Meadow, false).is_none());
    for (b, first) in [
        (Dune, 11),
        (Mangrove, 31),
        (Caldera, 41),
        (Cedar, 36),
        (Snow, 36),
        (Grove, 31),
    ] {
        for outer in [false, true] {
            let s = vault_rune(b, outer).unwrap();
            assert!(gear::valid(s));
            assert_eq!(s.roll.mods, [first + u8::from(outer), 0, 0]);
            let mut bag = [
                items::Stack {
                    id: 230,
                    n: 1,
                    ..Default::default()
                },
                s,
            ];
            assert!(gear::forge(&mut bag, 0, 0, Some(1)));
            assert!(gear::forge(&mut bag, 0, 0, None));
            assert_eq!(bag[1], s);
        }
    }
}
pub(crate) fn favored(b: Biome, en: bool) -> String {
    let Some(bias) = Bias::local(b) else {
        return String::new();
    };
    gear::affix_name(bias.group() * 5 + 1, en).to_owned()
}
pub(crate) fn hint(b: Biome, en: bool) -> String {
    let short = favored(b, en);
    if short.is_empty() {
        return short;
    }
    format!(
        "{} · {short}",
        if en { "Favored affix" } else { "词条偏向" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_element_weights() {
        for b in [Mangrove, Caldera, Cedar, Snow, Grove] {
            let bias = Bias::local(b).unwrap();
            let mut counts = [0; 3];
            for source in [35, 40, 45] {
                for coin in 0..100 {
                    let mut r = gear::Roll {
                        grade: 3,
                        mods: [source, 14, 0],
                    };
                    bias.apply(&mut r, coin);
                    counts[((r.mods[0] - 31) / 5) as usize] += 1;
                    assert_eq!(r.mods[0] % 5, 0);
                    assert_eq!(r.mods[1..], [14, 0]);
                }
            }
            assert_eq!(counts[(bias.group() - 6) as usize], 180);
            counts.sort();
            assert_eq!(counts, [60, 60, 180]);
        }
    }
    #[test]
    fn every_legal_pair_stays_valid() {
        for a in 1..=75 {
            for b in 1..=75 {
                let mut s = items::Stack {
                    id: 238,
                    n: 1,
                    reforges: 0,
                    roll: gear::Roll {
                        grade: 3,
                        mods: [a, b, 0],
                    },
                };
                if !gear::valid(s) {
                    continue;
                }
                let original = s.roll;
                for biome in [Dune, Mangrove, Cedar, Caldera] {
                    s.roll = original;
                    Bias::local(biome).unwrap().apply(&mut s.roll, 0);
                    assert!(gear::valid(s));
                    assert_eq!(
                        s.roll.mods.map(|v| (v % 5, v > 30)),
                        original.mods.map(|v| (v % 5, v > 30))
                    );
                    for (v, old) in s.roll.mods.into_iter().zip(original.mods) {
                        if old >= 46 {
                            assert_eq!(v, old);
                        }
                    }
                    if biome == Dune && [a, b].iter().any(|&v| v <= 30) {
                        assert!(s.roll.mods.iter().any(|v| (11..=15).contains(v)));
                    }
                }
            }
        }
    }
}
