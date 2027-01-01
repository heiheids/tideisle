//! 房主只结算一次。词条顺序与 Loadout::procs、技能 imbue 一致，等级公式由 gear 共用。
use super::*;
use crate::{water::Water, world::World};

/// 合并到同一份命中表，不递归引爆，也不对同一只怪重复判暴击、击杀或发放掉落。
pub(super) fn explode(d: &Island, targets: &mut Targets, primary: Option<usize>, procs: [u8; 6]) {
    let bonus = f32::from(gear::detonate(procs[3])) / 100.;
    if bonus == 0. || targets.is_empty() {
        return;
    }
    let main = primary.unwrap_or(targets[0].0);
    let center = d.wild.animals[main].p;
    let room = ruins::at(&d.world, center);
    for (j, b) in d.wild.animals.iter().enumerate() {
        if j == main
            || !hostile(b.kind)
            || b.hp <= 0.
            || b.p.distance_squared(center) > gear::DETONATE_RADIUS.powi(2)
            || region(b.p) != region(center)
            || !room.as_ref().map_or_else(
                || settlement::clear_path(&d.world, center, b.p),
                |r| r.clear(center, b.p),
            )
        {
            continue;
        }
        if let Some(t) = targets.iter_mut().find(|t| t.0 == j) {
            t.1 += bonus;
        } else {
            targets.push((j, bonus, center, false));
        }
    }
}

fn multiplier(chance: u8, roll: u8) -> f32 {
    if roll < chance {
        gear::CRIT_MULTIPLIER
    } else {
        1.
    }
}

pub(super) fn damage(b: &Beast, style: usize, raw: f32, finish: bool, procs: [u8; 6]) -> f32 {
    if finish {
        return b.hp;
    }
    // 穿透只削减岩甲额外的 45% 防护，不令无甲目标易伤，也不改变锤击原有的破甲优势。
    let guard = if b.kind == 10 && style != 2 {
        1. + 0.45 * (1. - f32::from(gear::pierce(procs[5])) / 100.)
    } else {
        1.
    };
    let chance = gear::crit(procs[4]);
    let hit = raw / guard * b.guard();
    if chance == 0 {
        hit
    } else {
        hit * multiplier(chance, rand::gen_range(0, 100))
    }
}

/// hp_before 取扣血前的余量，溢出伤害不吸血，不能借迟到的命中复活。
pub(super) fn drain(hp: &mut f32, hp_before: f32, hit: f32, procs: [u8; 6]) {
    if *hp > 0. && procs[1] > 0 {
        *hp =
            (*hp + hp_before.min(hit).max(0.) * f32::from(gear::leech(procs[1])) / 100.).min(100.);
    }
}

/// 只移动幸存者。沿途每 4 像素检测一次，阻挡时停在最后合法位置，不隔墙、不落水、不推入保护区。
pub(super) fn apply(
    b: &mut Beast,
    from: Vec2,
    hit: f32,
    procs: [u8; 6],
    world: &World,
    water: &Water,
    time: f32,
) {
    if b.hp <= 0. || hit <= 0. {
        return;
    }
    if procs[0] > 0 {
        b.stun = b.stun.max(time + gear::stun(procs[0]));
    }
    let distance = gear::push(procs[2]);
    if distance <= 0. {
        return;
    }
    let Some(dir) = (b.p - from).try_normalize() else {
        return;
    };
    let room = ruins::at(world, b.p);
    let start = b.p;
    for step in 1..=(distance / 4.).ceil() as usize {
        let p = start + dir * distance.min(step as f32 * 4.);
        if !settlement::can_move(world, b.p, p)
            || (!hostile(b.kind) && b.lead.is_none() && !super::ranch::clear(world, b.p, p))
            || !room.as_ref().map_or_else(
                || {
                    world.distance(p) < -8.
                        && !water.fresh(p, time)
                        && (!hostile(b.kind) || !spawn::protected(world, p))
                },
                |r| r.fits(p) && r.gate().distance_squared(p) > 120. * 120.,
            )
        {
            break;
        }
        b.p = p;
    }
}

/// 客户端共享绝对到期时刻，星轨不使用战斗随机数。
pub(super) fn stars(p: Vec2, time: f32) {
    for i in 0..3 {
        let phase = time * 8. + i as f32 * std::f32::consts::TAU / 3.;
        let q = p + vec2(phase.cos() * 14., phase.sin() * 4.);
        for (r, c) in [(5., DARKBROWN), (4., GOLD)] {
            draw_rectangle(q.x - r, q.y - r * 0.35, r * 2., r * 0.7, c);
            draw_rectangle(q.x - r * 0.35, q.y - r, r * 0.7, r * 2., c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_tiers_crit_armor_and_actual_life() {
        let mut d = Island::default();
        preview(&mut d);
        let b = &mut d.wild.animals[0];
        b.kind = 10;
        for tier in 0..=5 {
            let level = f32::from(tier);
            let mut procs = [tier; 6];
            let crits = (0..100)
                .filter(|&r| multiplier(gear::crit(tier), r) == 1.5)
                .count();
            assert_eq!(crits, usize::from(tier) * 5);
            assert_eq!(damage(b, 0, 1000., true, procs), b.hp);
            procs[4] = 0;
            let expected = 100. / (1.45 - 0.09 * level);
            assert!((damage(b, 0, 100., false, procs) - expected).abs() < 0.0001);
            assert_eq!(damage(b, 2, 100., false, procs), 100.);
            let mut hp = 30.;
            drain(&mut hp, 50., 9999., procs);
            assert_eq!(hp, 30. + level);
        }
        for (mut hp, expected) in [(99., 100.), (0., 0.)] {
            drain(&mut hp, 100., 100., [5; 6]);
            assert_eq!(hp, expected);
        }
    }

    #[test]
    fn blast_merges_chain_and_respects_cover() {
        let mut d = Island::default();
        preview(&mut d);
        let a = &mut d.wild.animals;
        a[0].p = Vec2::ZERO;
        a[1].p = vec2(100., 0.);
        a[2].p = vec2(-60., 0.);
        d.world.built.push(crate::craft::Site {
            id: 256,
            p: vec2(45., 0.),
            since: 0.,
            vertical: false,
            chest: vec![],
        });
        for tier in 0..=5 {
            let mut hits = vec![(0, 1., Vec2::Y, false), (2, 0.5, Vec2::X, true)];
            explode(&d, &mut hits, Some(0), [tier; 6]);
            assert_eq!(hits.len(), 2);
            assert_eq!(hits[0].1, 1.);
            assert_eq!(
                hits[1],
                (2, 0.5 + f32::from(tier * 8) / 100., Vec2::X, true)
            );
        }
        d.world.built.clear();
        d.wild.animals[2].kind = 0;
        let mut hits = vec![(0, 1., Vec2::Y, false)];
        explode(&d, &mut hits, None, [5; 6]);
        assert_eq!(hits[1..], [(1, 0.4, Vec2::ZERO, false)]);
        d.wild.animals[1].p.x += 0.01;
        hits.truncate(1);
        explode(&d, &mut hits, None, [5; 6]);
        assert_eq!(hits.len(), 1);
    }

    #[test]
    fn shared_resolution_records_one_hit_and_drains_once_per_target() {
        let mut d = Island::default();
        preview(&mut d);
        d.stats.hp = 50.;
        d.wild.animals.truncate(2);
        for (j, b) in d.wild.animals.iter_mut().enumerate() {
            b.p = Vec2::X * (j as f32 * 70.);
            b.hp = 150.;
        }
        let procs = [5, 5, 0, 5, 0, 5];
        let mut hits = vec![(0, 1., Vec2::Y, false), (1, 0.5, Vec2::ZERO, true)];
        explode(&d, &mut hits, Some(0), procs);
        resolve(&mut d, hits, Some(0), 0, 100., [0; 3], procs).unwrap();
        assert_eq!(d.wild.hits.len(), 2);
        assert_eq!(d.wild.animals[0].hp, 50.);
        assert_eq!(d.wild.animals[1].hp, 60.);
        assert_eq!(d.stats.hp, 69.);
        assert!(d.wild.animals.iter().all(|b| b.stun > d.time));
    }

    #[test]
    fn stun_refresh_push_and_obstacles() {
        let mut d = Island::default();
        preview(&mut d);
        let b = &mut d.wild.animals[0];
        // 初始岛中心是保护区，用温和物种测试平坦干地，避免随机岸线干扰。
        b.kind = 0;
        let start = Vec2::ZERO;
        let from = start - Vec2::X * 30.;
        for tier in 0..=5 {
            b.p = start;
            b.stun = 0.;
            apply(b, from, 1., [tier; 6], &d.world, &d.water, 0.);
            assert!((b.stun - f32::from(tier) * 0.12).abs() < 0.0001);
            assert!((b.p.x - start.x - 12. * f32::from(tier)).abs() < 0.001);
        }
        b.p = start;
        d.world.built.push(crate::craft::Site {
            id: 256,
            p: start + Vec2::X * 32.,
            since: 0.,
            vertical: false,
            chest: vec![],
        });
        apply(b, from, 1., [1; 6], &d.world, &d.water, 0.1);
        assert!((b.stun - 0.6).abs() < 0.0001);
        assert_eq!(b.p, start + Vec2::X * 8.);
        b.hp = 0.;
        apply(b, from, 1., [5; 6], &d.world, &d.water, 1.);
        assert!((b.stun - 0.6).abs() < 0.0001);
    }
}
