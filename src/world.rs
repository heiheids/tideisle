//! 世界坐标以逻辑像素计。碰撞、岸线绘制和扩建预览共用同一份距离场。
use macroquad::prelude::*;

/// 以 0.3 发行版的刷新间隔为基准。只控制天然资源，农田和树苗独立计时。
pub fn respawn(kind: usize) -> f32 {
    const RATE: f32 = 0.5 * 0.30;
    let seconds = match kind {
        0 | 1 | 9 => 0., // 成树不重生，树苗使用独立生长计时。
        10..=17 => 85.,
        k if crate::stone::resource(k) => 85.,
        _ => 22.,
    };
    seconds / RATE
}
/// 主动栽种从萌芽开始，独立于天然资源的刷新倍率。
pub const SAPLING_SECONDS: f32 = 110.;
pub const LIMIT: f32 = 57_600.;
mod ocean;
pub use ocean::expand;
pub const SPAWN: Vec2 = vec2(12., 36.);
pub const PATCH_RADIUS: f32 = 50.;
pub const INLET: f32 = 32.;
mod inlet;
mod shapes;
mod stone_sites;
pub use inlet::{excavate, excavate_grid};
pub use shapes::shoreline;
/// 两格地板宽，外沿压实 6 单位，保证最高潮时接缝也能步行。
pub const BLOCK: f32 = 80.;
/// 大格中心为 20+80n，小格中心为 40n，互不相交。用中心区分挖坑尺寸，旧档无需转换。
pub fn grid_half(p: Vec2) -> f32 {
    if p == crate::settlement::snap(4, p) {
        BLOCK * 0.25
    } else {
        BLOCK * 0.5
    }
}
/// 核心区域相交才算覆盖，压实外沿不占相邻建造格。
pub fn grid_overlap(p: Vec2, q: Vec2) -> bool {
    (p - q).abs().max_element() < grid_half(p) + grid_half(q)
}
pub fn patch_distance(delta: Vec2, r: f32, square: bool) -> f32 {
    if !square {
        return delta.length() - r;
    }
    // 未叠加潮差的物理半径：小格 26..30、大格 46..50，坑口分别为 27/47。
    let half = if r < BLOCK * 0.5 {
        BLOCK * 0.25
    } else {
        BLOCK * 0.5
    };
    let q = delta.abs() - Vec2::splat(half);
    q.max(Vec2::ZERO).length() + q.max_element().min(0.) - (r - half)
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Node {
    pub p: Vec2,
    pub kind: usize,
    pub cooldown: f32,
}
/// 主矿用于地图标注。岛上实际矿点、树木等仍在 World.nodes 中，独立计时。
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Isle {
    /// None 表示尚未完成远洋选址的旧档；不可把 false 当作缺省值。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<bool>,
    #[serde(default)]
    pub biome: crate::biome::Biome,
    #[serde(default)]
    pub phase: f32,
    #[serde(default)]
    pub shape: u32,
    pub p: Vec2,
    pub r: f32,
    pub ore: usize,
}

/// 铁、铜、煤能在主岛用石镐开采；合金所需的锡不能锁在合金镐之后。
pub fn required(kind: usize) -> usize {
    match kind {
        10..=12 | 331 | 339 | 345 | crate::items::CLAY_ORE => 1,
        13..=15 | 340 | 342..=344 => 2,
        16..=17 | 341 => 3,
        _ => 0,
    }
}

// 仅生成时使用局部 SplitMix64，不改变天气、命名等其它系统的随机序列。
pub(crate) struct OceanSeed(pub(crate) u64);
impl OceanSeed {
    pub(crate) fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) >> 40) as f32 / 16777216.
    }
}

/// 用树根坐标而不是资源下标做键，避免砍伐或铺地板改变别的树的进度。
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Shake {
    pub p: Vec2,
    pub at: f64,
    pub count: u8,
}
pub const SHAKE_INTERVAL: f64 = 0.5;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct World {
    #[serde(default)]
    stones_surveyed: bool,
    #[serde(default)]
    coal_surveyed: bool,
    #[serde(default)]
    clay_surveyed: bool,
    pub nodes: Vec<Node>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shakes: Vec<Shake>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub orchard: Vec<crate::orchard::Tree>,
    #[serde(default)]
    pub market: crate::village::Market,
    /// 耕地与作物分层保存，收获时不丢失整地状态。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub farmland: Vec<Vec2>,
    #[serde(default)]
    pub factory: crate::industry::Factory,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lights: Vec<crate::lighting::Light>,
    pub patches: Vec<Vec2>,
    /// 从海边向内挖出的缺口，仅扣除天然地形，后续填海可重新覆盖。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inlets: Vec<Vec2>,
    /// 新挖地块只存填海网格中心；旧档的自由圆形海槽仍走原距离场。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub digs: Vec<Vec2>,
    /// 旧档的圆形填海不能因升级而改变。首次铺方块时记录分界下标。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocks_from: Option<usize>,
    /// 仅记录待沉积的填海地块。老存档没有这张表，全部保留原有成熟海岸。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settling: Vec<(usize, f32)>,
    /// 仅非泥土方块记录 (地块下标, 背包编号)，索引递增。缺表的旧档全部视为泥土。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fill_materials: Vec<(usize, usize)>,
    pub isles: Vec<Isle>,
    /// 前十二位为近海遗迹，末三位为远洋大型地牢，按主题固定。
    #[serde(default, deserialize_with = "read_runs")]
    pub runs: [u32; 15],
    /// 旧档仍有人、守卫或战利品的房间，下轮再替换地形。
    #[serde(default)]
    pub legacy_rooms: u16,
    pub built: Vec<crate::craft::Site>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub waystone_names: std::collections::BTreeMap<usize, String>,
    /// 建筑索引 → 箱格 → 物品编号；取空后仍保留，不依赖空栈的 id。
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub chest_locks: std::collections::BTreeMap<usize, std::collections::BTreeMap<usize, usize>>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub(crate) smelts: std::collections::BTreeMap<usize, crate::inventory::smelt::Batch>,
    pub fires: Vec<Vec2>,
}
// 兼容旧八槽及十二槽，追加的新地牢从轮次零开始。
fn read_runs<'de, D: serde::Deserializer<'de>>(de: D) -> Result<[u32; 15], D::Error> {
    let old = <Vec<u32> as serde::Deserialize>::deserialize(de)?;
    if !matches!(old.len(), 8 | 12 | 15) {
        return Err(serde::de::Error::custom("invalid dungeon count"));
    }
    let mut out = [0; 15];
    out[..old.len()].copy_from_slice(&old);
    Ok(out)
}
#[test]
fn legacy_runs_and_seasonal_islands() {
    let w = World::seeded(42);
    let mut data = serde_json::to_value(&w).unwrap();
    data["runs"] = serde_json::json!([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    let old: World = serde_json::from_value(data.clone()).unwrap();
    assert_eq!(old.runs, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0, 0, 0]);
    data["runs"] = serde_json::json!([1, 2, 3, 4, 5, 6, 7, 8]);
    let parsed: World = serde_json::from_value(data).unwrap();
    assert_eq!(parsed.runs, [1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0]);
    for group in [
        &parsed.isles[..6],
        &parsed.isles[6..14],
        &parsed.isles[14..24],
    ] {
        for b in crate::biome::ALL {
            assert!(group.iter().any(|i| i.biome == b));
        }
    }
}
impl Isle {
    pub fn distance(&self, p: Vec2) -> f32 {
        shoreline(self.biome, self.shape, self.phase, self.r, p - self.p)
    }
}
impl World {
    /// v10 及之前只有被砍的成树用正冷却；kind=9 才是仍需生长的树苗。
    pub fn remove_old_stumps(&mut self) {
        self.nodes.retain(|n| n.kind > 1 || n.cooldown <= 0.);
        self.prune_shakes();
    }
    pub fn prune_shakes(&mut self) {
        self.shakes
            .retain(|s| self.nodes.iter().any(|n| n.p == s.p && n.kind < 2));
    }
    /// 只有房主推进，跳过夜晚和正常帧共用此入口。
    pub fn grow(&mut self, dt: f32) {
        // 果树首次结果的 2–3 日已包含幼苗期，整夜跳时也只扣一次。
        for tree in &mut self.orchard {
            tree.left = (tree.left - dt).max(0.);
        }
        for n in &mut self.nodes {
            if n.kind < 2 {
                continue;
            }
            n.cooldown = (n.cooldown - dt).max(0.);
            if n.kind == 9 && n.cooldown == 0. {
                n.kind = 1;
            }
        }
    }
    pub fn region(&self, p: Vec2) -> Option<&Isle> {
        self.nearby_indexed(p)
            .map(|(_, isle)| isle)
            .find(|i| i.p.distance_squared(p) < (i.r * 1.16 + 60.).powi(2) && i.distance(p) < 60.)
    }
    pub fn new() -> Self {
        Self::seeded(0)
    }

    pub fn seeded(seed: u64) -> Self {
        let mut w = Self::original(seed);
        w.thin();
        w.reshape(seed);
        crate::orchard::nearby(&mut w, seed);
        expand(&mut w, seed);
        crate::dungeon::spread::assign(&mut w, &[]);
        w.seed_stones(seed, &crate::water::Water::default());
        w
    }
    /// 用旧生成器确认哪些点是天然资源，迁移时不触碰玩家亲手栽的树。
    pub fn migrate_nodes(&mut self, seed: u64) {
        let old = Self::original(seed);
        if old.isles != self.isles {
            return;
        }
        let mut new = Self::original(seed);
        new.thin();
        self.nodes.retain_mut(|s| {
            if !old.nodes.iter().any(|o| o.p == s.p) {
                return true;
            }
            if s.kind != 9 {
                s.cooldown /= 0.30;
            }
            new.nodes.iter().any(|o| o.p == s.p)
        });
    }
    fn original(seed: u64) -> Self {
        let nodes = [
            (-340, -86, 0),
            (-278, -150, 0),
            (-232, -95, 1),
            (-156, -172, 0),
            (-190, -62, 2),
            (-117, -48, 0),
            (-67, -146, 0),
            (112, -132, 1),
            (197, -154, 0),
            (248, -89, 0),
            (342, -48, 1),
            (305, 34, 0),
            (204, 46, 2),
            (-322, 30, 2),
            (-252, 69, 0),
            (-215, 155, 1),
            (-280, 156, 0),
            (-145, 157, 2),
            (111, 197, 2),
            (187, 200, 0),
            (246, 130, 1),
            (87, 108, 2),
            (-58, 70, 4),
            (87, -8, 3),
            (8, 116, 5),
            (-182, 12, 3),
            (170, -45, 4),
            (309, 85, 5),
            (-98, 125, 5),
            (-8, -84, 6),
            (156, 85, 3),
            (-318, 109, 4),
            (62, -145, 5),
            // 出生点周围可以徒手捡到树枝、小石子与草，不受海图种子影响。
            (-24, 20, 4),
            (55, -36, 4),
            (-97, -1, 4),
            (139, 143, 4),
            (-125, 62, 4),
            (14, -43, 7),
            (58, 61, 7),
            (-40, 106, 7),
            (-98, 45, 7),
            (-150, 99, 7),
            (129, 33, 7),
            (4, 80, 8),
            (-48, -22, 8),
            (38, 91, 8),
            (-172, 58, 8),
            (226, -21, 8),
            (60, -84, 9),
            (-184, -135, 9),
            // 初期熔炼原料放在主岛两侧与北坡，不需要先有木筏。
            (-28, -174, 10),
            (-357, -20, 10),
            (165, -97, 10),
            (21, -206, 11),
            (-273, -15, 11),
            (284, -7, 12),
            (-100, -200, 12),
        ]
        .into_iter()
        .map(|(x, y, kind)| Node {
            p: vec2(x as f32, y as f32),
            kind,
            cooldown: if kind == 9 { SAPLING_SECONDS } else { 0. },
        })
        .collect();
        let mut w = Self {
            stones_surveyed: false,
            coal_surveyed: false,
            clay_surveyed: false,
            runs: [0; 15],
            legacy_rooms: 0,
            market: Default::default(),
            farmland: vec![],
            factory: Default::default(),
            lights: Vec::new(),
            nodes,
            shakes: vec![],
            orchard: vec![],
            patches: vec![],
            inlets: vec![],
            digs: vec![],
            blocks_from: None,
            settling: vec![],
            fill_materials: vec![],
            isles: Vec::with_capacity(24),
            built: vec![],
            chest_locks: Default::default(),
            waystone_names: Default::default(),
            smelts: Default::default(),
            fires: vec![],
        };
        // 各类分别隔点保留，避免稀少矿种被统一步长全部筛掉。
        let mut counts = [0; 18];
        w.nodes.retain(|n| {
            if base(n.p) >= -6. || crate::water::Water::default().blocked(n.p) {
                return false;
            }
            counts[n.kind] += 1;
            counts[n.kind] % 2 == 1
        });
        let mut rng = OceanSeed(seed);
        // 每圈均分扇区后独立抖动，主矿轮换。即使极端种子也不会缺矿或重叠。
        for (count, range, ores) in [
            (6, 1900., &[11, 12, 13][..]),
            (8, 3700., &[14, 15][..]),
            (10, 5900., &[16, 17][..]),
        ] {
            let start = rng.unit() * std::f32::consts::TAU;
            let offset = (rng.unit() * ores.len() as f32) as usize;
            for i in 0..count {
                let turn = (i as f32 + 0.34 * (rng.unit() - 0.5)) / count as f32;
                let p = Vec2::from_angle(start + turn * std::f32::consts::TAU)
                    * (range + 760. * (rng.unit() - 0.5));
                let isle = Isle {
                    gate: None,
                    shape: 0,
                    p,
                    r: 155. + 285. * rng.unit(),
                    biome: crate::biome::ALL[(i + offset + count) % crate::biome::ALL.len()],
                    phase: rng.unit() * std::f32::consts::TAU,
                    ore: ores[(i + offset) % ores.len()],
                };
                w.isles.push(isle);
                // 整组旋转与缩放，主矿成簇；岛中心留空，海滨提供补给。
                let dir = Vec2::from_angle(rng.unit() * std::f32::consts::TAU);
                let secondary = match isle.ore {
                    11..=13 => 3,
                    14..=15 => 13,
                    _ => 14 + i % 2,
                };
                for (x, y, kind) in [
                    (-0.54, -0.11, isle.ore),
                    (-0.24, -0.49, isle.ore),
                    (-0.41, 0.33, isle.ore),
                    (0.23, -0.56, 10),
                    (0.54, -0.19, secondary),
                    (0.49, 0.39, i % 2),
                    (0.09, 0.66, 4),
                    (-0.52, 0.73, 5),
                    (0.74, 0.14, 8),
                ]
                .into_iter()
                .skip(i % 2)
                .step_by(2)
                {
                    w.nodes.push(Node {
                        p: {
                            let mut at = p + dir.rotate(vec2(x, y)) * isle.r;
                            while isle.distance(at) > -18. {
                                at = at.lerp(p, 0.1);
                            }
                            at
                        },
                        kind,
                        cooldown: 0.,
                    });
                }
            }
        }
        // 天然树丛随岛屿面积增加，留出中心与矿点周围的通行空间。
        for isle in &w.isles {
            let count = (isle.r * isle.r / 18500.).ceil() as usize + 1;
            for i in 0..count {
                for _ in 0..30 {
                    let p = isle.p
                        + Vec2::from_angle(rng.unit() * std::f32::consts::TAU)
                            * (0.25 + 0.8 * rng.unit())
                            * isle.r;
                    if isle.distance(p) < -28.
                        && w.nodes.iter().all(|n| n.p.distance_squared(p) > 58. * 58.)
                    {
                        w.nodes.push(Node {
                            p,
                            kind: if i % 4 == 3 { 2 } else { i % 2 },
                            cooldown: 0.,
                        });
                        break;
                    }
                }
            }
        }
        w
    }
    /// 同一批生成点中优先保留开局材料和主矿。只在创建地图时运行，不删除玩家种植的树。
    fn thin(&mut self) {
        let total = self.nodes.len().div_ceil(2);
        let mut keep = vec![false; self.nodes.len()];
        for (kind, n) in [
            (0, 1),
            (1, 1),
            (2, 1),
            (3, 1),
            (4, 3),
            (5, 1),
            (7, 3),
            (8, 2),
            (10, 1),
            (11, 1),
            (12, 1),
        ] {
            let mut ids: Vec<_> = self
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, s)| s.kind == kind && s.p.length() < 550.)
                .map(|(i, s)| (s.p.distance(SPAWN) as u32, i))
                .collect();
            ids.sort_unstable();
            for (_, i) in ids.into_iter().take(n) {
                keep[i] = true;
            }
        }
        let mut pool = Vec::new();
        for isle in &self.isles {
            let mut trees = false;
            for (i, s) in self
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, s)| s.p.distance(isle.p) < isle.r * 1.17)
            {
                if s.kind == isle.ore || (s.kind < 2 && !trees) {
                    keep[i] = true;
                    trees |= s.kind < 2;
                } else {
                    pool.push(i);
                }
            }
        }
        // 余量按位置哈希均匀摊开，各岛都有开采点及木材。
        pool.sort_by_key(|&i| {
            let p = self.nodes[i].p;
            (p.x.to_bits() ^ p.y.to_bits().rotate_left(11)).wrapping_mul(2654435761)
        });
        for i in pool
            .into_iter()
            .take(total.saturating_sub(keep.iter().filter(|&&x| x).count()))
        {
            keep[i] = true;
        }
        let mut iter = keep.into_iter();
        self.nodes.retain(|_| iter.next().unwrap());
    }
    pub fn distance(&self, p: Vec2) -> f32 {
        self.modified(p, self.natural_distance(p))
    }
    // 连续挖掘时不把刚形成的坑沿误判成天然沙滩。
    pub(crate) fn natural_distance(&self, p: Vec2) -> f32 {
        // 海色、钓区和移动只依赖近岸距离（最远 220），远洋饱和避免全表遍历。
        let start = if p.abs().max_element() < 1024. {
            base(p).min(256.)
        } else {
            256.
        };
        self.nearby_indexed(p)
            .map(|(_, isle)| isle)
            .fold(start, |d, isle| {
                if isle.p.distance_squared(p) > (d.max(0.) + 1.16 * isle.r).powi(2) {
                    d
                } else {
                    d.min(isle.distance(p))
                }
            })
    }
    pub fn block(&self, i: usize) -> bool {
        self.blocks_from.is_some_and(|first| i >= first)
    }
    pub fn fill_item(&self, index: usize) -> usize {
        self.fill_materials
            .binary_search_by_key(&index, |v| v.0)
            .map_or(63, |i| self.fill_materials[i].1)
    }
    /// 回收与耕种按方块核心命中，不把相邻地块压实的十单位外沿算成覆盖。
    pub fn fill_at(&self, p: Vec2) -> Option<usize> {
        let start = self.blocks_from?;
        let large = crate::settlement::snap(11, p);
        let small = crate::settlement::snap(4, p);
        self.patches
            .iter()
            .enumerate()
            .skip(start)
            .find_map(|(i, &q)| (q == large || q == small).then_some(i))
    }
    /// 只允许同尺寸原位回填，禁止用整块跨盖一个或多个四分坑，反向亦然。
    pub fn fill_fits(&self, p: Vec2) -> bool {
        !self.patches.iter().enumerate().any(|(i, &q)| {
            if self.block(i) {
                grid_overlap(p, q)
            } else {
                q == p
            }
        }) && !self.digs.iter().any(|&q| q != p && grid_overlap(p, q))
    }
    pub fn settling_at(&self, index: usize) -> bool {
        self.settling.binary_search_by_key(&index, |v| v.0).is_ok()
    }
    /// 大小格都保留同宽压实边缘，未固结预留四单位；旧圆盘沿用六单位。
    pub fn patch_radius(&self, index: usize) -> f32 {
        let square = self.block(index);
        let radius = if square {
            grid_half(self.patches[index]) + 10.
        } else {
            PATCH_RADIUS
        };
        if self.settling_at(index) && self.fill_item(index) != 367 {
            radius - if square { 4. } else { 6. }
        } else {
            radius
        }
    }
    pub fn settle(&mut self, now: f32) -> bool {
        let n = self.settling.len();
        // 沙土到期即转为对应尺寸的泥土，回收也不再产出沙土。大块沿用缺省泥土编号。
        let materials = &mut self.fill_materials;
        self.settling.retain(|&(index, due)| {
            if due > now {
                return true;
            }
            if let Ok(i) = materials.binary_search_by_key(&index, |v| v.0) {
                match materials[i].1 {
                    368 => materials[i].1 = 63,
                    369 => materials[i].1 = 367,
                    _ => (),
                }
            }
            false
        });
        if self.settling.len() == n {
            return false;
        }
        materials.retain(|&(_, id)| id != 63);
        true
    }
    /// 烘焙主岛时跳过圆岛；所有填海都与碰撞保持相同半径。
    #[cfg(test)]
    pub fn local_distance(&self, p: Vec2) -> f32 {
        self.modified(p, base(p))
    }
    fn modified(&self, p: Vec2, d: f32) -> f32 {
        let d = excavate_grid(excavate(d, p, &self.inlets), p, &self.digs);
        self.patches.iter().enumerate().fold(d, |d, (i, c)| {
            d.min(patch_distance(p - *c, self.patch_radius(i), self.block(i)))
        })
    }
    pub fn valid_digs(&self) -> bool {
        // 将大坑展开为四个小格键，一次排除重复、跨尺寸重叠及不对齐坐标。
        let mut seen = std::collections::HashSet::new();
        self.digs.iter().all(|&p| {
            if !p.is_finite() || p.abs().max_element() > LIMIT - PATCH_RADIUS {
                return false;
            }
            if p == crate::settlement::snap(4, p) {
                return seen.insert(p.as_ivec2());
            }
            p == crate::settlement::snap(11, p)
                && [-20., 20.].into_iter().all(|x| {
                    [-20., 20.]
                        .into_iter()
                        .all(|y| seen.insert((p + vec2(x, y)).as_ivec2()))
                })
        })
    }
    // 挖空的格中心深于通常的填海范围，允许原位补回一次。填海仍覆盖而不删除
    // 开挖记录，回收材料后只露出水面，不能重新铲取泥土。
    pub fn coastal(&self, p: Vec2) -> bool {
        if p.abs().max_element() > LIMIT - PATCH_RADIUS {
            return false;
        }
        if !p.is_finite() || !self.fill_fits(p) {
            return false;
        }
        let depth = self.distance(p);
        if self.digs.contains(&p) || (6.0..=35.0).contains(&depth) {
            return true;
        }
        if depth > 35. {
            return false;
        }
        // 岸线常斜穿格子，中心虽在陆地，角落仍有水。连同相邻填海块的
        // 压实边缘采样，避免只看四角漏掉两块之间的细缝。
        let h = grid_half(p);
        (-4..=4).any(|x| {
            (-4..=4).any(|y| self.distance(p + vec2(x as f32, y as f32) * (h / 4.)) >= 0.)
        })
    }
}
// 几个相交的海岬叠加不同尺度的水蚀起伏。
pub fn base(p: Vec2) -> f32 {
    let (x, y) = (p.x, p.y);
    let q = p + vec2(
        10. * (y * 0.043).sin() + 3. * (x * 0.14 + y * 0.19).sin(),
        11. * (x * 0.032).sin() + 3. * (x * 0.13 - y * 0.17).sin(),
    );
    let oval = |a, b, r| ((q - vec2(a, b)) * vec2(0.83, 1.)).length() - r;
    oval(-219., -16., 165.)
        .min(oval(-215., 89., 116.))
        .min(oval(0., -65., 211.))
        .min(oval(194., -32., 177.))
        .min(oval(159., 113., 126.))
        .min(oval(315., -8., 108.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_route_without_raft() {
        let w = World::new();
        // 用直线路径检查开局材料与冶炼所需的三类矿，不能跨过水域。
        let mut counts = [0; 13];
        for node in &w.nodes {
            if node.kind >= counts.len()
                || node.p.length() > 500.
                || (node.kind < 10 && node.p.distance(SPAWN) > 180.)
            {
                continue;
            }
            if (0..=100).all(|i| base(SPAWN.lerp(node.p, i as f32 / 100.)) < -4.) {
                counts[node.kind] += 1;
            }
        }
        assert!(
            counts[4] >= 3 && counts[7] >= 3 && counts[8] >= 1,
            "{counts:?}"
        );
        assert!(counts[10..=12].iter().all(|&n| n >= 1), "{counts:?}");
        assert_eq!(
            (10..=17).map(required).collect::<Vec<_>>(),
            [1, 1, 1, 2, 2, 2, 3, 3]
        );
    }

    #[test]
    fn seeded_belts_are_complete_and_separated() {
        assert_eq!(World::seeded(7).isles, World::seeded(7).isles);
        assert_ne!(World::seeded(7).isles, World::seeded(8).isles);
        for seed in (0..32).chain([u64::MAX]) {
            let w = World::seeded(seed);
            assert_eq!(w.isles.len(), 400);
            assert!(w.nodes.iter().all(|n| w.distance(n.p) < -4.));
            let mut counts = [0; 18];
            let mut quadrants = [false; 4];
            for (i, island) in w.isles[..24].iter().enumerate() {
                let p = island.p;
                counts[island.ore] += 1;
                quadrants[(p.x > 0.) as usize + 2 * ((p.y > 0.) as usize)] = true;
                assert!(p.abs().max_element() + island.r < LIMIT);
                assert!(
                    w.isles[..i]
                        .iter()
                        .all(|other| other.p.distance(p) > other.r + island.r + 100.)
                );
                let range = match island.ore {
                    11..=13 => 1900.,
                    14..=15 => 3700.,
                    16..=17 => 5900.,
                    _ => panic!(),
                };
                assert!((range - p.length()).abs() <= 380.01);
                let vein = w
                    .nodes
                    .iter()
                    .filter(|n| n.kind == island.ore && n.p.distance(p) < island.r);
                assert_eq!(vein.count(), 2 - i % 2);
            }
            assert_eq!(counts[11..=17], [2, 2, 2, 4, 4, 5, 5]);
            assert_eq!(quadrants, [true; 4]);
        }
    }

    #[test]
    fn fill_land_centered_gap_next_to_existing_block() {
        for (id, size) in [(367, 40.), (11, 80.)] {
            let mut w = World::new();
            let mut found = false;
            'search: for x in -13..=13 {
                for y in -13..=13 {
                    let p = crate::settlement::snap(id, vec2(x as f32, y as f32) * size);
                    if w.distance(p) >= 0. || !w.valid(id, p) { continue; }
                    for dir in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                        let q = p + dir * size;
                        if !w.valid(id, q) { continue; }
                        let mut pair = World::new();
                        assert!(pair.place(id, q, 0.));
                        if !pair.valid(id, p) { continue; }
                        assert!(pair.place(id, p, 0.));
                        assert!(!pair.place(id, p, 0.));
                        assert!(pair.distance((p + q) * 0.5) < 0.);
                        found = true;
                        break 'search;
                    }
                }
            }
            assert!(found, "no shoreline gap for {id}");
            assert!(!w.place(id, crate::settlement::snap(id, Vec2::ZERO), 0.));
        }
    }

    #[test]
    fn distant_coast_uses_the_same_patch_radius() {
        let mut w = World::new();
        let island = w.isles[0];
        let p = (0..850)
            .map(|r| island.p + Vec2::X * r as f32)
            .find(|&p| island.distance(p) > 18.)
            .unwrap();
        assert!(w.local_distance(island.p) > 0. && w.distance(island.p) < 0.);
        assert!(w.coastal(p));
        w.patches.push(p);
        assert_eq!(w.local_distance(p), -PATCH_RADIUS);
        assert_eq!(w.distance(p), -PATCH_RADIUS);
        assert!(!w.coastal(p));
        w.patches.push(vec2(LIMIT - 100., 0.));
        assert!(!w.coastal(vec2(LIMIT - 30., 0.)));
    }
}

#[test]
fn density_migration_preserves_player_crops() {
    for seed in 0..128 {
        let mut old = World::original(seed);
        let mut new = World::original(seed);
        new.thin();
        assert_eq!(new.nodes.len(), old.nodes.len().div_ceil(2));
        old.nodes.push(Node {
            p: SPAWN,
            kind: 9,
            cooldown: 77.,
        });
        old.migrate_nodes(seed);
        assert_eq!(old.nodes.len(), new.nodes.len() + 1);
        assert_eq!(old.nodes.last().unwrap().cooldown, 77.);
    }
    for (k, prev) in [(2, 44.), (10, 170.)] {
        assert!((respawn(k) * 0.3 - prev).abs() < 0.001);
    }
}

#[test]
fn migrate_v6_on_disk_keeps_old_coast() {
    use crate::save;
    use std::fs;
    let id = save::new_id(&std::env::temp_dir());
    let root = std::env::temp_dir().join(format!("tide-coast-{id}"));
    let old = root.join("v6");
    let new = root.join("v13");
    fs::create_dir_all(&old).unwrap();
    let mut data = save::Island {
        id,
        name: "岛主".into(),
        world: World::original(id),
        ..Default::default()
    };
    let count = data.world.nodes.len();
    // 树桩不一定在旧生成点（也可能是玩家曾砍掉的手植树）。
    for kind in 0..=1 {
        data.world.nodes.push(Node {
            p: SPAWN + Vec2::X * (46. + kind as f32),
            kind,
            cooldown: 355.,
        });
    }
    data.world.nodes.push(Node {
        p: SPAWN,
        kind: 9,
        cooldown: 68.,
    });
    assert!(data.add_hero("旅人".into(), 1));
    let mut value = serde_json::to_value(&data).unwrap();
    value["version"] = 6.into();
    for key in ["coins", "bonds"] {
        value.as_object_mut().unwrap().remove(key);
        value["others"][0].as_object_mut().unwrap().remove(key);
    }
    value["world"].as_object_mut().unwrap().remove("market");
    for s in value["world"]["isles"].as_array_mut().unwrap() {
        s.as_object_mut().unwrap().remove("shape");
    }
    let file = old.join(format!("{id}.json"));
    let bytes = serde_json::to_vec(&value).unwrap();
    fs::write(&file, &bytes).unwrap();
    save::import_old(&new, &old, 6).unwrap();
    let mut d = save::load(&new, id).unwrap();
    let mut coast = d.world.isles[..24].to_vec();
    for s in &mut coast {
        s.gate = None;
    }
    assert_eq!(data.world.isles, coast);
    assert_eq!(d.world.isles.len(), 400);
    let mut legacy = d
        .world
        .nodes
        .iter()
        .filter(|n| n.kind <= 17 && n.p.abs().max_element() < 7200.);
    // 还原旧版密度筛选结果，逐个确认新石点只追加在旧资源末尾。
    let mut original = World::original(id);
    original.thin();
    assert_eq!(original.nodes.len(), count.div_ceil(2));
    let mut preserved = legacy.clone();
    for expected in &original.nodes {
        let actual = preserved.next().unwrap();
        assert_eq!((actual.kind, actual.p), (expected.kind, expected.p));
    }
    assert_eq!(preserved.next().unwrap().kind, 9);
    // 石头和煤矿普查只允许追加这两类新点，不覆盖老节点。
    assert!(preserved.all(|n| matches!(n.kind, 3 | 10) && n.cooldown == 0.));
    assert_eq!(
        legacy
            .find(|n| n.p == SPAWN && n.kind == 9)
            .unwrap()
            .cooldown,
        68.
    );
    assert!(d.swap_hero(1));
    assert_eq!(d.name, "岛主");
    assert_eq!(fs::read(&file).unwrap(), bytes);
    fs::remove_file(file).unwrap();
    let folder=new.join(save::list(&new)[0].name.clone());
    fs::remove_file(folder.join("island.json")).unwrap();
    fs::remove_file(folder.join("world.id")).unwrap();
    for dir in [folder,old, new, root] {
        fs::remove_dir(dir).unwrap();
    }
}
