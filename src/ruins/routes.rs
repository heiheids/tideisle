//! 设施的实际落点不在格心。先从门沿正交地格搜索，再验证从格心到交互点的最后一段。
use super::*;
use crate::save::Island;

fn reachable(r: &Interior) -> [bool; SIDE * SIDE] {
    let mut seen = [false; SIDE * SIDE];
    let start = r.plan.start / TILE;
    let first = start.y as usize * SIDE + start.x as usize;
    let mut stack = vec![first];
    seen[first] = true;
    while let Some(k) = stack.pop() {
        // 两个相邻地格间沿中线行走，角色半宽和半高均小于半格。
        let x = k % SIDE;
        let y = k / SIDE;
        for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
            let Some(a) = x.checked_add_signed(dx).filter(|&v| v < SIDE) else {
                continue;
            };
            let Some(b) = y.checked_add_signed(dy).filter(|&v| v < SIDE) else {
                continue;
            };
            let n = b * SIDE + a;
            if !seen[n] && r.plan.floor[n] {
                seen[n] = true;
                stack.push(n);
            }
        }
    }
    seen
}

#[test]
fn facilities_across_runs() {
    let mut d = Island::default();
    let mut count = 0;
    for seed in 0..64 {
        d.world = World::seeded(seed);
        let sites: Vec<_> = d
            .world
            .isles
            .iter()
            .enumerate()
            .filter(|(_, i)| dungeon::site(&d.world.isles, i))
            .map(|(id, _)| id)
            .collect();
        assert_eq!(sites.len(), d.world.runs.len());
        for id in sites {
            let site = d.world.isles[id];
            for run in 0..4 {
                let gate = enter(&d.world, site.p, site.p).unwrap();
                let r = at(&d.world, gate).unwrap();
                assert_eq!(d.world.runs[slot(&site)], run);
                assert_eq!(r.used_facilities(&d), (false, false));
                let seen = reachable(&r);
                let s = r.spring();
                let v = r.vault();
                let boss = r.offset + r.plan.guards.iter().find(|g| g.rank == 2).unwrap().p;
                // 最远嵌边距中心约 228，覆盖范围内的每块砖必须都是地板。
                for x in -4..=4 {
                    for y in -4..=4 {
                        let center = vec2(x as f32, y as f32) * TILE;
                        let nearest = (center.abs() - Vec2::splat(TILE / 2.)).max(Vec2::ZERO);
                        if nearest.length() > 228. * scenery::inlay_scale(r.isle.biome) + 3. {
                            continue;
                        }
                        assert!(
                            r.floor(boss + center),
                            "boss floor seed {seed} site {id} run {run}"
                        );
                    }
                }
                for (from, to) in [(gate, s), (s, v), (v, boss), (boss, gate)] {
                    let path = r.trail(from, to).unwrap();
                    let cell = |k: usize| {
                        r.offset
                            + (vec2((k % SIDE) as f32, (k / SIDE) as f32) + Vec2::splat(0.5)) * TILE
                    };
                    assert!(cell(path[0]).distance(from) < TILE * 0.71);
                    assert!(cell(*path.last().unwrap()).distance(to) < TILE * 0.71);
                    for pair in path.windows(2) {
                        let a = cell(pair[0]);
                        let b = cell(pair[1]);
                        assert!(a.distance(b) == TILE && r.clear(a, b));
                    }
                }
                assert!(r.trail(gate, site.p).is_none());
                assert!(s.distance(v) > 300. && r.fits(gate));
                for p in [s, v] {
                    let q = ((p - r.offset) / TILE).floor();
                    assert!(
                        seen[q.y as usize * SIDE + q.x as usize],
                        "seed {seed} site {id} run {run}"
                    );
                    assert!(r.clear(r.offset + (q + Vec2::splat(0.5)) * TILE, p));
                    // 检查设施占地及四面近身操作，避免只有站在贴图正中才可点选。
                    for x in [-46., 46.] {
                        for y in [-20., 20.] {
                            assert!(r.floor(p + vec2(x, y)));
                        }
                    }
                    for dir in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                        let a = p + dir * 90.;
                        assert!(
                            r.fits(a) && r.clear(a, p),
                            "seed {seed} site {id} run {run} at {p} from {a}"
                        );
                    }
                }
                d.stats.hp = 50.;
                d.player = s + Vec2::Y * 90.;
                r.drink(&mut d, s - Vec2::Y * 24.).unwrap();
                assert_eq!(d.stats.hp, 85.);
                d.player = v - Vec2::X * 90.;
                r.unlock(&mut d, v - Vec2::Y * 20.).unwrap();
                assert_eq!(d.loot.len(), 2 + usize::from(r.vein(&d.world)));
                let weapon = d.loot[0].item;
                assert!(crate::gear::valid(weapon) && crate::gear::weapon(weapon.id));
                assert_eq!(crate::gear::level(weapon.id), r.tier() as usize + 2);
                assert!(crate::gear::valid(d.loot[1].item));
                assert_eq!(d.loot[1].item.id, 274);
                assert_eq!(d.loot[1].item.n, 1);
                assert_eq!(d.loot[1].item.roll.grade + 1, r.tier());
                assert_eq!(r.used_facilities(&d), (true, true));
                d.loot.clear();
                renew(&mut d, id);
                assert_eq!(r.used_facilities(&d), (false, false));
                count += 1;
            }
        }
    }
    assert_eq!(count, 64 * 4 * d.world.runs.len());
}
