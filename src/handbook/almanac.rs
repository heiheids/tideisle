//! 海图图例、物产和可携带存档。卡片与物品索引共用同一编号，避免图文跳转不一致。
use super::*;
use crate::industry::catalog::{FARM, GENERATOR, LATHE, STILL};
pub(super) const PAGES: [[Tip; 4]; 3] = [
    [
        (
            26,
            "远海航线",
            "Offshore routes",
            "六类群系各有两种风貌。实地探索后揭开海图，记得标好补给点。森林岛昼有猛兽，遇浓雾请转向。",
            "Explore to reveal your chart. Pin supplies manually. Beware of daytime predators on forest islands and turn back at fog.",
        ),
        (
            364,
            "蛇岛 · 三种蛇",
            "Snake islands",
            "岛上只有蛇，蛇王随机现身，掉落毒牙镰。首领等级 LV1–9，攻防各有浮动，存活两天就换代。",
            "Only snakes live here. Kings may appear and drop Venom Scythes. Bosses roll LV1–9 and rotate after two days.",
        ),
        (
            365,
            "冰山岛 · 裂霜冰人",
            "Iceberg islands",
            "用石镐或更好的镐采冰。避开冰人的砸击和强力减速，暖心炖梨可解除冻缓。击败它获霜晶戟。",
            "Mine ice with a stone pick or better. Dodge the giant's slam. Stewed pear clears slow. Win a Frost Trident.",
        ),
        (
            360,
            "铁匠 · 重铸",
            "Smith · Reforge",
            "大刀、三叉戟、镰刀和弩只能打怪掉落。先取出符文再找铁匠重铸，每件最多 30 次，耗材逐次加一。",
            "Cleaver, trident, scythe and crossbow drop from foes. Remove runes first. Reforge up to 30 times; cost rises by one.",
        ),
    ],
    [
        (
            325,
            "摘果和移栽",
            "Pick and replant",
            "雪地苹果、杉林梨、红树林香蕉、沙丘椰子、彩林橘子、火山火龙果。每 2–3 天右键摘 2–6 个，砍树得苗。",
            "Apple: snow. Pear: cedar. Banana: mangrove. Coconut: dunes. Orange: grove. Pitaya: volcano. RMB: 2–6 every 2–3 days.",
        ),
        (
            366,
            "冰与水果",
            "Fruit and ice",
            "水果可生吃。篝火能做 12 道单料菜，烤箱能做 46 道复合菜。食冰或冰品减少一半水耗，清凉不叠加。",
            "Eat fruit raw or cook. Fires offer 12 dishes; ovens offer 46. Ice and chilled dishes halve thirst drain without stacking.",
        ),
        (
            377,
            "填海与铺地",
            "Shore and floors",
            "七种岩石在工作台各用一份就能做对应的大地板或填海块。泥土填海满一天后长草，海边留一圈沙滩。",
            "Each of seven rocks makes a large floor or fill block at a bench. Soil greens after a day, leaving a sandy fringe.",
        ),
        (
            53,
            "整岛备份",
            "Island backups",
            "存档页选岛后导出 ZIP，包含岛上所有角色。导入本版本的备份无需解压；编号冲突会另建副本。",
            "Select a save and export a ZIP with all its heroes. Import a current-version ZIP directly. Conflicts create a copy.",
        ),
    ],
    [
        (
            LATHE,
            "第一台机床",
            "Your first lathe",
            "找铁匠试制 2 个轴承和 1 根主轴。带上合金锭、铁锭和铜锭去工作台做机床，手动操作不用电。",
            "Get 2 bearings and a spindle from the smith. Add alloy, iron and copper at a bench for a hand-powered lathe.",
        ),
        (
            STILL,
            "取油与蒸馏",
            "Drill and distill",
            "手持空油桶右键油井。把满油桶放进石油蒸馏器，取出燃油、机油、沥青和空油桶。",
            "Right-click a well with an empty drum. Put the full drum in a still for fuel, machine oil, asphalt and the drum.",
        ),
        (
            GENERATOR,
            "接通电源",
            "Connect the generator",
            "割胶取乳，配木炭做橡胶，再到机床做电缆。发电机加燃油和机油，电缆贴边连接设备。自动化农田免机油。",
            "Combine latex and charcoal for rubber. Make cable at the lathe. Fuel and oil the generator. Cable machines to it. Farms need no oil.",
        ),
        (
            FARM,
            "农田与伐木机",
            "Farms and logging",
            "农田四格用 Alt＋右键分别种植。只需供电，自动留种，收成送至相邻传送带。伐木机旁接传送带或储存机，四大格内自动砍树补种。",
            "Alt+RMB to sow 4 plots. Power to reseed and export to a belt. A logging arm beside a belt or storage cuts and replants within 4 tiles.",
        ),
    ],
];
pub(super) fn draw(page: usize, u: &Ui) {
    for (i, (id, zh, en, z, e)) in PAGES[page].into_iter().enumerate() {
        let r = tip(i);
        u.boxy(
            r,
            if r.contains(u.cursor) {
                0x317785
            } else {
                0x205563
            },
        );
        u.icon(id, vec2(224., r.y + 51.), 64.);
        u.text(u.tr(zh, en), vec2(432., r.y + 28.), 21, GOLD, 310.);
        u.text(&crate::ui::guide_text(u.tr(z, e)), vec2(679., r.y + 69.), 18, PAPER, 793.);
        u.text(
            u.tr("查看物品 >", "Item >"),
            vec2(1024., r.y + 28.),
            15,
            MINT,
            126.,
        );
    }
}
