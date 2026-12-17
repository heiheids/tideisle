//! 三座远洋遗迹。蓝图只依赖岛坐标和轮次；房间、桥梁用整数格开凿。
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Theme {
    Hive = 0,
    Necropolis = 1,
    Palace = 2,
}
use Theme::*;
impl Theme {
    /// 调用方已确认是入口；对任意岛屿请使用 ruins::theme。
    pub fn of(isle: &Isle) -> Option<Self> {
        match isle.special() {
            1 => Some(Hive),
            2 => Some(Necropolis),
            3 => Some(Palace),
            _ => None,
        }
    }
    pub fn name(self) -> [&'static str; 2] {
        match self {
            Hive => ["虫巢", "The Hive"],
            Necropolis => ["亡灵墓城", "Necropolis"],
            Palace => ["深潮水母宫", "Medusa Palace"],
        }
    }
    pub fn accent(self) -> u32 {
        match self {
            Hive => 0xd99246,
            Necropolis => 0xa88acd,
            Palace => 0x47b9ca,
        }
    }
}

fn stamp(p: &mut Plan, center: IVec2, radius: i32, theme: Theme) {
    for y in -radius..=radius {
        for x in -radius..=radius {
            let inside = match theme {
                Hive => 2 * x.abs() + y.abs() <= 2 * radius + 1,
                Necropolis => x.abs() + y.abs() <= 2 * radius - 2,
                Palace => x * x + y * y <= radius * radius,
            };
            let q = center + ivec2(x, y);
            if inside && q.min_element() >= 1 && q.max_element() < SIDE as i32 - 1 {
                p.floor[q.y as usize * SIDE + q.x as usize] = true;
            }
        }
    }
}

pub(super) fn generate(theme: Theme, seed: u64) -> Plan {
    // 错排蜂房、双侧墓街、八瓣环廊。最后一个节点是首领厅，首个节点不刷怪。
    type Layout = ([(i32, i32); 9], &'static [(usize, usize)]);
    let (rooms, bridges): Layout = match theme {
        Hive => (
            [
                (12, 12),
                (33, 12),
                (55, 12),
                (59, 35),
                (38, 35),
                (17, 35),
                (12, 58),
                (33, 58),
                (55, 58),
            ],
            &[
                (0, 1),
                (0, 5),
                (1, 2),
                (1, 4),
                (2, 3),
                (3, 4),
                (4, 5),
                (4, 7),
                (5, 6),
                (6, 7),
                (7, 8),
                (3, 8),
            ],
        ),
        Necropolis => (
            [
                (35, 59),
                (11, 59),
                (59, 59),
                (11, 35),
                (35, 35),
                (59, 35),
                (11, 11),
                (59, 11),
                (35, 11),
            ],
            &[
                (0, 1),
                (0, 2),
                (1, 3),
                (2, 5),
                (3, 4),
                (4, 5),
                (3, 6),
                (5, 7),
                (6, 8),
                (7, 8),
            ],
        ),
        Palace => (
            [
                (35, 60),
                (15, 55),
                (55, 55),
                (10, 35),
                (60, 35),
                (15, 15),
                (55, 15),
                (35, 10),
                (35, 35),
            ],
            &[
                (0, 1),
                (0, 2),
                (1, 3),
                (2, 4),
                (3, 5),
                (4, 6),
                (5, 7),
                (6, 7),
                (7, 8),
                (3, 8),
                (4, 8),
            ],
        ),
    };
    let mut rng = OceanSeed(seed ^ 0x5469_6465_6973_6c65);
    let rotation = (rng.unit() * 4.) as usize;
    let centers = rooms.map(|(x, y)| {
        let mut q = ivec2(x, y) - IVec2::splat(35);
        for _ in 0..rotation {
            q = ivec2(-q.y, q.x);
        }
        q + IVec2::splat(35)
    });
    let point = |q: IVec2| (q.as_vec2() + Vec2::splat(0.5)) * TILE;
    let mut p = Plan {
        start: point(centers[0]),
        floor: [false; SIDE * SIDE],
        theme: Some(theme),
        cave: None,
        name: theme.name(),
        guards: Vec::with_capacity(8),
    };
    for (i, &q) in centers.iter().enumerate() {
        let chief = i == 8;
        let radius = if chief {
            11
        } else {
            9 + (rng.unit() * 2.) as i32
        };
        stamp(&mut p, q, radius, theme);
        if theme == Hive {
            // 次巢朝主巢敞开，扩出可侧绕的弧形凹室。
            let dir = if rng.unit() < 0.5 { -1 } else { 1 };
            stamp(&mut p, q + ivec2(7 * dir, 5), 5, Hive);
        }
        if i > 0 {
            p.guards.push(Guard {
                p: point(q),
                kind: if chief {
                    22 + theme as usize
                } else {
                    13 + 3 * theme as usize
                },
                rank: if chief { 2 } else { 0 },
                level: if i < 5 { 11 } else { 12 },
            });
        }
    }
    for &(i, j) in bridges {
        let a = centers[i];
        let delta = centers[j] - a;
        let n = delta.abs().max_element();
        let width = 3 + (rng.unit() * 2.) as i32;
        for step in 0..=n {
            stamp(&mut p, a + delta * step / n, width, theme);
        }
    }
    p
}

#[test]
fn large_floors_and_save_slots() {
    use crate::world::World;
    let mut ranges = [(usize::MAX, 0); 4];
    for seed in 0..12 {
        let mut w = World::seeded(seed);
        w.runs = std::array::from_fn(|j| j as u32 + 5);
        let saved: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        assert_eq!(w.runs, saved.runs);
        let mut found = [false; 3];
        let mut old_max = 0;
        for (id, isle) in w
            .isles
            .iter()
            .enumerate()
            .filter(|(_, i)| site(&w.isles, i))
        {
            let plan = crate::ruins::plan(&w, isle);
            let count = plan.floor.iter().filter(|b| **b).count();
            let idx = plan.theme.map_or(0, |t| 1 + t as usize);
            ranges[idx] = (ranges[idx].0.min(count), ranges[idx].1.max(count));
            let Some(t) = plan.theme else {
                old_max = old_max.max(count);
                continue;
            };
            assert!(count >= old_max * 3, "{count} vs {old_max}");
            assert_eq!(crate::ruins::theme(&saved, id), Some(t));
            assert_eq!(
                crate::ruins::plan(&saved, &saved.isles[id]).floor,
                Plan::generate(isle, 17 + t as u32).floor
            );
            assert!(isle.distance(isle.p) < -100.);
            assert!(!crate::settlement::blocked(&saved, isle.p));
            assert!(!found[t as usize]);
            found[t as usize] = true;
        }
        assert!(found.into_iter().all(|v| v));
    }
    eprintln!("Walkable tiles: {ranges:?}");
}
