//! 难度属于岛屿；首领减伤只检查本次受击的角色，不检查世界名或房主名。
use super::{Wild, hostile};

pub(super) fn incoming(challenge: bool, boss: bool, name: &str) -> f32 {
    let difficulty = if challenge { 5. } else { 1. };
    if boss && name == "黑山大叔" {
        difficulty * 0.9
    } else {
        difficulty
    }
}

impl Wild {
    /// 保留血量百分比，包括已生成但在其他岛屿、地牢中休眠的敌人。
    pub(crate) fn set_challenge(&mut self, enabled: bool) {
        for a in &mut self.animals {
            let next = enabled && hostile(a.kind);
            if next != a.challenge {
                a.hp = if next { a.hp * 3. } else { a.hp / 3. };
                a.challenge = next;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::dungeon::Theme;

    #[test]
    fn surface_and_raid_health_preserve_injuries_across_switches_and_load() {
        let mut d = Island {
            challenge: true,
            ..Default::default()
        };
        raid_preview(&mut d, Theme::Hive);
        assert_eq!(d.wild.animals.len(), swarm::POPULATION);
        for kind in 0..=12 {
            d.wild.animals.push(spawn::create(&d, kind, Vec2::ZERO));
        }
        for a in &mut d.wild.animals {
            assert_eq!(a.hp, a.base_hp() * if hostile(a.kind) { 3. } else { 1. });
            a.hp *= 0.25;
        }
        let restored: Wild = serde_json::from_slice(&serde_json::to_vec(&d.wild).unwrap()).unwrap();
        d.wild = restored;
        for enabled in [true, false, false, true] {
            d.wild.set_challenge(enabled);
            for a in &d.wild.animals {
                assert_eq!(a.challenge, enabled && hostile(a.kind));
                assert!((a.hp / a.max_hp() - 0.25).abs() < 0.0001);
            }
        }
    }

    #[test]
    fn boss_damage_uses_exact_player_name_in_both_modes() {
        let mut d = Island {
            wild: Wild::quiet(),
            time: 120.,
            ..Default::default()
        };
        d.player = spawn::test_coast(&d);
        let mut a = spawn::create(&d, 10, d.player);
        a.chief = None;
        a.level = 3;
        let mut damage = |rank, challenge, name: &str| {
            d.name = name.into();
            d.challenge = challenge;
            d.stats = Default::default();
            a.rank = rank;
            a.windup = Some((d.player, d.time));
            d.wild.animals = vec![a.clone()];
            d.wild.set_challenge(challenge);
            d.wild.hits.clear();
            simulate(&mut d, 0.05);
            -d.wild.hits.last().unwrap().damage
        };
        for rank in 0..=2 {
            let base = damage(rank, false, "普通玩家");
            for mode in [false, true] {
                let hit = base * if mode { 5. } else { 1. };
                assert_eq!(damage(rank, mode, "黑山大叔A"), hit);
                let expected = hit * if rank == 2 { 0.9 } else { 1. };
                assert!((damage(rank, mode, "黑山大叔") - expected).abs() < 0.001);
            }
        }
    }

    #[test]
    fn poison_inherits_its_source_and_is_saved_with_the_victim() {
        let mut d = Island {
            name: "黑山大叔".into(),
            challenge: true,
            wild: Wild::quiet(),
            ..Default::default()
        };
        for boss in [true, false] {
            d.stats.venom = 1.;
            d.stats.venom_boss = boss;
            d.stats = serde_json::from_slice(&serde_json::to_vec(&d.stats).unwrap()).unwrap();
            let before = d.stats.hp;
            simulate(&mut d, 0.5);
            assert!((before - d.stats.hp - if boss { 1.8 } else { 2. }).abs() < 0.001);
        }
    }

    #[test]
    fn challenge_duplicates_only_the_current_personal_roll() {
        let mut d = Island {
            challenge: true,
            ..Default::default()
        };
        d.others.push(crate::save::Hero {
            present: true,
            ..Default::default()
        });
        let p = d.player;
        crate::loot::award(&mut d, 0, 0, 0, p);
        assert_eq!(d.loot.len(), 1);
        let prior = d.loot[0];
        crate::loot::trophy(&mut d, 6, 11, 2, p, Some(364));
        assert_eq!(d.loot[0], prior);
        for drops in [&d.loot[1..], &d.others[0].loot[..]] {
            assert_eq!(drops.len(), 6);
            assert_eq!(drops[..3], drops[3..]);
            assert_eq!(drops[0].item.id, 364);
            assert_eq!(drops[1].item.id, 288);
            assert_eq!(drops[2].item.id, crate::travel::GEM);
            assert!(drops.iter().all(|v| v.item.n == 1));
        }
    }
}
