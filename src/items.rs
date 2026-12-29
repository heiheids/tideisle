//! 物品图集、存档和配方共用固定编号。背包与箱子只存格子，空格以 n == 0 判定。
use serde::{Deserialize, Serialize};

/// 半开区间 0..LIMIT 是所有能进入背包、箱子与存档的物品。
mod homestead;
pub const LIMIT: usize = 433;
pub const LEASH: usize = 429;
pub const RANCH_FENCE: usize = 430;
pub const CLAY_ORE: usize = 431;
pub const RAKE: usize = 432;
// 新物品沿用已发布编号；菜谱编号不连续，名称仍由食谱表唯一维护。
const FRUIT: [[&str; 2]; 12] = [
    ["苹果", "Apple"],
    ["梨", "Pear"],
    ["香蕉", "Banana"],
    ["椰子", "Coconut"],
    ["橘子", "Mandarin"],
    ["火龙果", "Dragon fruit"],
    ["苹果树苗", "Apple sapling"],
    ["梨树苗", "Pear sapling"],
    ["香蕉苗", "Banana sapling"],
    ["椰树苗", "Coconut sapling"],
    ["橘树苗", "Mandarin sapling"],
    ["火龙果苗", "Dragon fruit sapling"],
];
const ROCK: [[&str; 2]; 21] = [
    ["石英岩", "Quartzite"],
    ["玄武岩", "Basalt"],
    ["黑曜石", "Obsidian"],
    ["红色大理石", "Red marble"],
    ["白色大理石", "White marble"],
    ["黄色大理石", "Yellow marble"],
    ["页岩", "Shale"],
    ["石英岩填海方块", "Quartzite fill"],
    ["玄武岩填海方块", "Basalt fill"],
    ["黑曜石填海方块", "Obsidian fill"],
    ["红色大理石填海方块", "Red marble fill"],
    ["白色大理石填海方块", "White marble fill"],
    ["黄色大理石填海方块", "Yellow marble fill"],
    ["页岩填海方块", "Shale fill"],
    ["石英岩地板", "Quartzite floor"],
    ["玄武岩地板", "Basalt floor"],
    ["黑曜石地板", "Obsidian floor"],
    ["红色大理石地板", "Red marble floor"],
    ["白色大理石地板", "White marble floor"],
    ["黄色大理石地板", "Yellow marble floor"],
    ["页岩地板", "Shale floor"],
];
/// 按旧编号保留泥土方块，新增的砂石材质共用铺设、回收与对齐规则。
pub fn fill(id: usize) -> bool {
    matches!(id, 63 | 286 | 287 | 346..=352 | 367..=370)
}
const NAMES: [(&str, &str); 78] = [
    ("木材", "Wood"),
    ("石块", "Stone"),
    ("沙子", "Sand"),
    ("鱼", "Fish"),
    ("小麦", "Wheat"),
    ("树枝", "Twig"),
    ("小石子", "Pebble"),
    ("草", "Grass"),
    ("树苗", "Sapling"),
    ("皮革", "Leather"),
    ("煤", "Coal"),
    ("铜矿", "Copper ore"),
    ("铁矿", "Iron ore"),
    ("锡矿", "Tin ore"),
    ("银矿", "Silver ore"),
    ("金矿", "Gold ore"),
    ("钛矿", "Titanium ore"),
    ("水晶", "Crystal"),
    ("铜锭", "Copper bar"),
    ("铁锭", "Iron bar"),
    ("青铜锭", "Bronze bar"),
    ("银锭", "Silver bar"),
    ("金锭", "Gold bar"),
    ("钛锭", "Titanium bar"),
    ("合金锭", "Alloy bar"),
    ("绳子", "Rope"),
    ("木筏", "Raft"),
    ("草绳护符", "Braid charm"),
    ("银戒", "Silver ring"),
    ("金晶坠", "Crystal pendant"),
    ("石斧", "Stone axe"),
    ("石镐", "Stone pickaxe"),
    ("石铲", "Stone shovel"),
    ("钓竿", "Fishing rod"),
    ("铁斧", "Iron axe"),
    ("铁镐", "Iron pickaxe"),
    ("铁铲", "Iron shovel"),
    ("合金斧", "Alloy axe"),
    ("合金镐", "Alloy pickaxe"),
    ("合金铲", "Alloy shovel"),
    ("皮帽", "Leather cap"),
    ("皮衣", "Leather tunic"),
    ("皮裤", "Leather pants"),
    ("皮靴", "Leather boots"),
    ("铁盔", "Iron helm"),
    ("铁甲", "Iron vest"),
    ("铁护腿", "Iron greaves"),
    ("铁靴", "Iron boots"),
    ("合金盔", "Alloy helm"),
    ("合金甲", "Alloy vest"),
    ("合金护腿", "Alloy greaves"),
    ("合金靴", "Alloy boots"),
    ("工作台", "Workbench"),
    ("木屋", "Cottage"),
    ("码头", "Pier"),
    ("木桥", "Bridge"),
    ("小麦苗", "Wheat seedling"),
    ("栅栏", "Fence"),
    ("花盆", "Flower pot"),
    ("熔炉", "Furnace"),
    ("储物箱", "Chest"),
    ("路灯", "Lantern"),
    ("篝火", "Campfire"),
    ("泥土填海方块", "Soil fill block"),
    ("铜钓竿", "Copper rod"),
    ("铁钓竿", "Iron rod"),
    ("合金钓竿", "Alloy rod"),
    ("大米", "Rice"),
    ("土豆", "Potato"),
    ("胡萝卜", "Carrot"),
    ("玉米", "Corn"),
    ("水稻苗", "Rice seedling"),
    ("土豆苗", "Potato seedling"),
    ("胡萝卜苗", "Carrot seedling"),
    ("玉米苗", "Corn seedling"),
    ("浆果", "Berries"),
    ("生肉", "Raw meat"),
    ("远古珍珠", "Ancient pearl"),
];

pub fn name(id: usize, en: bool) -> &'static str {
    match id {
        LEASH => return ["拴绳", "Lead"][en as usize],
        RANCH_FENCE => return ["畜牧围栏", "Ranch fence"][en as usize],
        CLAY_ORE => return ["粘土矿", "Clay ore"][en as usize],
        RAKE => return ["耙子", "Rake"][en as usize],
        367..=387 => return homestead::name(id, en),
        crate::lighting::TORCH => return if en { "Torch" } else { "火把" },
        crate::lighting::FLOAT => return if en { "Hover lantern" } else { "悬浮灯" },
        428 => return ["水壶", "Canteen"][en as usize],
        422..=427 => return crate::farm::produce::name(id, en),
        388..=419 => return crate::industry::catalog::name(id, en),
        56 => return name(4, en),
        71..=74 => return name(id - 4, en),
        222..=291 => return crate::catalog::name(id, en),
        292 => return ["烤箱", "Oven"][en as usize],
        // 保留旧菜品编号，避免老岛上已做好的菜随扩容变成别的物品。
        78..=101 | 293..=318 | 332..=338 | 366 => return crate::food::name(id, en),
        319..=330 => return FRUIT[id - 319][en as usize],
        331 => return ["冰块", "Ice"][en as usize],
        339..=359 => return ROCK[id - 339][en as usize],
        360..=365 => {
            return [
                ["大刀", "Great blade"],
                ["三叉戟", "Trident"],
                ["镰刀", "Scythe"],
                ["弩", "Crossbow"],
                ["毒牙镰", "Venom Scythe"],
                ["霜晶戟", "Frost Trident"],
            ][id - 360][en as usize];
        }
        102..222 => return crate::fishing::name(id, en),
        _ => (),
    }
    let &(zh, english) = NAMES.get(id).unwrap_or(&("未知物品", "Unknown"));
    if en { english } else { zh }
}
pub fn tier(id: usize) -> usize {
    match id {
        30..=33 => 1,
        34..=36 => 2,
        37..=39 => 3,
        64..=66 => id - 62,
        284 => 5,
        384..=387 => id - 383,
        _ => 0,
    }
}
pub fn slot(id: usize) -> Option<usize> {
    match id {
        242..=249 => Some((id - 242) % 4),
        275..=278 => Some(id - 275),
        40..=51 => Some((id - 40) % 4),
        27..=29 => Some(id - 27 + 4),
        _ => None,
    }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Stack {
    #[serde(default, skip_serializing_if = "crate::gear::Roll::empty")]
    pub roll: crate::gear::Roll,
    /// 跟随单件武器，不随词条提取转移。旧存档与普通堆叠不写入零值。
    #[serde(default, skip_serializing_if = "unreforged")]
    pub reforges: u8,
    pub id: usize,
    pub n: u32,
}
fn unreforged(n: &u8) -> bool {
    *n == 0
}
pub const CANTEEN: usize = 428;
impl Stack {
    // 水壶不参与重铸，复用单件计数位记录已饮次数，旧档零值表示满壶。
    pub fn drinks(self) -> u8 {
        if self.id == CANTEEN && self.n > 0 { 5u8.saturating_sub(self.reforges) } else { 0 }
    }
}
pub type Bag = Vec<Stack>;

/// 配方的“鱼”兼容旧存档的通用鱼和所有新鱼种，不改变背包中的物种与堆叠。
pub(crate) fn matches_cost(item: usize, id: usize) -> bool {
    item == id || id == 3 && (102..222).contains(&item)
}
pub fn count(b: &[Stack], id: usize) -> u32 {
    b.iter()
        .filter(|s| matches_cost(s.id, id))
        .fold(0u32, |n, s| n.saturating_add(s.n))
}

/// 先检查总容量再提交。新工具和可放置物优先占用末尾快捷栏，原料则从前往后放。
pub fn add(b: &mut [Stack], id: usize, n: u32) -> bool {
    insert(b, id, n, true)
}
pub fn put(b: &mut [Stack], s: Stack) -> bool {
    if s.id != CANTEEN && !crate::gear::unique(s.id) {
        return add(b, s.id, s.n);
    }
    if let Some(dst) = b.iter_mut().find(|x| x.n == 0) {
        *dst = s;
        true
    } else {
        false
    }
}
pub const STACK_LIMIT: u32 = 500;
pub(crate) fn stack_limit(id: usize) -> u32 {
    if matches!(id, CANTEEN | LEASH | RAKE) || tier(id) > 0 || crate::gear::unique(id) {
        1
    } else {
        STACK_LIMIT
    }
}

/// 地面提示与实际入包共用容量判断；预览不能消耗装备随机数。
pub fn fits(b: &[Stack], id: usize, n: u32) -> bool {
    if id >= LIMIT || n == 0 {
        return false;
    }
    b.iter().map(space_for(id)).fold(0u32, u32::saturating_add) >= n
}
fn space_for(id: usize) -> impl Fn(&Stack) -> u32 {
    let limit = stack_limit(id);
    move |s: &Stack| {
        if s.n == 0 || s.id == id {
            limit.saturating_sub(s.n)
        } else {
            0
        }
    }
}
fn insert(b: &mut [Stack], id: usize, mut n: u32, random: bool) -> bool {
    if !fits(b, id, n) {
        return false;
    }
    let free = space_for(id);
    let start = if tier(id) > 0
        || matches!(id, LEASH | RANCH_FENCE | RAKE)
        || fill(id)
        || crate::gear::weapon(id)
        || matches!(id,4|52..=62|67..=74|250..=267|271..=273|289..=292|353..=359|371..=383|398|402..=424)
    {
        b.len().saturating_sub(8)
    } else {
        0
    };
    let (rest, first) = b.split_at_mut(start);
    // 已有堆叠优先，避免普通材料在背包与快捷栏之间重复占格。
    for empty in [false, true] {
        for s in first.iter_mut().chain(rest.iter_mut()) {
            if n == 0 {
                return true;
            }
            if (s.n == 0) != empty {
                continue;
            }
            let amount = free(s).min(n);
            if amount > 0 {
                if empty {
                    *s = Stack::default();
                }
                s.id = id;
                // 创造物品栏也能直接生成符石。空词条符石不满足存档校验。
                if id == 274 {
                    let v = if random {
                        macroquad::rand::gen_range(1u8, 46u8)
                    } else {
                        1
                    };
                    s.roll = crate::gear::Roll {
                        grade: (v - 1) % 5,
                        mods: [v, 0, 0],
                    };
                } else if random && crate::gear::equipment(id) {
                    s.roll = crate::gear::roll(id, false);
                }
                s.n += amount;
                n -= amount;
            }
        }
    }
    true
}

pub fn take(b: &mut [Stack], id: usize, mut n: u32) -> bool {
    if id >= LIMIT || count(b, id) < n {
        return false;
    }
    // 先用旧档通用鱼，再按格子顺序取鱼种。专门指定鱼种时绝不扣除其他鱼。
    let passes = if id == 3 { 2 } else { 1 };
    for pass in 0..passes {
        for s in b.iter_mut() {
            if n == 0 {
                return true;
            }
            let accept = if pass == 0 {
                s.id == id
            } else {
                matches_cost(s.id, id)
            };
            if !accept {
                continue;
            }
            let amount = s.n.min(n);
            s.n -= amount;
            n -= amount;
            if s.n == 0 {
                *s = Stack::default()
            }
        }
    }
    n == 0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    pub out: usize,
    pub n: u32,
    pub cost: Vec<(usize, u32)>,
}
impl Recipe {
    /// 预览和制作执行同一笔交易。满包时，消耗完材料空出来的格子也能容纳成品。
    fn result(&self, b: &[Stack], random: bool) -> Option<Bag> {
        let mut next = b.to_vec();
        for &(id, n) in &self.cost {
            if !take(&mut next, id, n) {
                return None;
            }
        }
        insert(&mut next, self.out, self.n, random).then_some(next)
    }
    pub fn can(&self, b: &[Stack]) -> bool {
        self.result(b, false).is_some()
    }
    pub fn make(&self, b: &mut [Stack]) -> bool {
        let Some(next) = self.result(b, true) else {
            return false;
        };
        b.copy_from_slice(&next);
        true
    }
}

/// 0 随身，1 工作台，2 熔炉，3 烹饪总表（由厨房按篝火、烤箱筛选）。
pub fn recipes(station: usize) -> Vec<Recipe> {
    let mut list = Vec::new();
    let mut recipe = |out, cost: &[(usize, u32)]| {
        list.push(Recipe {
            out,
            // 沙子一份与石块一份混合，材料不折损，一次得到两块。
            n: match out {
                6 => 3,
                286 => 2,
                crate::lighting::TORCH => 4,
                _ => 1,
            },
            cost: cost.to_vec(),
        })
    };
    match station {
        0 => {
            recipe(25, &[(7, 3)]);
            recipe(52, &[(5, 4)]);
            recipe(62, &[(0, 3)]);
            recipe(crate::lighting::TORCH, &[(10, 1), (5, 1)]);
            recipe(6, &[(1, 1)]);
        }
        1 => {
            recipe(25, &[(7, 3)]);
            for out in 30..=32 {
                recipe(out, &[(5, 2), (6, 3)])
            }
            recipe(CANTEEN, &[(18, 1)]);
            recipe(33, &[(5, 2), (25, 1)]);
            recipe(26, &[(0, 4), (25, 1)]);
            recipe(
                crate::lighting::FLOAT,
                &[(18, 2), (17, 2), (crate::lighting::TORCH, 1)],
            );
            recipe(59, &[(1, 5), (0, 2)]);
            recipe(9, &[(7, 2), (3, 1)]);
            for (out, wood, stone) in [
                (53, 10, 0),
                (54, 4, 0),
                (55, 3, 0),
                (57, 1, 0),
                (60, 3, 0),
                (61, 2, 1),
            ] {
                if stone == 0 {
                    recipe(out, &[(0, wood)])
                } else {
                    recipe(out, &[(0, wood), (1, stone)])
                }
            }
            recipe(58, &[(1, 1), (2, 1), (7, 1)]);
            recipe(63, &[(285, 1)]);
            recipe(286, &[(2, 1), (1, 1)]);
            recipe(287, &[(1, 1)]);
            // 铁、合金两档都按斧、镐、铲顺序扣锭；石制起步工具不变。
            for (base, bar) in [(34, 19), (37, 24)] {
                for (i, n) in [2, 3, 1].into_iter().enumerate() {
                    recipe(base + i, &[(0, 1), (bar, n)])
                }
            }
            for (base, material) in [(40, 9), (44, 19), (48, 24)] {
                for (i, n) in [1, 3, 2, 1].into_iter().enumerate() {
                    recipe(base + i, &[(material, n), (25, 1)])
                }
            }
            crate::catalog::recipes(&mut recipe);
            for (out, bar) in [(64, 18), (65, 19), (66, 24)] {
                recipe(out, &[(bar, 2), (0, 1), (25, 1)])
            }
            // 追加到末尾，保持工作台原有配方索引不变；烤箱直接消耗铁矿而非铁锭。
            recipe(292, &[(12, 2), (1, 5)]);
            for stone in 339..=345 {
                recipe(stone + 7, &[(stone, 1)]);
                recipe(stone + 14, &[(stone, 1)]);
            }
            recipe(6, &[(1, 1)]);
        }
        2 => {
            for (out, ore) in [(18, 11), (19, 12), (21, 14), (22, 15), (23, 16)] {
                recipe(out, &[(ore, 1), (10, 1)])
            }
            recipe(20, &[(18, 1), (13, 1), (10, 1)]);
            recipe(24, &[(19, 1), (20, 1), (10, 1)]);
        }
        3 => return crate::food::recipes(),
        _ => {}
    }
    homestead::append(&mut list, station);
    list.extend(crate::industry::catalog::recipes(station));
    // 追加而不插入：保持旧工作台配方和联机索引稳定。
    if station <= 1 {
        list.extend([
            Recipe { out: LEASH, n: 1, cost: vec![(25, 2)] },
            Recipe { out: RANCH_FENCE, n: 2, cost: vec![(0, 2), (25, 1)] },
            Recipe { out: RAKE, n: 1, cost: vec![(0, 2), (1, 2)] },
        ]);
    }
    if station == 1 {
        list.push(Recipe { out: 285, n: 1, cost: vec![(CLAY_ORE, 1)] });
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stacks_and_hotbar_are_atomic() {
        let mut bag = vec![Stack::default(); 64];
        assert!(add(&mut bag, 5, 501));
        assert_eq!((bag[0].n, bag[1].n), (500, 1));
        assert!(add(&mut bag, 31, 2) && add(&mut bag, 52, 1));
        assert_eq!(
            &bag[56..59],
            &[
                Stack {
                    id: 31,
                    n: 1,
                    ..Default::default()
                },
                Stack {
                    id: 31,
                    n: 1,
                    ..Default::default()
                },
                Stack {
                    id: 52,
                    n: 1,
                    ..Default::default()
                }
            ]
        );
        let original = bag.clone();
        assert!(!add(&mut bag, 31, 60));
        assert!(!take(&mut bag, 5, 502));
        assert_eq!(bag, original);
        assert!(take(&mut bag, 5, 501));
        assert_eq!(count(&bag, 5), 0);
        assert!(bag[..2].iter().all(|s| *s == Stack::default()));
    }
    #[test]
    fn full_bag_can_reuse_freed_slot() {
        let bench = &recipes(0).into_iter().find(|r| r.out == 52).unwrap();
        let mut b = [Stack {
            id: 5,
            n: 5,
            ..Default::default()
        }];
        assert!(!bench.can(&b) && !bench.make(&mut b));
        assert_eq!(b[0].n, 5);
        b[0].n = 4;
        assert!(bench.can(&b) && bench.make(&mut b));
        assert_eq!(
            b[0],
            Stack {
                id: 52,
                n: 1,
                ..Default::default()
            }
        );
    }
    #[test]
    fn equipment_and_tool_ranges() {
        for id in 0..LIMIT {
            assert_ne!(name(id, true), "Unknown", "id={id}");
            assert_ne!(name(id, false), "未知物品");
            assert_eq!(tier(id) > 0, matches!(id, 30..=39 | 64..=66|284|384..=387));
            assert_eq!(
                slot(id).is_some(),
                matches!(id,27..=29|40..=51|242..=249|275..=278)
            );
        }
        assert_eq!([tier(31), tier(35), tier(38)], [1, 2, 3]);
        assert_eq!(
            [slot(40), slot(47), slot(49), slot(29)],
            [Some(0), Some(3), Some(1), Some(6)]
        );
    }
    #[test]
    fn fish_costs_use_old_fish_then_bag_order_and_never_overdraw() {
        let mut b = [Stack::default(); 6];
        for (id, n) in [(221, 2), (102, 1), (3, 2), (101, 1)] {
            assert!(add(&mut b, id, n));
        }
        assert_eq!(count(&b, 3), 5);
        let before = b;
        assert!(!take(&mut b, 3, 6));
        assert!(!take(&mut b, 102, 2));
        assert_eq!(before, b);
        assert!(take(&mut b, 3, 3));
        assert_eq!((count(&b, 221), count(&b, 102), count(&b, 3)), (1, 1, 2));
        assert!(take(&mut b, 3, 2));
        assert_eq!((count(&b, 3), count(&b, 101)), (0, 1));
    }
    #[test]
    fn rods_and_fields_use_hotbar_but_fish_and_meals_stack_in_bag() {
        let mut b = [Stack::default(); 64];
        assert_eq!([tier(33), tier(64), tier(65), tier(66)], [1, 2, 3, 4]);
        for id in [64, 65, 66, 67, 68, 69, 70] {
            assert!(add(&mut b, id, 2));
            assert_eq!(recipes(1).iter().any(|r| r.out == id), id <= 66);
            assert!(!recipes(0).iter().any(|r| r.out == id));
        }
        assert_eq!(
            b[56],
            Stack {
                id: 64,
                n: 1,
                ..Default::default()
            }
        );
        assert_eq!(b[57], b[56]);
        assert_eq!(
            b[62],
            Stack {
                id: 67,
                n: 2,
                ..Default::default()
            }
        );
        b.fill(Stack::default());
        assert!(add(&mut b, 221, 501) && add(&mut b, 78, 1));
        assert_eq!((b[0].n, b[1].n, b[2].id), (500, 1, 78));
        assert!(!add(&mut b, LIMIT, 1));
    }
    #[test]
    fn bench_costs_match_tool_and_weapon_styles() {
        let bench = recipes(1);
        let check = |out, cost: &[(usize, u32)]| {
            let r = bench.iter().find(|r| r.out == out).unwrap();
            assert_eq!(r.cost, cost, "{}", name(out, false));
            let mut bag = [Stack::default(); 64];
            for &(id, n) in cost {
                assert!(add(&mut bag, id, n));
            }
            assert!(r.can(&bag) && r.make(&mut bag));
            assert_eq!(bag[56].id, out);
            assert_eq!(bag.iter().map(|s| s.n).sum::<u32>(), 1);
        };
        check(53, &[(0, 10)]);
        check(292, &[(12, 2), (1, 5)]);
        for (axe, bar) in [(34, 19), (37, 24)] {
            check(axe, &[(0, 1), (bar, 2)]);
            check(axe + 1, &[(0, 1), (bar, 3)]);
            check(axe + 2, &[(0, 1), (bar, 1)]);
        }
        for (sword, bar) in [(222, 18), (226, 19), (230, 20), (234, 24)] {
            check(sword, &[(bar, 3), (0, 1), (25, 1)]);
            check(sword + 1, &[(bar, 2), (0, 1), (25, 1)]);
            check(sword + 2, &[(bar, 4), (0, 1), (25, 1)]);
            check(sword + 3, &[(bar, 2), (0, 1), (25, 2)]);
        }
    }
    #[test]
    fn fill_recipes_conserve_materials() {
        let bench = recipes(1);
        for (id, cost, n) in [
            (63, vec![(285, 1)], 1),
            (286, vec![(2, 1), (1, 1)], 2),
            (287, vec![(1, 1)], 1),
        ] {
            let recipe = bench.iter().find(|r| r.out == id).unwrap();
            assert_eq!(recipe.cost, cost);
            let mut bag = [Stack::default(); 64];
            for (material, count) in cost {
                assert!(add(&mut bag, material, count));
            }
            assert!(recipe.make(&mut bag));
            assert_eq!(count(&bag, id), n);
            assert_eq!(bag[56].id, id);
            assert!(!recipe.make(&mut bag));
        }
    }
    #[test]
    fn progression_reaches_every_item_without_circular_unlocks() {
        // 从徒手采集出发，反复扩展可获得集合；远岛和矿级按世界模块的限制建模。
        let mut known = [false; LIMIT];
        known[4..=8].fill(true);
        known[67..=70].fill(true);
        known[422..=424].fill(true);
        // 浆果、狩猎和低潮赶海提供非制作类食材。
        known[75..=76].fill(true);
        known[268..=270].fill(true);
        assert_eq!(recipes(3).len(), 58);
        loop {
            let prev = known;
            for seed in 422..=424 {
                if known[seed] && known[384] {
                    known[seed + 3] = true;
                }
            }
            for (tool, item) in [
                (24, 388),
                (24, 389),
                (393, 394),
                (398, 399),
                (398, 402),
                (62, 400),
                (30, 0),
                (31, 1),
                (32, 2),
                (32, 285),
                (33, 3),
            ] {
                known[item] |= known[tool]
            }
            if known[26] {
                known[77] = true;
                known[319..=324].fill(true);
                if known[30] {
                    known[325..=330].fill(true);
                }
                // 掉落限定装备没有合成依赖，单独检查掉落表。
                known[360..=365].fill(true);
                for id in [331, 339, 340, 341, 342, 343, 344, 345, CLAY_ORE] {
                    known[id] |= known[crate::game::minimum_tool(id)];
                }
                // 乘筏抵达村岛后，用收获物换金币即可向屠夫购买。
                if known[4] {
                    known[288..=291].fill(true);
                }
                for (pick, range) in [(31, 10..=12), (35, 13..=15), (38, 16..=17)] {
                    if known[pick] {
                        known[range].fill(true)
                    }
                }
            }
            if known[405] && known[394] {
                known[395..=397].fill(true);
            }
            for (station, enabled) in [
                true,
                known[52],
                known[59],
                known[62] || known[292],
                known[404],
            ]
            .into_iter()
            .enumerate()
            {
                if !enabled {
                    continue;
                }
                for r in recipes(station) {
                    if station == 3 && !known[if crate::food::oven(r.out) { 292 } else { 62 }] {
                        continue;
                    }
                    if r.cost.iter().all(|&(id, _)| known[id]) {
                        let mut b = vec![Stack::default(); 64];
                        for &(id, n) in &r.cost {
                            assert!(add(&mut b, id, n))
                        }
                        assert!(r.can(&b) && r.make(&mut b));
                        assert_eq!(count(&b, r.out), r.n);
                        known[r.out] = true;
                    }
                }
            }
            if prev == known {
                break;
            }
        }
        for (id, ok) in known.into_iter().enumerate() {
            if matches!(id,56|71..=74|27..=29|102..=221|238..=241|271..=278|281..=284) {
                continue;
            }
            assert!(ok, "不可达：{}", name(id, false))
        }
    }
}
