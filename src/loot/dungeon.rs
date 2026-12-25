//! 列为普通、精英、首领、宝匣；稀有档沿用装备系统的高品质双词条。
use super::*;
// 击杀以 400 为分母，宝匣以 100 为分母；三级小怪与首领分别为 10% 和 50%。
const RARE: [[u16; 4]; 3] = [[2, 12, 35, 8], [6, 30, 65, 24], [40, 55, 200, 60]];
const MOB_ROLL: u16 = 400;

fn reward(biome: Biome, tier: u8, source: usize, pool: u8, quality: u16) -> items::Stack {
    let rare = quality < RARE[tier as usize - 1][source];
    // 宝匣固定给武器，二级普通守卫即有四阶防具；不需要先进入三级才能达标。
    let base = if source == 3 {
        [230, 234, 238][tier as usize - 1]
    } else if pool < 10 && source != 2 {
        return equipment(biome, rand::gen_range(27, 30), rare);
    } else if pool < 60 {
        match tier {
            1 if source == 2 => 246,
            1 => 44,
            2 if source == 2 => 48,
            2 => 246,
            _ => 275,
        }
    } else {
        match tier {
            1 if source == 2 => 234,
            1 => 230,
            2 if source == 2 => 238,
            2 => 234,
            _ if pool < 80 => 360,
            _ => 238,
        }
    };
    equipment(biome, base + rand::gen_range(0, 4), rare)
}

fn equipment(biome: Biome, id: usize, rare: bool) -> items::Stack {
    items::Stack {
        id,
        n: 1,
        reforges: 0,
        roll: affinity::local_roll(id, rare, biome),
    }
}

pub(super) fn drop(biome: Biome, tier: u8, rank: u8) -> items::Stack {
    reward(
        biome,
        tier,
        rank as usize,
        rand::gen_range(0, 100),
        rand::gen_range(0, MOB_ROLL),
    )
}

pub(crate) fn vault(biome: Biome, tier: u8) -> items::Stack {
    reward(biome, tier, 3, 0, rand::gen_range(0, 100))
}

#[test]
fn swarm_loot_is_private_and_xp_is_small() {
    let mut d = Island::default();
    let p = d.player;
    d.others.push(crate::save::Hero {
        player: p,
        present: true,
        ..Default::default()
    });
    for kind in 13..=21 {
        crate::progress::victory(&mut d, kind, 12, 0, p);
        award(&mut d, kind, 12, 0, p);
    }
    assert_eq!(d.record.xp, 9);
    assert_eq!(d.loot.len(), 9);
    assert!(d.others[0].loot.is_empty());
}

#[test]
fn progression_and_exact_rare_odds() {
    for (source, _) in RARE[0].iter().enumerate() {
        let mut last = 0;
        for tier in 1..=3 {
            let mut rare = 0;
            for quality in 0..if source == 3 { 100 } else { MOB_ROLL } {
                let coin = (quality % 100) as u8;
                let s = reward(Dune, tier, source, coin, quality);
                assert!(gear::valid(s));
                rare += u16::from(s.roll.grade >= 3);
                if source == 3 {
                    assert!(gear::weapon(s.id));
                    assert_eq!(gear::level(s.id), tier as usize + 2);
                }
                if tier == 2 && (10..60).contains(&coin) && source != 3 {
                    assert!(gear::armor(s) >= 8.);
                }
            }
            let rolls = if source == 3 { 100 } else { MOB_ROLL };
            let basis_points = [
                [50, 300, 875, 800],
                [150, 750, 1625, 2400],
                [1000, 1375, 5000, 6000],
            ];
            assert_eq!(
                u32::from(rare) * 10_000,
                basis_points[tier as usize - 1][source] * u32::from(rolls)
            );
            assert!(rare > last);
            last = rare;
        }
    }
}
