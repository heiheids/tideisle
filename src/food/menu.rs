//! 菜品数据按存档 ID 排序。燃料由炉灶结算，不属于可食用配料。
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Dish {
    names: (&'static str, &'static str),
    cost: &'static [(usize, u32)],
    pub(super) restore: [u8; 3],
    pub(super) effect: Effect,
    pub(super) seconds: u8,
}
const fn dish(
    names: (&'static str, &'static str),
    cost: &'static [(usize, u32)],
    restore: [u8; 3],
    effect: Effect,
    seconds: u8,
) -> Dish {
    Dish {
        names,
        cost,
        restore,
        effect,
        seconds,
    }
}
const FIRST: usize = 78;
// 固定顺序与物品图集对应。三项回复依次为饱食、水分、生命；复杂菜延长时间而不提高倍率。
// 前五种单料菜确保任一存档都能用简单配方获取全部五类增益。
pub(super) const DISHES: [Dish; 58] = [
    dish(("烤鱼", "Grilled fish"), &[(3, 1)], [26, 3, 4], Luck, 60),
    dish(("烤肉串", "Meat skewer"), &[(76, 1)], [30, 0, 5], Power, 60),
    dish(
        ("麦香面包", "Wheat loaf"),
        &[(4, 2)],
        [30, 0, 4],
        Harvest,
        60,
    ),
    dish(
        ("白米饭", "Steamed rice"),
        &[(67, 2)],
        [28, 5, 3],
        Speed,
        60,
    ),
    dish(
        ("烤土豆", "Baked potato"),
        &[(68, 1)],
        [22, 3, 3],
        Defense,
        60,
    ),
    dish(
        ("烤玉米", "Grilled corn"),
        &[(70, 1)],
        [20, 4, 3],
        Harvest,
        60,
    ),
    dish(
        ("胡萝卜汁", "Carrot juice"),
        &[(69, 2)],
        [14, 32, 5],
        Speed,
        75,
    ),
    dish(("浆果汁", "Berry juice"), &[(75, 3)], [15, 42, 4], Luck, 75),
    dish(
        ("浆果酱", "Berry jam"),
        &[(75, 4)],
        [31, 16, 12],
        Defense,
        90,
    ),
    dish(
        ("玉米浓汤", "Corn chowder"),
        &[(70, 1), (68, 1)],
        [34, 26, 7],
        Defense,
        90,
    ),
    dish(
        ("米粥", "Rice porridge"),
        &[(67, 1), (427, 1)],
        [28, 31, 6],
        Harvest,
        90,
    ),
    dish(
        ("土豆泥", "Mashed potato"),
        &[(68, 1), (69, 1)],
        [34, 10, 8],
        Speed,
        90,
    ),
    dish(
        ("鱼汤", "Fish soup"),
        &[(3, 1), (425, 1)],
        [34, 35, 8],
        Luck,
        90,
    ),
    dish(
        ("鱼饭团", "Fish rice ball"),
        &[(3, 1), (67, 1)],
        [40, 9, 7],
        Speed,
        90,
    ),
    dish(
        ("鱼肉派", "Fish pie"),
        &[(3, 1), (4, 2)],
        [48, 5, 10],
        Harvest,
        105,
    ),
    dish(
        ("香煎鱼排", "Seared fillet"),
        &[(3, 1), (68, 1)],
        [41, 7, 9],
        Power,
        90,
    ),
    dish(
        ("肉夹馍", "Meat bun"),
        &[(76, 1), (4, 2)],
        [50, 2, 11],
        Power,
        105,
    ),
    dish(
        ("肉炖土豆", "Meat & potato stew"),
        &[(76, 1), (68, 1)],
        [44, 20, 8],
        Defense,
        90,
    ),
    dish(
        ("胡萝卜炖肉", "Carrot stew"),
        &[(76, 1), (69, 1)],
        [40, 26, 10],
        Power,
        90,
    ),
    dish(
        ("浆果馅饼", "Berry tart"),
        &[(75, 2), (4, 2)],
        [42, 16, 14],
        Luck,
        105,
    ),
    dish(
        ("菜蔬炒饭", "Veggie fried rice"),
        &[(67, 2), (69, 1), (70, 1)],
        [52, 15, 12],
        Harvest,
        120,
    ),
    dish(
        ("海陆烩饭", "Surf & turf rice"),
        &[(3, 1), (76, 1), (67, 1)],
        [64, 18, 15],
        Power,
        120,
    ),
    dish(
        ("彩蔬拼盘", "Garden platter"),
        &[(68, 1), (425, 1), (70, 1)],
        [44, 27, 14],
        Speed,
        120,
    ),
    dish(
        ("丰收大餐", "Harvest feast"),
        &[(76, 1), (67, 2), (70, 1), (75, 2)],
        [78, 32, 20],
        Defense,
        150,
    ),
    // 293–299：两种原料，赶海收获也能制成方便携带的小食。
    dish(
        ("海盐烤鱼", "Salt-crusted fish"),
        &[(3, 1), (270, 1)],
        [41, 4, 14],
        Luck,
        90,
    ),
    dish(
        ("海带饭卷", "Kelp rice rolls"),
        &[(268, 1), (67, 2)],
        [41, 22, 9],
        Speed,
        105,
    ),
    dish(
        ("焗海蚌", "Baked clams"),
        &[(269, 2), (270, 1)],
        [43, 10, 16],
        Defense,
        105,
    ),
    dish(
        ("浆果肉排", "Berry-glazed steak"),
        &[(76, 1), (75, 2)],
        [47, 25, 12],
        Power,
        105,
    ),
    dish(
        ("金穗玉米饼", "Corn flatbread"),
        &[(70, 2), (4, 1)],
        [49, 8, 10],
        Harvest,
        105,
    ),
    dish(
        ("浆果米糕", "Berry rice cake"),
        &[(75, 2), (67, 1)],
        [42, 26, 10],
        Luck,
        105,
    ),
    dish(
        ("海带蚌汤", "Kelp and clam soup"),
        &[(269, 1), (268, 2)],
        [36, 40, 12],
        Defense,
        105,
    ),
    // 300–307：三种原料，海鲜、农作物和肉类可互相搭配。
    dish(
        ("渔家焗饭", "Fisher's rice bake"),
        &[(3, 1), (269, 1), (67, 2)],
        [62, 21, 18],
        Luck,
        120,
    ),
    dish(
        ("海盐肉卷", "Salted meat roll"),
        &[(76, 1), (4, 2), (270, 1)],
        [65, 7, 23],
        Power,
        120,
    ),
    dish(
        ("香烤薯饼", "Crisp potato cake"),
        &[(68, 2), (70, 1), (4, 1)],
        [60, 14, 16],
        Defense,
        120,
    ),
    dish(
        ("彩果布丁", "Berry root pudding"),
        &[(75, 2), (69, 1), (67, 1)],
        [47, 41, 17],
        Speed,
        120,
    ),
    dish(
        ("鲜蚌浓汤", "Clam chowder"),
        &[(269, 2), (68, 1), (70, 1)],
        [52, 36, 20],
        Harvest,
        120,
    ),
    dish(
        ("双鲜鱼卷", "Kelp fish roll"),
        &[(3, 1), (268, 1), (69, 1)],
        [49, 32, 16],
        Luck,
        120,
    ),
    dish(
        ("玉米肉丸", "Corn meatballs"),
        &[(76, 1), (70, 2), (69, 1)],
        [61, 24, 17],
        Power,
        120,
    ),
    dish(
        ("海岛麦粥", "Island wheat porridge"),
        &[(4, 1), (67, 1), (75, 2)],
        [53, 42, 14],
        Harvest,
        120,
    ),
    // 308–314：四种原料的主菜。
    dish(
        ("潮汐鱼派", "Tide pie"),
        &[(3, 2), (268, 1), (4, 2), (270, 1)],
        [75, 27, 27],
        Luck,
        150,
    ),
    dish(
        ("田园肉饼", "Garden meat pie"),
        &[(76, 1), (4, 2), (69, 1), (68, 1)],
        [74, 23, 24],
        Defense,
        150,
    ),
    dish(
        ("双谷果酥", "Two-grain berry crisp"),
        &[(75, 3), (4, 1), (67, 1), (70, 1)],
        [67, 48, 22],
        Speed,
        150,
    ),
    dish(
        ("海湾焗薯", "Bay potato bake"),
        &[(68, 2), (269, 1), (268, 1), (270, 1)],
        [69, 32, 26],
        Harvest,
        150,
    ),
    dish(
        ("珊瑚烤串", "Coral skewers"),
        &[(76, 2), (3, 1), (69, 1), (75, 1)],
        [78, 28, 26],
        Power,
        150,
    ),
    dish(
        ("丰渔杂烩", "Fisher's medley"),
        &[(269, 2), (3, 1), (70, 1), (69, 1)],
        [70, 42, 23],
        Luck,
        150,
    ),
    dish(
        ("菜园米饼", "Garden rice patties"),
        &[(67, 2), (427, 1), (70, 1), (69, 1)],
        [73, 28, 22],
        Harvest,
        150,
    ),
    // 315–318：五种原料的压轴料理，最后一道共八份，刚好五分钟。
    dish(
        ("山野烤肉宴", "Highland roast"),
        &[(76, 2), (68, 1), (69, 1), (70, 1), (270, 1)],
        [89, 32, 37],
        Power,
        150,
    ),
    dish(
        ("海风千层派", "Sea breeze pie"),
        &[(3, 2), (269, 1), (4, 2), (268, 1), (270, 1)],
        [91, 43, 36],
        Defense,
        150,
    ),
    dish(
        ("金秋果园糕", "Orchard cake"),
        &[(75, 3), (67, 1), (4, 1), (69, 1), (70, 1)],
        [84, 66, 30],
        Speed,
        150,
    ),
    dish(
        ("潮生满席", "Tide Isle banquet"),
        &[(3, 2), (76, 2), (269, 1), (67, 2), (268, 1)],
        [100, 55, 42],
        Luck,
        150,
    ),
    // 水果甜品：冰作为出炉后的配料，与其他材料一起预留。
    dish(
        ("炭烤苹果", "Ember apple"),
        &[(319, 1)],
        [21, 10, 6],
        Harvest,
        60,
    ),
    dish(
        ("暖心炖梨", "Warm pear"),
        &[(320, 1)],
        [16, 20, 7],
        Defense,
        60,
    ),
    dish(
        ("焦香香蕉", "Caramel banana"),
        &[(321, 1)],
        [27, 6, 5],
        Power,
        60,
    ),
    dish(
        ("椰香糯米饭", "Coconut rice"),
        &[(322, 2), (67, 1)],
        [43, 23, 8],
        Harvest,
        80,
    ),
    dish(
        ("橘汁烤鱼", "Citrus roast fish"),
        &[(3, 2), (323, 1)],
        [40, 19, 11],
        Luck,
        85,
    ),
    dish(
        ("火龙果冻", "Pitaya jelly"),
        &[(324, 2), (331, 1)],
        [26, 32, 13],
        Defense,
        90,
    ),
    dish(
        ("椰橘冰饮", "Iced coco citrus"),
        &[(322, 2), (323, 1), (331, 1)],
        [26, 59, 16],
        Speed,
        110,
    ),
    dish(
        ("彩虹果冰盏", "Rainbow fruit ice"),
        &[(324, 2), (319, 1), (320, 1), (321, 1), (331, 1)],
        [66, 81, 33],
        Luck,
        150,
    ),
];

// 旧档的鱼类、果树等已占用间隔 ID。用同一张表维护菜谱与物品的双向映射。
const ORIGINAL: usize = 24;
const FRUIT_DISHES: [usize; 8] = [332, 333, 334, 335, 336, 337, 338, 366];
fn output(i: usize) -> usize {
    match i {
        0..ORIGINAL => FIRST + i,
        ORIGINAL..50 => 293 + i - ORIGINAL,
        _ => FRUIT_DISHES[i - 50],
    }
}
pub(super) fn index(id: usize) -> Option<usize> {
    match id {
        78..=101 => Some(id - FIRST),
        293..=318 => Some(ORIGINAL + id - 293),
        _ => FRUIT_DISHES
            .iter()
            .position(|&item| item == id)
            .map(|i| 50 + i),
    }
}
pub fn recipes() -> Vec<Recipe> {
    DISHES
        .iter()
        .enumerate()
        .map(|(i, d)| Recipe {
            out: output(i),
            n: 1,
            cost: d.cost.to_vec(),
        })
        .collect()
}
pub(super) fn uses(ingredient: usize, en: bool) -> String {
    DISHES
        .iter()
        .filter(|dish| dish.cost.iter().any(|&(id, _)| id == ingredient))
        .map(|dish| if en { dish.names.1 } else { dish.names.0 })
        .collect::<Vec<_>>()
        .join(if en { ", " } else { "、" })
}
pub fn name(id: usize, en: bool) -> &'static str {
    let Some(i) = index(id) else {
        return if en { "Unknown" } else { "未知菜品" };
    };
    let names = DISHES[i].names;
    if en { names.1 } else { names.0 }
}
/// 以份数最多的原料决定碎影色调；并列时保留配方中的第一种。
pub fn dominant(id: usize) -> usize {
    index(id)
        .and_then(|i| DISHES[i].cost.iter().rev().max_by_key(|x| x.1))
        .map_or(id, |x| x.0)
}
pub fn oven(id: usize) -> bool {
    index(id).is_some_and(|i| DISHES[i].cost.len() > 1)
}
/// 种类决定基础耗时、概率和稀有持续时间，额外份数增加烹饪耗时。
pub(super) fn complexity(id: usize) -> Option<usize> {
    Some(DISHES[index(id)?].cost.len() - 1)
}
pub fn seconds(id: usize) -> f32 {
    let Some(i) = index(id) else { return 0. };
    let cost = DISHES[i].cost;
    let extra = cost.iter().map(|&(_, n)| n - 1).sum::<u32>();
    let (base, step) = [(8, 3), (24, 6), (58, 18), (120, 20), (180, 40)][cost.len() - 1];
    (base + step * extra).min(300) as f32
}
/// SplitMix64 局部洗牌：无放回地挑 5~10 道，并从其余四种效果中抽一种，保证不抽回原效果。
/// 只消费固定顺序的整数随机数，同一存档在不同平台也有同一本菜单。
pub(super) fn flavor(index: usize, seed: u64) -> Effect {
    let base = DISHES[index].effect;
    // 新菜使用各自的固定主效果；旧岛维持原 24 道菜的洗牌顺序。
    if !(5..ORIGINAL).contains(&index) {
        return base;
    }
    let mut state = seed ^ 0x4578_bab9_7778_1523;
    let mut roll = |bound: usize| {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut v = state;
        v = (v ^ (v >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        v = (v ^ (v >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((v ^ (v >> 31)) % bound as u64) as usize
    };
    let mut pool: [usize; ORIGINAL - 5] = std::array::from_fn(|i| i + 5);
    for i in 0..5 + roll(6) {
        let j = i + roll(pool.len() - i);
        pool.swap(i, j);
        let shift = 1 + roll(EFFECTS.len() - 1);
        if pool[i] == index {
            return EFFECTS[(base as usize + shift) % EFFECTS.len()];
        }
    }
    base
}
