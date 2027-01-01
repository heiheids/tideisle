//! 编号与图集共用。获取途径优先从真实配方读取，避免两套消耗数据。
use crate::{
    gear,
    items::{self, Stack},
    save::Island,
};
const EXTRA: [[&str; 2]; 70] = [
    ["铜剑", "Copper sword"],
    ["铜长矛", "Copper spear"],
    ["铜重锤", "Copper maul"],
    ["铜弓", "Copper bow"],
    ["铁剑", "Iron sword"],
    ["铁长矛", "Iron spear"],
    ["铁重锤", "Iron maul"],
    ["铁弓", "Iron bow"],
    ["青铜剑", "Bronze sword"],
    ["青铜长矛", "Bronze spear"],
    ["青铜重锤", "Bronze maul"],
    ["青铜弓", "Bronze bow"],
    ["合金剑", "Alloy sword"],
    ["合金长矛", "Alloy spear"],
    ["合金重锤", "Alloy maul"],
    ["合金弓", "Alloy bow"],
    ["星陨剑", "Astral sword"],
    ["星陨长矛", "Astral spear"],
    ["星陨重锤", "Astral maul"],
    ["星陨弓", "Astral bow"],
    ["铜盔", "Copper helm"],
    ["铜甲", "Copper vest"],
    ["铜护腿", "Copper greaves"],
    ["铜靴", "Copper boots"],
    ["钛盔", "Titanium helm"],
    ["钛甲", "Titanium vest"],
    ["钛护腿", "Titanium greaves"],
    ["钛靴", "Titanium boots"],
    ["木地板", "Wood tile"],
    ["石地板", "Stone tile"],
    ["铜地板", "Copper tile"],
    ["铁地板", "Iron tile"],
    ["青铜地板", "Bronze tile"],
    ["合金地板", "Alloy tile"],
    ["铁栅栏", "Iron fence"],
    ["石栅栏", "Stone fence"],
    ["木围墙", "Wood wall"],
    ["石围墙", "Stone wall"],
    ["铁围墙", "Iron wall"],
    ["木门", "Wood gate"],
    ["铁门", "Iron gate"],
    ["合金门", "Alloy gate"],
    ["落地火炬", "Standing torch"],
    ["铜灯笼", "Copper lamp"],
    ["水晶灯", "Crystal light"],
    ["星辉灯", "Star lamp"],
    ["海带", "Kelp"],
    ["海蚌", "Clam"],
    ["海盐", "Sea salt"],
    ["微光贝", "Glow shell"],
    ["月华贝", "Moon shell"],
    ["极光螺", "Aurora conch"],
    ["词条符石", "Rune"],
    ["星陨盔", "Astral helm"],
    ["星陨甲", "Astral vest"],
    ["星陨护腿", "Astral greaves"],
    ["星陨靴", "Astral boots"],
    ["潮汐传送石", "Tide waystone"],
    ["潮泪宝石", "Tide gem"],
    ["金穗面包", "Sun loaf"],
    ["晶露", "Crystal tonic"],
    ["赤焰药剂", "Flame elixir"],
    ["星潮钓竿", "Starlure rod"],
    ["泥土", "Soil"],
    ["沙砾填海方块", "Gravel fill block"],
    ["石头填海方块", "Stone fill block"],
    ["皮毛", "Pelt"],
    ["霜绒兔笼", "Caged rime hare"],
    ["樱羽鸟笼", "Caged bloom bird"],
    ["雪原鹿笼", "Caged snow stag"],
];

pub fn name(id: usize, en: bool) -> &'static str {
    EXTRA[id - 222][en as usize]
}
pub fn recipes(make: &mut impl FnMut(usize, &[(usize, u32)])) {
    for (i, id) in [18, 19, 20, 24].into_iter().enumerate() {
        for j in 0..4 {
            make(
                222 + i * 4 + j,
                &[
                    (id, [3, 2, 4, 2][j]),
                    (0, 1),
                    (25, if j == 3 { 2 } else { 1 }),
                ],
            );
        }
    }
    for (base, id) in [(242, 18), (246, 23)] {
        for j in 0..4 {
            make(base + j, &[(id, [1, 3, 2, 1][j]), (25, 1)]);
        }
    }
    for (i, id) in [0, 1, 18, 19, 20, 24, 19, 1, 0, 1, 19, 0, 19, 24]
        .into_iter()
        .enumerate()
    {
        make(250 + i, &[(id, if i < 8 { 1 } else { 2 })]);
    }
    make(280, &[(17, 1), (21, 1)]);
    make(279, &[(280, 1), (19, 2), (18, 1)]);
    make(264, &[(0, 1), (crate::lighting::TORCH, 1)]);
    make(265, &[(18, 1), (10, 1)]);
    make(266, &[(17, 1), (21, 1)]);
    make(267, &[(22, 1), (77, 1)]);
}
fn source(id: usize, en: bool) -> String {
    use crate::industry::catalog as ind;
    let e = en as usize;
    // 拆分、重组不能作为首次来源，否则泥土与地板会互相指向。
    match id {
        285 => {
            return [
                "持铲右键挖内陆得 1 份，Shift＋右键得 4 份",
                "Shovel inland: RMB for 1, Shift+RMB for 4",
            ][e]
                .into();
        }
        367 => {
            return [
                "铲子左键挖集水坑或拆分泥土块 · 填平后次日长草",
                "LMB with shovel or split a soil block",
            ][e]
                .into();
        }
        // 第一台机床的轴承不能依赖机床自身。
        ind::BEARING => {
            return [
                "铁匠：10 合金锭，30%，连败 4 次下次必成；机床：1 锭制 2 个",
                "Smith: 10 alloy, 30%, guaranteed after 4 misses. Lathe: 1 alloy → 2",
            ][e]
                .into();
        }
        _ => {}
    }
    let stations = if matches!(id, 286 | 371..=383) {
        [1, 0, 2, 3, 4]
    } else {
        [0, 1, 2, 3, 4]
    };
    for station in stations {
        if let Some(r) = items::recipes(station).iter().find(|r| r.out == id) {
            let at = if station == 3 && crate::food::oven(id) {
                ["烤箱", "Oven"][e]
            } else {
                [
                    ["随身", "Bag"],
                    ["工作台", "Bench"],
                    ["熔炉", "Furnace"],
                    ["篝火", "Campfire"],
                    ["机床", "Lathe"],
                ][station][e]
            };
            let inputs = r
                .cost
                .iter()
                .map(|&(i, n)| format!("{}×{}", items::name(i, en), n))
                .collect::<Vec<_>>()
                .join(" + ");
            return if station == 3 {
                format!("{at} · {} s · {inputs}", crate::food::seconds(id))
            } else if r.n > 1 {
                format!("{at} · {inputs} → ×{}", r.n)
            } else {
                format!("{at} · {inputs}")
            };
        }
    }
    (match id {
        319..=324 => ["右键采摘成熟果树", "Right-click a ripe fruit tree"],
        325..=330 => ["砍伐对应果树", "Chop a matching fruit tree"],
        331 => ["用镐开采冰山", "Mine icebergs with a pick"],
        339..=345 => ["开采群岛岩层", "Mine island outcrops"],
        360..=363 => ["怪物掉落 · 铁匠重铸", "Monster drop · reforge at smith"],
        364 => ["蛇岛首领掉落", "Serpent island boss"],
        365 => ["冰人首领掉落", "Ice giant boss"],
        0 | 8 => ["用斧头砍树", "Chop trees"],
        1 => [
            "用镐开采普通岩石，出生岛及多数外岛都有",
            "Mine rocks on the home island and most other islands",
        ],
        2 => ["铲挖沙堆或沙滩，右键挖 1 份，Shift＋右键挖 4 份", "Shovel sand heaps or beaches: RMB for 1, Shift+RMB for 4"],
        ind::SHAFT => [
            "铁匠：合金锭×30，成功率 30%",
            "Smith: 30 alloy bars, 30% chance",
        ],
        ind::OIL => [
            "空桶右键油井，或用液体泵",
            "RMB a well with an empty drum or use a pump",
        ],
        ind::FUEL | ind::LUBE | ind::ASPHALT => [
            "石油蒸馏器加工满油桶",
            "Process a full drum in the oil still",
        ],
        ind::LATEX | ind::RUBBER_TREE => [
            "持割胶刀右键成熟橡胶树",
            "RMB a mature rubber tree with a tapping knife",
        ],
        ind::CHARCOAL => [
            "篝火烧木材（另添柴）或用炭窑",
            "Char wood at a campfire (add fuel) or kiln",
        ],
        3 => ["持竿在水边垂钓", "Fish with a rod"],
        422..=424 => ["采野草或收获对应植株", "Gather grass or harvest this crop"],
        425..=427 => [
            "种下对应种子，成熟后采收",
            "Plant its seeds and harvest when ripe",
        ],
        4 | 67..=70 => [
            "采集野草随机获得，或收获成熟作物",
            "Gather wild grass for a random crop or harvest fields",
        ],
        56 | 71..=74 => [
            "旧版种苗 · 现采野草获得作物",
            "Legacy seedling · gather wild grass for crops",
        ],
        5 => ["右键摇树三次或砍树", "Shake three times or chop a tree"],
        6..=7 | 75 => [
            "靠近地面资源或浆果丛拾取",
            "Gather loose materials or berries",
        ],
        10 => ["煤矿 · 需要镐 Lv.1 · 每次 5–10 份", "Coal vein · Lv.1 pick · 5–10 per harvest"],
        11..=17 => {
            return format!(
                "{} Lv.{}",
                ["矿脉 · 需要镐", "Ore vein · pick"][e],
                crate::world::required(id)
            );
        }
        27..=29 => ["高等级敌人掉落", "High-level enemy drop"],
        76 | 288 => ["狩猎或向屠夫购买", "Hunt or buy from a butcher"],
        289..=291 => ["村庄屠夫出售", "Village butcher"],
        77 => ["探索短暂出现的宝藏岛", "Temporary treasure islands"],
        102..=221 => return crate::fishing::hint(id, en),
        238..=241 | 275..=278 => ["强力精英或首领掉落", "Powerful elite or boss drop"],
        268..=273 => ["低潮时到湿沙滩赶海", "Forage the beach at low tide"],
        crate::items::CLAY_ORE => [
            "用石镐以上开采，或让采矿采石机连续采掘",
            "Mine with a stone pick or better, or let a quarry drill extract it",
        ],
        281 => ["农民集市特供", "Farmer special"],
        282 => ["矿工集市特供", "Miner special"],
        283 => ["铁匠集市特供", "Smith special"],
        284 => ["仅渔夫偶尔出售", "Rarely sold by fishers only"],
        274 => ["在熔炉提取装备词条", "Extract from gear at a furnace"],
        _ => unreachable!("missing source {id}"),
    })[e]
        .into()
}
pub fn describe(s: Stack, d: &Island) -> (String, String) {
    let (title, usage) = describe_item(s, d);
    let localize = |s: String| match crate::ui::guide_text(&s) {
        std::borrow::Cow::Borrowed(_) => s,
        std::borrow::Cow::Owned(text) => text,
    };
    (localize(title), localize(usage))
}

fn describe_item(s: Stack, d: &Island) -> (String, String) {
    let id = s.id;
    let e = d.en as usize;
    let from = source(id, d.en);
    let label = items::name(id, d.en);
    let mut title = format!("{label}   ·   {from}");
    if (422..=424).contains(&id) {
        let desc = [
            [
                "翻耕后播种 · 75 秒成熟 · 番茄和种子各 2～4",
                "Till and sow · 75 s · 2–4 tomatoes and 2–4 seeds",
            ],
            [
                "翻耕后播种 · 105 秒成熟 · 西瓜 1 个、种子 2～3",
                "Till and sow · 105 s · 1 watermelon and 2–3 seeds",
            ],
            [
                "翻耕后播种 · 120 秒成熟 · 南瓜 1 个、种子 2～3",
                "Till and sow · 120 s · 1 pumpkin and 2–3 seeds",
            ],
        ];
        return (title, desc[id - 422][e].to_owned());
    }
    let mut edible = crate::food::hint(id, d.id, d.en);
    // 普通作物本身就是种源；先处理，避免食用提示提前返回而隐藏播种操作。
    if matches!(id, 4 | 67..=70 | 56 | 71..=74) {
        let crop = match id {
            56 => 4,
            71..=74 => id - 4,
            _ => id,
        };
        let plant = [
            "锄地后左键播种，收获 2～4 份",
            "Till, then LMB to sow · yields 2–4",
        ][e];
        if crop != id {
            return (title, format!("{} · {plant}", items::name(crop, d.en)));
        }
        if !edible.is_empty() {
            edible.push_str(" · ");
        }
        edible.push_str(plant);
    }
    if id == 75 {
        edible.push_str(
            [
                " · Alt＋右键种植，长按右键吃",
                " · Alt+RMB plant, hold RMB to eat",
            ][e],
        );
    }
    if id == 269 {
        edible.push_str(
            [
                " · 渔夫轮收，其他村民可收礼",
                " · Sell on demand or gift to non-fishers",
            ][e],
        );
    }
    if matches!(id, 271..=273) {
        title.push_str(
            [
                " · 渔夫轮收，其他村民每三天收一枚",
                " · Rotating catch or gift every 3 days",
            ][e],
        );
    }
    if !edible.is_empty() {
        return (title, edible);
    }
    use crate::industry::catalog as ind;
    let info = match id {
        crate::items::LEASH if crate::ui::touch_hints() => [
            "选中后轻点小动物牵住，长按同一只动物松开；可牵它穿过畜牧围栏",
            "Select, tap a small animal to lead it, hold that animal to release; can lead through ranch fences",
        ],
        crate::items::LEASH => [
            "选中后左键点小动物牵住，右键松开；可牵它穿过畜牧围栏",
            "Select, left-click a small animal to lead it, right-click to release; can lead through ranch fences",
        ],
        crate::items::RANCH_FENCE => [
            "玩家可穿行；圈住动物，拴着的动物可带入，松开后不会自行走出",
            "Players walk through freely. Encloses animals; lead one inside, and it stays after release",
        ],
        crate::items::CLAY_ORE => [
            "工作台或自动合成机：1 份粘土矿制成 1 份泥土",
            "Workbench or assembler: 1 clay ore makes 1 soil",
        ],
        crate::items::RAKE if crate::ui::touch_hints() => [
            "长按没有作物的耕地，恢复成翻耕前的泥地",
            "Hold empty tilled soil to restore it to untilled ground",
        ],
        crate::items::RAKE => [
            "右键没有作物的耕地，恢复成翻耕前的泥地",
            "Right-click empty tilled soil to restore it to untilled ground",
        ],
        ind::BEARING => [
            "机床和机械部件 · 铁匠失败也扣料",
            "For lathes and machines · failed smith attempts cost materials",
        ],
        ind::SHAFT => [
            "工作台装配机床 · 铁匠失败也扣料",
            "Build a lathe at the bench · smith charges even on failure",
        ],
        ind::GEAR => [
            "装配发电机、液体泵等设备",
            "Build generators, pumps and machines",
        ],
        ind::DRILL => ["装配采矿采石机", "Build a quarry drill"],
        ind::BLADE => [
            "装配伐木机和食品加工机",
            "Build logging arms and food processors",
        ],
        ind::BARREL => [
            "右键油井或放入液体泵，每井每天限 3 桶",
            "RMB a well or load a pump · 3 drums per well per day",
        ],
        ind::OIL => [
            "蒸馏得燃油×8、机油×12、沥青×3，返还空桶",
            "Distill into 8 fuel, 12 machine oil, 3 asphalt and an empty drum",
        ],
        ind::FUEL => ["50L · 发电 600 秒", "50L · 600 s of power"],
        ind::LUBE => [
            "5L · 耗油机械设备每桶润滑 600 秒；自动化农田与储存机免机油",
            "5L · 600 s on oil-burning machinery; automated farms and storage need no oil",
        ],
        ind::ASPHALT => [
            "配合沙砾填海方块铺路",
            "Mix with gravel fill to craft roads",
        ],
        ind::TAP => [
            "右键成熟橡胶树，获得橡胶乳×2、树苗×1",
            "RMB a mature rubber tree for 2 latex and 1 sapling",
        ],
        ind::LATEX | ind::CHARCOAL => [
            "工作台：橡胶乳×2＋木炭×1 → 橡胶×2",
            "Bench: 2 latex + 1 charcoal → 2 rubber",
        ],
        ind::RUBBER => ["制作传送带、电缆和液体泵", "Make belts, cables and pumps"],
        ind::RUBBER_TREE => [
            "Alt＋右键种植，成熟后用割胶刀采胶",
            "Alt+RMB to plant · tap once mature",
        ],
        ind::ROAD => ["铺设道路，加快通行", "Pave a road for faster travel"],
        ind::LATHE => [
            "右键手动加工零件和设备，无需电力或机油",
            "RMB to make parts and machines without power or oil",
        ],
        ind::STILL => [
            "放入满油桶，产燃油、机油和沥青并返桶",
            "Refine full drums into fuel, oil and asphalt · drums returned",
        ],
        ind::KILN => [
            "木材×4 → 木炭×6，无需供电",
            "4 wood → 6 charcoal · no power needed",
        ],
        ind::BELT => ["沿箭头方向输送物品", "Move items in the arrow direction"],
        ind::MINER => [
            "选择矿物，开采周围 4 大格内的矿脉",
            "Select a resource to drill within 4 large tiles",
        ],
        ind::PUMP => [
            "靠近油井放置，投入空油桶自动取油",
            "Place near a well and supply empty drums",
        ],
        ind::LOGGER => [
            "紧邻传送带或储存机出料，投入树苗扩种",
            "Connect a belt or storage unit · add saplings to expand",
        ],
        ind::GENERATOR => [
            "投入燃油和机油，紧邻电缆供电",
            "Supply fuel and machine oil · connect adjacent cables",
        ],
        ind::SMELTER => [
            "通电冶炼金属锭，无需煤",
            "Smelt bars with power instead of coal",
        ],
        ind::PIPE => [
            "输送满油桶、燃油和机油",
            "Route full drums, fuel and machine oil",
        ],
        ind::CABLE => [
            "可铺在建筑与机器下方 · 空手 Shift＋左键回收电缆",
            "Runs under machines and buildings · Shift+LMB empty-handed to recover",
        ],
        ind::CONTAINER => [
            "储存物品，配合储存机自动存取",
            "Store items · attach a storage unit for automation",
        ],
        ind::STORAGE => [
            "背接集装箱，前接设备或带子 · 通电即可，点背包物品过滤",
            "Back to container, front to device · Power only, select a bag item to filter",
        ],
        ind::ASSEMBLER => [
            "选择配方，自动合成零件和设施",
            "Select a recipe to assemble parts and structures",
        ],
        ind::PROCESSOR => [
            "选择菜谱，投入食材自动加工",
            "Select a dish and supply ingredients",
        ],
        crate::lighting::TORCH => [
            "小格照明 · Shift＋左键回收",
            "Small-grid light · Shift+LMB to reclaim",
        ],
        crate::lighting::FLOAT => [
            "左键拖动 · Shift＋左键回收",
            "Drag with LMB · Shift+LMB to reclaim",
        ],
        ind::FARM => [
            "左键分格播种 · 接电后收成送至邻接传送带",
            "LMB to sow · power to harvest onto a belt",
        ],
        325..=330 => [
            "Alt＋右键种植 · 2～3 天结果，每次 2～6 个",
            "Plant with Alt+RMB · 2–6 fruit every 2–3 days",
        ],
        339..=345 => ["可制成填海方块或地板", "Craft fill blocks or floors"],
        0 => ["建造木屋、地板和木筏", "Build floors, cottages and rafts"],
        crate::items::CANTEEN if crate::ui::touch_hints() => ["长按淡水装满，点「进食」喝水，可喝五次", "Hold fresh water to fill. Tap Eat to drink (5 uses)"],
        crate::items::CANTEEN => ["右键淡水装满，对准角色按住右键喝水，可喝五次", "RMB on fresh water to fill. Hold RMB on yourself to drink (5 uses)"],
        1 => ["石墙、熔炉与填海材料", "Walls, furnaces and reclamation"],
        2 => [
            "Alt＋右键回填一小格，加泥土制沙土，加石块制沙砾",
            "Alt+RMB to refill one cell; mix with soil or stone for fill",
        ],
        3 | 102..=221 => [
            "篝火烤鱼可提升幸运，也可加工皮革",
            "Grill for luck or process into leather",
        ],
        76 => [
            "带到篝火烹饪，回复饱食并获得增益",
            "Cook for food and a temporary buff",
        ],
        5 => [
            "4 根制作工作台，也能制作石工具",
            "Four make a bench. Used for stone tools",
        ],
        6 => ["每件石工具需要 3 颗", "Three per stone tool"],
        7 => [
            "3 草搓 1 绳 · 随身或工作台",
            "Three make one rope in bag or bench",
        ],
        8 => [
            "种在空地，110 秒后长成树",
            "Plant on soil · matures in 110 s",
        ],
        9 => ["制作基础轻甲", "Basic armor material"],
        288 => ["可卖给村庄屠夫", "Sell to a village butcher"],
        289..=291 => [
            "手持后 Alt＋右键点击陆地放生，动物会自由离开",
            "Alt+RMB on land to release. Animals may roam away.",
        ],
        10 => ["冶炼燃料，也能制作火把", "Smelting fuel and torches"],
        11..=16 => ["在熔炉加工金属锭", "Smelt into metal bars"],
        17 => ["制作水晶灯", "Craft crystal lights"],
        18..=24 => [
            "加工装备、建材或灯具",
            "Metal for gear, buildings or lighting",
        ],
        25 => ["用于木筏、钓竿与装备", "Rafts, rods and gear"],
        26 => ["随身携带自动渡海，也可对海面放置登筏", "Carry to sail, or place on sea to board"],
        27 => ["移动速度 +18%", "Speed +18%"],
        28 => [
            "采集产量 +1，饥饿消耗降低约 11%",
            "Gather yield +1, hunger drain -11%",
        ],
        29 => ["稀有鱼权重 +25%", "Rare fish weight +25%"],
        30 | 34 | 37 => [
            "点击树木砍伐，等级越高越快",
            "Chop trees · higher tiers are faster",
        ],
        31 | 35 | 38 => {
            return (
                title,
                format!("{} Lv.{}", ["开采矿石和岩石", "Mining"][e], items::tier(id)),
            );
        }
        32 | 36 | 39 => [
            "左键挖集水坑，右键挖小坑或回收地板、填海块，Shift＋右键挖大坑",
            "LMB basin · RMB small pit or lift floor/fill · Shift+RMB large pit",
        ],
        33 | 64..=66 => {
            return (
                title,
                format!(
                    "{} {} px",
                    ["点击水面抛竿 · 距离", "Cast on water · range"][e],
                    [180, 230, 290, 360][items::tier(id) - 1]
                ),
            );
        }
        40..=51 | 242..=249 | 275..=278 => ["护甲", "Armor"],
        284 => [
            "极品 · 430 px · 稀有鱼权重 ×1.6 · 控线能力增强 · 等待缩短 35%",
            "Legend · 430 px · rare weight ×1.6 · easier reeling · 35% faster bites",
        ],
        279 => [
            "放置两座后，靠近并右键传送石选择目的地",
            "Place two and right-click nearby to travel",
        ],
        280 => [
            "制作传送石，也可从精英身上获得",
            "Build waystones · also dropped by elites",
        ],
        52 => ["放置后右键制作工具与建筑", "Place and right-click to craft"],
        53 => [
            "右键木屋，确认后睡到清晨",
            "Right-click to sleep until dawn",
        ],
        292 => [
            "木材燃烧 300 秒 · 6 格共 20 份 · 向厨师学菜",
            "300 s per log · 6 slots / 20 meals · Learn from chefs",
        ],
        54 | 55 => [
            "铺在浅水或已有桥面旁，可步行",
            "Walkable platform near shore or bridge",
        ],
        384..=387 => {
            let n = [1, 3, 5, 9][id - 384];
            return (
                title,
                if d.en {
                    format!("RMB to till up to {n} soil tiles")
                } else {
                    format!("右键翻耕空闲泥土，最多 {n} 小格")
                },
            );
        }
        57 | 256..=260 => ["阻挡通行，保护营地", "Blocks passage to defend camp"],
        58 => ["装饰营地", "Camp decoration"],
        59 => ["冶炼矿石，提取和镶嵌词条", "Smelt ores and transfer runes"],
        60 => ["本岛角色共用的 100 格仓储", "100 shared slots"],
        61 | 62 | 264..=267 | 271..=273 => {
            return (
                title,
                format!(
                    "{} {} px   {}",
                    ["照明与阻止刷怪", "Light and spawn protection"][e],
                    crate::settlement::radius(id),
                    if id == 273 {
                        ["夜间缓慢回血", "Slow night healing"][e]
                    } else if id == 272 {
                        ["夜间减缓口渴", "Slows thirst at night"][e]
                    } else if id == 62 {
                        ["右键烹饪或烧炭", "RMB to cook or make charcoal"][e]
                    } else {
                        ""
                    }
                ),
            );
        }
        285 => [
            "Alt＋右键回填一小格，也可制填海方块、沙土或炭窑",
            "Alt+RMB to refill one cell; craft fill, sandy soil or a kiln",
        ],
        63 | 286 | 368 => [
            "填一大格或随身拆成 4 小堆，铲子右键回收",
            "Fill one large tile or split into 4 piles · RMB shovel to lift",
        ],
        367 | 369 | 370 => [
            "填一小格，4 堆随身合并，铲子右键回收",
            "Fill one small tile or combine 4 piles · RMB shovel to lift",
        ],
        287 | 346..=352 => [
            "填一大格，可铺 4 小格地板，铲子右键回收",
            "Fill one large tile for 4 floors · RMB shovel to lift",
        ],
        77 => ["制作星辉灯", "Craft star lamps"],
        222..=241 | 360..=365 => [
            "瞄准并按住左键，移动中可连攻",
            "Aim and hold LMB while moving",
        ],
        250..=255 | 353..=359 => [
            "铺一小格，4 块随身合成大地板，铲子右键回收",
            "Cover one tile or join 4 into a large floor · RMB shovel to lift",
        ],
        371..=383 => [
            "铺一大格，随身拆为 4 块小地板，铲子右键回收",
            "Cover 2×2 or split into 4 tiles · RMB shovel to lift",
        ],
        261..=263 => ["右键开关，关闭时阻挡通行", "Right-click to toggle passage"],
        274 => return (title, gear::label(s.roll.mods[0], d.en)),
        _ => ["可在篝火加工", "Process at a campfire"],
    }[e];
    if !gear::equipment(id) {
        return (title, info.into());
    }
    // 配方/图鉴只给编号，补上数量避免按徒手或空护甲计算。
    let item = Stack { n: 1, ..s };
    let base = if gear::weapon(id) {
        let (a, r, t) = gear::profile(item);
        let reach = if crate::combat::style(id) == 3 {
            ["不限", "Unlimited"][e].into()
        } else {
            format!("{r} px")
        };
        format!(
            "{} Lv.{} · {} {a:.1} / {reach} / {t}s",
            info,
            gear::level(id),
            ["攻击", "ATK"][e],
        )
    } else if gear::armor(item) > 0. {
        format!("{info} Lv.{} +{}", gear::level(id), gear::armor(item))
    } else {
        info.into()
    };
    if s.n == 0 {
        return (title, base);
    }
    title = format!("{} · {title}", gear::GRADES[s.roll.grade as usize][e]);
    let mods = s.roll.mods[..gear::cap(s)]
        .iter()
        .map(|&v| gear::label(v, d.en))
        .collect::<Vec<_>>()
        .join(" / ");
    (title, format!("{base}    [ {mods} ]"))
}

#[cfg(target_os = "macos")]
#[test]
fn mac_item_hints_use_option() {
    let mut d = Island::default();
    for en in [false, true] {
        d.en = en;
        let (_, hint) = describe(Stack { id: 75, n: 1, ..Default::default() }, &d);
        assert!(hint.contains("Option") && !hint.contains("Alt"), "{hint}");
    }
}

#[test]
fn catalog_points_to_first_sources_and_sowing() {
    use crate::industry::catalog as ind;
    let mut d = Island::default();
    for en in [false, true] {
        d.en = en;
        let e = en as usize;
        for id in [4, 67, 68, 69, 70, 56, 71, 72, 73, 74] {
            let (title, usage) = describe(
                Stack {
                    id,
                    n: 1,
                    ..Default::default()
                },
                &d,
            );
            assert!(title.contains(["野草", "wild grass"][e]));
            assert!(usage.contains(["左键", "LMB"][e]) && usage.contains('4'));
        }
        for id in (371..=383).chain([286]) {
            assert!(source(id, en).contains(["工作台", "Bench"][e]));
        }
        assert!(source(ind::BEARING, en).contains("30%"));
        assert!(source(ind::GEAR, en).contains(items::name(ind::LATHE, en)));
    }
}
