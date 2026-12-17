//! 旧蓝图只提供守卫编成。洞室、支路与熔池使用独立种子，坐标单位是一块地砖。
use super::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cave {
    Rock,
    Clay,
    Lava,
}
impl Cave {
    pub fn title(self, en: bool) -> &'static str {
        (match self {
            Self::Rock => ["石头洞穴", "Stone caverns"],
            Self::Clay => ["泥土洞穴", "Earthen burrows"],
            Self::Lava => ["岩浆池洞穴", "Lava pools"],
        })[en as usize]
    }
}

/// 以有间距的巢室为骨架，给泉眼、宝匣和操作距离预留空间。
fn chambers(kind: Cave, r: &mut OceanSeed) -> [Vec2; 9] {
    let mut cells = match kind {
        Cave::Rock => [
            (5, 5),
            (18, 5),
            (29, 7),
            (23, 15),
            (13, 16),
            (5, 20),
            (9, 29),
            (19, 26),
            (29, 29),
        ],
        Cave::Clay => [
            (5, 5),
            (19, 6),
            (29, 5),
            (28, 17),
            (16, 15),
            (6, 18),
            (5, 28),
            (17, 27),
            (29, 29),
        ],
        Cave::Lava => [
            (5, 5),
            (18, 5),
            (29, 5),
            (29, 16),
            (5, 18),
            (5, 29),
            (14, 29),
            (21, 24),
            (29, 29),
        ],
    }
    .map(|(x, y)| vec2(x as f32, y as f32));
    for i in 1..9 {
        for _ in 0..12 {
            let q = (cells[i] + vec2(r.unit() - 0.5, r.unit() - 0.5) * 6.).round();
            if q.min_element() >= 5.
                && q.max_element() <= 29.
                && q.distance(cells[0]) >= 11.
                && (kind != Cave::Lava || q.distance(Vec2::splat(17.)) >= 8.)
                && cells
                    .iter()
                    .enumerate()
                    .all(|(j, c)| i == j || q.distance(*c) >= 8.5)
            {
                cells[i] = q;
                break;
            }
        }
    }
    let (flip, turn, swap) = (r.unit() < 0.5, r.unit() < 0.5, r.unit() < 0.5);
    cells.map(|mut p| {
        if flip {
            p.x = 34. - p.x;
        }
        if turn {
            p.y = 34. - p.y;
        }
        if swap {
            p = vec2(p.y, p.x);
        }
        p
    })
}

fn hollow(p: &mut Plan, c: Vec2, rad: Vec2, facet: bool) {
    let lo = (c - rad).ceil().max(Vec2::ONE).as_ivec2();
    let hi = (c + rad)
        .floor()
        .min(Vec2::splat(OLD_SIDE as f32 - 2.))
        .as_ivec2();
    for y in lo.y..=hi.y {
        for x in lo.x..=hi.x {
            let q = ((vec2(x as f32, y as f32) - c) / rad).abs();
            if if facet {
                q.x + q.y <= 1.45
            } else {
                q.length_squared() <= 1.
            } {
                p.floor[y as usize * SIDE + x as usize] = true;
            }
        }
    }
}
fn tunnel(p: &mut Plan, a: Vec2, b: Vec2, kind: Cave, r: &mut OceanSeed) {
    let bend = (r.unit() - 0.5)
        * match kind {
            Cave::Clay => 8.,
            Cave::Rock => 3.,
            Cave::Lava => 2.,
        };
    let side = (b - a).normalize().perp();
    let n = (a.distance(b) * 3.) as usize;
    let width = 1.25 + r.unit() * 0.65;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let q = a.lerp(b, t) + side * (bend * (std::f32::consts::PI * t).sin());
        hollow(p, q, Vec2::splat(width), false);
    }
}
pub(super) fn carve(p: &mut Plan, isle: &Isle, seed: u64) {
    let kind = match isle.biome {
        Caldera => Cave::Lava,
        Mangrove | Grove | Dune => Cave::Clay,
        _ => Cave::Rock,
    };
    p.cave = Some(kind);
    p.floor.fill(false);
    let mut rng = OceanSeed(seed ^ 0xb3946aafe12d6c01);
    let c = chambers(kind, &mut rng);
    let point = |q: Vec2| (q + Vec2::splat(0.5)) * TILE;
    p.start = point(c[0]);
    let boss = p.guards.iter().position(|g| g.rank == 2).unwrap();
    p.guards.swap(boss, 7);
    for (g, q) in p.guards.iter_mut().zip(&c[1..]) {
        g.p = point(*q);
    }
    for (i, &q) in c.iter().enumerate() {
        let facet = kind == Cave::Rock;
        let radius = vec2(3.7 + rng.unit() * 1.9, 3.1 + rng.unit() * 1.9);
        hollow(p, q, radius, facet);
        for _ in 0..if kind == Cave::Clay { 5 } else { 2 } {
            let lobe = q + Vec2::from_angle(rng.unit() * std::f32::consts::TAU) * radius * 0.8;
            hollow(p, lobe, Vec2::splat(1.6 + rng.unit() * 1.6), facet);
        }
        // 设施两侧要能站人，首领的地面拼花和预警也必须完整落在地面内。
        hollow(
            p,
            q,
            if i == 8 {
                Vec2::splat(5.4)
            } else {
                vec2(3.9, 3.35)
            },
            true,
        );
    }
    if kind == Cave::Lava {
        // 熔池两岸都有栈道，中央保留无法跨越的实心区域。
        for (a, b) in [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 8),
            (8, 7),
            (7, 6),
            (6, 5),
            (5, 4),
            (4, 0),
        ] {
            tunnel(p, c[a], c[b], kind, &mut rng);
        }
    } else {
        // 从已到达洞室随机向附近未开凿的洞室延伸，泥洞增加一条回路。
        let mut linked = [false; 9];
        linked[0] = true;
        for _ in 1..9 {
            let mut best = (f32::INFINITY, 0, 0);
            for i in 0..9 {
                for j in 1..9 {
                    if linked[i] && !linked[j] {
                        let cost = c[i].distance(c[j]) * (0.75 + 0.5 * rng.unit());
                        if cost < best.0 {
                            best = (cost, i, j);
                        }
                    }
                }
            }
            let (_, a, b) = best;
            tunnel(p, c[a], c[b], kind, &mut rng);
            linked[b] = true;
        }
        if kind == Cave::Clay {
            tunnel(p, c[4], c[7], kind, &mut rng);
        }
    }
}

#[test]
fn caves_change_between_runs_and_keep_the_core_of_the_pool_closed() {
    use crate::world::World;
    for seed in 0..16 {
        let w = World::seeded(seed);
        let mut kinds = [false; 3];
        for isle in w
            .isles
            .iter()
            .filter(|i| i.special() == 0 && site(&w.isles, i))
        {
            let mut old = None;
            for run in 0..6 {
                let p = Plan::generate(isle, run);
                let kind = p.cave.unwrap();
                kinds[kind as usize] = true;
                assert_ne!(old, Some(p.floor));
                old = Some(p.floor);
                if kind == Cave::Lava {
                    let core = (OLD_SIDE / 2) * (SIDE + 1);
                    assert!(!p.floor[core]);
                }
            }
        }
        assert!(kinds.into_iter().all(|seen| seen));
    }
}
