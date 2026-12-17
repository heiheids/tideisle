//! 遗迹蓝图。副本使用独立的格子坐标，不修改海岸、资源或建筑。
//! 房主和访客用岛屿位置与轮次重建静态地形；不要消耗战斗与掉落的随机序列。
use crate::{
    biome::Biome::*,
    world::{Isle, OceanSeed},
};
use macroquad::prelude::*;

mod caves;
mod terraces;
pub use caves::Cave;
mod great;
pub use great::Theme;
// 房间世界坐标间距 4096；统一行跨度，不改变旧图的格心或可用边界。
pub const SIDE: usize = 71;
pub const OLD_SIDE: usize = 35;
pub const TILE: f32 = 56.;
#[derive(Clone, Debug, PartialEq)]
pub struct Guard {
    pub p: Vec2,
    pub kind: usize,
    pub rank: u8,
    pub level: u8,
}
#[derive(Debug, PartialEq)]
pub struct Plan {
    pub floor: [bool; SIDE * SIDE],
    pub start: Vec2,
    pub guards: Vec<Guard>,
    pub cave: Option<Cave>,
    pub theme: Option<Theme>,
    pub name: [&'static str; 2],
}
fn cell(i: usize) -> (usize, usize) {
    (6 + 11 * (i % 3), 6 + 11 * (i / 3))
}
fn point(i: usize) -> Vec2 {
    let (x, y) = cell(i);
    vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE
}
fn adjacent(i: usize, j: usize) -> bool {
    (i % 3).abs_diff(j % 3) + (i / 3).abs_diff(j / 3) == 1
}

pub(crate) mod spread;
pub fn site(isles: &[Isle], isle: &Isle) -> bool {
    isle.gate.unwrap_or_else(|| legacy_site(isles, isle))
}
/// 旧入口也决定了村庄位置。升级后仍用原规则选港，避免移动村庄和商人。
pub(crate) fn legacy_site(isles: &[Isle], isle: &Isle) -> bool {
    if isle.outer() {
        // 每类特色岛只选最近的一座。其岛心原本就无村庄且预留了资源间距。
        let special = isle.special();
        return special != 0
            && isles
                .iter()
                .filter(|v| v.special() == special)
                .min_by(|a, b| a.p.length_squared().total_cmp(&b.p.length_squared()))
                .is_some_and(|v| v.p == isle.p);
    }
    isle.ore >= 14
        && isle.biome != Meadow
        && isles
            .iter()
            .take_while(|v| !v.outer())
            .find(|v| v.ore >= 14 && (v.ore >= 16) == (isle.ore >= 16) && v.biome == isle.biome)
            .is_some_and(|v| v.p == isle.p)
}
impl Plan {
    fn seed(isle: &Isle, run: u32) -> u64 {
        let seed =
            ((isle.p.x.round() as i32 as u32 as u64) << 32) | isle.p.y.round() as i32 as u32 as u64;
        seed ^ (run as u64).wrapping_mul(0xd1342543de82ef95)
    }
    pub fn generate(isle: &Isle, run: u32) -> Self {
        if let Some(theme) = Theme::of(isle) {
            return great::generate(theme, Self::seed(isle, run));
        }
        let mut plan = Self::layout(isle, run);
        caves::carve(&mut plan, isle, Self::seed(isle, run));
        plan
    }
    pub fn legacy(isle: &Isle, run: u32) -> Self {
        let mut plan = Self::layout(isle, run);
        terraces::expand(&mut plan, isle, Self::seed(isle, run));
        plan
    }
    fn layout(isle: &Isle, run: u32) -> Self {
        let mut rng = OceanSeed(Self::seed(isle, run));
        let (name, pool, boss) = match isle.biome {
            Dune => (["流沙王陵", "Sunken Kings"], [5, 6, 10], 10),
            Mangrove => (["盘根水窟", "Rootwater Den"], [5, 6, 11], 5),
            Caldera => (["炽心熔井", "Emberwell"], [5, 10, 12], 12),
            Cedar | Meadow => (["雾杉回廊", "Mist Cloister"], [6, 7, 8], 8),
            Snow => (["冰晶裂窟", "Crystal Rift"], [5, 6, 10], 10),
            Grove => (["花枫庭院", "Maple Court"], [5, 6, 11], 11),
        };
        let start = [0, 2, 6, 8][(rng.unit() * 4.) as usize];
        let mut plan = Self {
            floor: [false; SIDE * SIDE],
            start: point(start),
            guards: vec![],
            cave: None,
            theme: None,
            name,
        };
        // 逐次从已连通区域向外扩一间。末端首领房选树深最大的叶节点。
        let mut depth = [0u8; 9];
        depth[start] = 1;
        let mut edges = Vec::new();
        for _ in 1..9 {
            let mut frontier = Vec::new();
            for i in 0..9 {
                for j in 0..9 {
                    if depth[i] > 0 && depth[j] == 0 && adjacent(i, j) {
                        frontier.push((i, j));
                    }
                }
            }
            let (i, j) = frontier[(rng.unit() * frontier.len() as f32) as usize];
            depth[j] = depth[i] + 1;
            edges.push((i, j));
        }
        let end = (0..9).max_by_key(|&i| depth[i]).unwrap();
        let base = if isle.ore >= 16 { 8 } else { 5 };
        for (i, &n) in depth.iter().enumerate() {
            let (x, y) = cell(i);
            let r = if i == end || rng.unit() < 0.45 { 4 } else { 3 };
            for a in x - r..=x + r {
                for b in y - r..=y + r {
                    let dx = a.abs_diff(x);
                    let dy = b.abs_diff(y);
                    plan.floor[b * SIDE + a] = match isle.biome {
                        Dune => true,
                        Mangrove => dx * dx + dy * dy <= r * r + 2,
                        Caldera => dx + dy <= r + 1,
                        Snow => dx + dy <= r + 2,
                        Grove => dx.min(dy) <= 1 || dx.max(dy) < r,
                        _ => dx <= 2 || dy <= 2,
                    };
                }
            }
            if i == start {
                continue;
            }
            let chief = i == end;
            let rank = if chief {
                2
            } else if n >= 4 && rng.unit() < 0.42 {
                1
            } else {
                0
            };
            let kind = if chief {
                boss
            } else {
                pool[(rng.unit() * 3.) as usize]
            };
            plan.guards.push(Guard {
                p: point(i),
                kind,
                rank,
                level: base + if chief { 4 } else { (n / 2).min(3) },
            });
        }
        // 水窟多环，王陵较封闭；不额外打通首领房，防止直接抄近路。
        for i in 0..9 {
            for j in i + 1..9 {
                if i != end
                    && j != end
                    && adjacent(i, j)
                    && rng.unit()
                        < match isle.biome {
                            Mangrove => 0.7,
                            Dune => 0.1,
                            Snow => 0.18,
                            Grove => 0.56,
                            _ => 0.35,
                        }
                {
                    edges.push((i, j));
                }
            }
        }
        for (i, j) in edges {
            let (x, y) = cell(i.min(j));
            let (u, v) = cell(i.max(j));
            for a in x - 1..=u + 1 {
                for b in y - 1..=v + 1 {
                    plan.floor[b * SIDE + a] = true;
                }
            }
        }
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;
    #[test]
    fn expedition_routes() {
        for seed in 0..32 {
            let w = World::seeded(seed);
            let sites: Vec<_> = w.isles.iter().filter(|i| site(&w.isles, i)).collect();
            assert_eq!(sites.len(), crate::biome::ALL.len() * 2 + 3);
            for i in sites {
                let p = Plan::generate(i, 0);
                assert_eq!(p, Plan::generate(i, 0));
                assert_ne!(p, Plan::generate(i, 1));
                assert_eq!(p.guards.iter().filter(|g| g.rank == 2).count(), 1);
                let index = |q: Vec2| (q.y / TILE) as usize * SIDE + (q.x / TILE) as usize;
                let mut seen = [false; SIDE * SIDE];
                let mut stack = vec![index(p.start)];
                while let Some(k) = stack.pop() {
                    if seen[k] || !p.floor[k] {
                        continue;
                    }
                    assert!(
                        k % SIDE > 0 && k % SIDE < SIDE - 1 && k / SIDE > 0 && k / SIDE < SIDE - 1
                    );
                    seen[k] = true;
                    stack.extend([k - 1, k + 1, k - SIDE, k + SIDE]);
                }
                assert_eq!(seen, p.floor);
                assert!(p.guards.iter().all(|g| seen[index(g.p)]
                    && g.p.distance(p.start) >= 11. * TILE
                    && g.level <= 12));
            }
        }
    }
}
