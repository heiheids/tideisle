//! 岛民手册。方向提示与物品索引分离，点击配方材料可沿制作链反查。
use crate::{
    input::Controls,
    items::{self, Stack},
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
mod almanac;
mod battle;
mod field;
mod rewards;
mod routes;
pub(crate) use routes::destination;
const ITEMS: usize = 7;
const TABS: [(&str, &str); 16] = [
    ("操作", "Controls"),
    ("扎营", "Camp"),
    ("食水", "Survival"),
    ("出海", "Voyage"),
    ("营建", "Building"),
    ("战斗", "Combat"),
    ("联机", "LAN"),
    ("物品", "Items"),
    ("配装", "Builds"),
    ("地牢", "Ruins"),
    ("战利品", "Loot"),
    ("航向", "Routes"),
    ("集市", "Trade"),
    ("远洋", "Ocean"),
    ("物产", "Yield"),
    ("工业", "Industry"),
];
type Tip = (
    usize,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);
/// 触屏只替换含操作指令的正文；标题、物品索引和创造模式的特殊卡片保持一致。
fn touch_tip(tab: usize, row: usize, creative: bool) -> Option<(&'static str, &'static str)> {
    Some(match (tab, row) {
        (1, 0) => (
            "长按树三次得一根树枝。四根做工作台，底栏选中，开「更多 → 放置」点空地。关放置后长按使用。",
            "Hold a tree 3 times per twig. Craft a bench with 4. Select it, use More → Place, tap land. Turn Place off; hold to use.",
        ),
        (1, 1) => (
            "采野草得作物或种子。砍树后底栏选树苗，开「更多 → 放置」点空地补种，每小格一棵。",
            "Grass drops crops or seeds. Select a sapling, enable More → Place and tap clear land. Plant one per cell.",
        ),
        (2, 0) => (
            "工作台用 1 铜锭做水壶。持壶靠近西北湖或蓄满的坑，长按淡水装满，点「进食」喝水。每壶 5 次。",
            "Bench: 1 copper bar makes a canteen. Equip it, hold nearby fresh water to refill, then tap Eat to drink. 5 uses.",
        ),
        (2, 1) => (
            "红边提醒饱食或水分过低，归零会死亡。底栏选食物或有水的壶，点「进食」。浆果也能补水。",
            "Red edges warn of low food or water. Zero is fatal. Select food or a filled canteen and tap Eat. Berries hydrate too.",
        ),
        (2, 2) => (
            "工作台用 2 木材和 2 石块做石锄。持锄长按空泥地，换种子或作物，直接轻点耕地播种。",
            "Bench: 2 wood + 2 stone make a hoe. Hold bare soil with it. Select seeds or a crop, then tap tilled soil.",
        ),
        (2, 3) => (
            "长按篝火烤单料，向厨师学复合菜，用烤箱制作。每木燃烧五分钟，六格共二十份。",
            "Hold a fire to grill. Learn oven dishes from chefs. Each log burns 5 min. Six slots, 20 portions.",
        ),
        (3, 0) if creative => (
            "无需木筏即可出海。长按空白处传送，选图形后长按放置。点按标记导航，长按改名或删除。",
            "Walk at sea. Hold to teleport, or pick an icon and hold to pin. Tap a pin to navigate; hold to edit.",
        ),
        (3, 0) => (
            "单指拖动海图，双指缩放。选图形后长按空白处放置。点按标记导航，长按改名或删除。",
            "Drag to pan, pinch to zoom. Pick an icon and hold to pin. Tap a pin to navigate; hold to rename or delete.",
        ),
        (3, 2) => (
            "持竿点按水面抛投。咬钩后按住「收线」，鱼冲刺时松开。鱼群随水域、季节和时段改变。",
            "Tap water to cast. After a bite, hold Reel and release on surges. Fish vary by water, season and daylight.",
        ),
        (4, 0) => (
            "持铲关「放置」。轻点内陆空地挖集水坑，两天蓄满；长按天然地面取土沙，开「强化」长按挖大格。",
            "Shovel, Place off: tap inland for a basin (fills in 2 days). Hold to dig soil or sand. Boost digs a large tile.",
        ),
        (4, 1) => (
            "工作台用泥土或石块做填海块。沙子加泥土得两份沙土，加石块得两块沙砾。开启「放置」点按铺设。",
            "Make fill at the bench. Sand plus soil gives 2 sandy soil, sand plus stone gives 2 gravel. Enable Place and tap.",
        ),
        (4, 2) => (
            "先清空箱子或熔炉。持镐靠近，关「放置」，开「更多 → 强化」轻点设施回收，再换地方放置。",
            "Empty the chest or furnace. Equip a pick, turn Place off, enable More → Boost and tap the structure. Place it again.",
        ),
        (4, 3) => (
            "持铲长按先收地板，再收填海块。站到旁边，等所有人离开要拆的地块或桥面后再动手。",
            "Hold with a shovel to lift floors, then fill. Move everyone off a tile or bridge before removing it.",
        ),
        _ => return None,
    })
}

const TIPS: [[Tip; 4]; 6] = [
    [
        (
            52,
            "先有工具，才有木材",
            "Tools before timber",
            "每隔半秒右键摇树，三次得一根树枝。按 E 用四根做工作台，底栏选中后 Alt＋右键放置，松开 Alt 右键使用。",
            "Right-click a tree 3 times per twig. E: craft a bench with 4. Select it, Alt+RMB to place, release Alt and RMB to use.",
        ),
        (
            8,
            "采草与补种树苗",
            "Grass and saplings",
            "采野草得作物或种子。砍树后底栏选树苗，Alt＋右键点空地补种，每小格一棵。",
            "Grass drops crops or seeds. After chopping a tree, select a sapling and Alt+RMB on clear land. One per cell.",
        ),
        (
            30,
            "制作工具与拆解武器",
            "Tools and salvage",
            "工作台用树枝和小石子做石工具。旧武器放背包，找铁匠选「重铸 / 装备拆解」，拆解不返符文。",
            "Bench: twigs and pebbles make tools. Bag old weapons, then visit the smith → Reforge / Salvage. Runes are lost.",
        ),
        (
            60,
            "一座岛，多个角色",
            "One island, many lives",
            "本岛不会出现敌人。右上角选角可添加同岛角色，储物箱共用，随身物资各自保管。",
            "Home is safe. Add islanders in Cast. Chests are shared, backpacks stay personal.",
        ),
    ],
    [
        (
            items::CANTEEN,
            "先装水，再喝水",
            "Fill first, then drink",
            "工作台用 1 铜锭做水壶。持壶靠近西北湖或蓄满的坑，右键水面装满，按 G 喝水。每壶 5 次。",
            "Bench: 1 copper bar makes a canteen. Equip it, right-click nearby fresh water to refill, then press G to drink. 5 uses.",
        ),
        (
            75,
            "先解决温饱",
            "Stay nourished",
            "红边提醒饱食或水分过低，归零会死亡。选食物或有水的壶，按 G 或对角色按住右键。浆果也能补水。",
            "Red edges: low food or water. Zero is fatal. Select food or a filled canteen; press G or hold RMB on yourself.",
        ),
        (
            384,
            "石、铜、铁、合金锄：1/3/5/9 格",
            "Stone/Cu/Fe/alloy hoes: 1/3/5/9 cells",
            "工作台用 2 木材和 2 石块做石锄。持锄右键翻空泥地，换种子或作物，左键点耕地播种。",
            "Bench: 2 wood + 2 stone make a hoe. Right-click bare soil with it. Select seeds or a crop and left-click to plant.",
        ),
        (
            62,
            "本岛的味道",
            "Island flavors",
            "右键篝火烤单料，向厨师学复合菜，用烤箱制作。每木燃烧五分钟，六格共二十份。",
            "Grill at a fire. Learn oven dishes from chefs. Each log burns 5 min. Six slots, 20 portions.",
        ),
    ],
    [
        (
            26,
            "探索群岛",
            "Explore",
            "选图形后右键空白处放置。左键标记显示方向箭头，靠近或满20分钟后消失。右键标记改名或删除。",
            "Pick an icon, right-click to pin. Left-click a pin to navigate until near or 20 min; right-click to edit.",
        ),
        (
            59,
            "熔炉燃料与配料",
            "Fuel and metals",
            "熔炉燃料格放煤，不收木炭。原料格铜矿炼铜锭；铜锭加锡矿炼青铜锭，铁锭加青铜锭炼合金。",
            "Fuel: coal, not charcoal. Inputs: copper ore → copper bar; copper bar + tin ore → bronze; iron + bronze bars → alloy.",
        ),
        (
            33,
            "读懂水面",
            "Read the water",
            "持竿左键点水抛投。按住左键收线，鱼冲刺时松开。鱼群会随水域、季节和时段改变。",
            "Click water to cast. Hold left to reel, release on surges. Fish vary by water, season and daylight.",
        ),
        (
            272,
            "赶海与传闻",
            "Tide pools and rumors",
            "低潮拾贝，按当天行情卖给渔夫，或送其他村民。每人三天一枚，越稀有越容易涨高好感。",
            "Sell wanted shells to fishers or gift one per other villager every three days. Rarity helps.",
        ),
    ],
    [
        (
            32,
            "集水坑与开挖地面",
            "Basins vs. digging",
            "持铲左键点内陆空地挖集水坑，两天蓄满。右键挖天然地面得土沙 1 份，Shift＋右键挖大格得 4 份。",
            "Shovel: left-click inland for a basin (fills in 2 days). RMB digs 1 soil or sand from natural land; Shift+RMB digs 4.",
        ),
        (
            63,
            "混合材料与填海",
            "Mix and reclaim land",
            "工作台用泥土或石块做填海块。沙子加泥土得两份沙土，加石块得两块沙砾。选好后 Alt＋右键铺设。",
            "Bench: turn soil or stone into fill. Mix sand with soil for 2 sandy soil, or stone for 2 gravel. Alt+RMB to lay.",
        ),
        (
            31,
            "拆除与移动设施",
            "Moving structures",
            "先清空箱子或熔炉。持镐靠近工作台、木屋等设施，Shift＋左键回收，换地方再放置。",
            "Empty the chest or furnace. Equip a pick, stand close and Shift+LMB the structure to recover it. Place it again.",
        ),
        (
            32,
            "逐层回收",
            "Recover in layers",
            "持铲右键先收地板，再收填海块。站到旁边，等所有人离开要拆的地块或桥面后再动手。",
            "Shovel RMB lifts the floor, then the fill block. Move everyone off a tile or bridge before removing it.",
        ),
    ],
    [
        (
            222,
            "普攻与重击",
            "Attacks",
            "如何瞄准、连续出手，何时插入重击。",
            "Aim, repeat attacks and time your heavy hits.",
        ),
        (
            225,
            "四类武器",
            "Weapons",
            "比较剑、矛、锤、弓的范围和打法。",
            "Compare swords, spears, hammers and bows.",
        ),
        (
            274,
            "潮步与震潮",
            "Tide & Pulse",
            "掌握加速、防御、范围伤害和元素效果。",
            "Learn movement, defense and elemental effects.",
        ),
        (
            44,
            "实战与战利品",
            "Tactics & loot",
            "应对围攻和首领，找回掉落并保留词条。",
            "Face groups and bosses, recover loot and keep rolls.",
        ),
    ],
    [
        (
            53,
            "房主开放本岛",
            "Host a room",
            "菜单 → 开放局域网游戏，设置人数和 6–32 位密码，即可开放当前世界。点击右上角联机查看地址。",
            "Menu > Open to LAN. Set the player limit and password. Use LAN at the top right to see your address.",
        ),
        (
            26,
            "访客申请加入",
            "Join",
            "同版本、同局域网。主菜单或游戏内打开联机页，填入房主 IPv4 和密码，选择角色申请加入。房主点顶部提示批准。",
            "Use the same build and LAN. Open LAN from the title or in-game menu. Enter the host IPv4 and password and choose a character.",
        ),
        (
            60,
            "共享进度",
            "Shared progress",
            "最多 8 人。世界由房主保存，访客背包留在房主岛上。再次加入时请选用原角色。",
            "Up to eight players. Guest inventories stay with the host island. Use the same character when returning.",
        ),
        (
            61,
            "联机时不会暂停",
            "Time keeps running",
            "联机期间打开面板仍会饥渴、受伤。结束联机后才可切换岛屿或角色。",
            "Hunger and danger continue with menus open. Disconnect before switching characters or islands.",
        ),
    ],
];
#[derive(Default)]
pub struct Book {
    pub tab: usize,
    id: usize,
    history: Vec<(usize, crate::inventory::Search)>,
    search: crate::inventory::Search,
    combat_detail: Option<usize>,
}
fn tab(i: usize) -> Rect {
    let w = 936. / TABS.len() as f32;
    Rect::new(172. + w * i as f32, 139., w - 4., 39.)
}
fn tile(i: usize) -> Rect {
    Rect::new(
        176. + 68. * (i % 7) as f32,
        202. + 67. * (i / 7) as f32,
        62.,
        61.,
    )
}
fn tip(i: usize) -> Rect {
    Rect::new(172., 192. + i as f32 * 111., 936., 102.)
}
fn mat(i: usize, count: usize) -> Rect {
    // 机床需要五种材料。保持原面板宽度，绘制和点击共用等分后的格子。
    let step = 416. / count.max(4) as f32;
    Rect::new(687. + step * i as f32, 462., step - 5., 76.)
}
fn ingredients(id: usize) -> Vec<(usize, u32)> {
    // 优先展示从原料制作的配方，避免大地板与四小块之间循环跳转。
    [1, 0, 2, 3, 4]
        .into_iter()
        .flat_map(items::recipes)
        .find(|r| r.out == id)
        .map(|r| r.cost)
        .unwrap_or_default()
}
const PREV: Rect = Rect::new(176., 606., 134., 41.);
const NEXT: Rect = Rect::new(511., 606., 134., 41.);
const BACK: Rect = Rect::new(748., 589., 269., 47.);
#[test]
fn survival_cards_link_to_recipes_and_use_touch_controls() {
    assert_eq!(ingredients(TIPS[1][0].0), [(18, 1)]);
    assert_eq!(ingredients(TIPS[1][2].0), [(0, 2), (1, 2)]);
    for tab in 1..=4 {
        for (row, &(_, _, _, zh, en)) in TIPS[tab - 1].iter().enumerate() {
            let (zh, en) = touch_tip(tab, row, false).unwrap_or((zh, en));
            for key in [
                "右键", "左键", "鼠标", "Shift", "Alt", "RMB", "LMB", "click",
            ] {
                assert!(!zh.contains(key) && !en.contains(key), "{tab}:{row} {key}");
            }
        }
    }
}
#[test]
fn search_book_pages_links_and_empty_results() {
    let mut book = Book::default();
    let click = |r: Rect| Controls {
        pressed: true,
        pointer: r.center(),
        ..Default::default()
    };
    book.preview_search("e");
    let list = book.results().0;
    assert!(list.len() > PAGE);
    book.update(&click(NEXT));
    assert_eq!(book.id, list[PAGE]);
    book.update(&click(tile(1)));
    assert_eq!(book.id, list[PAGE + 1]);
    book.update(&click(PREV));
    assert_eq!(book.id, list[0]);
    book.preview_search("#52");
    let material = ingredients(52)[0].0;
    book.update(&click(mat(0, 1)));
    assert_eq!(book.id, material);
    book.update(&click(BACK));
    assert_eq!(book.id, 52);
    assert_eq!(book.results().0, [52]);
    book.preview_search("#9999");
    for r in [PREV, NEXT, mat(0, 1), tile(0)] {
        book.update(&click(r));
        assert!(book.results().0.is_empty());
    }
}
#[test]
fn industrial_cards_link_to_lathe_and_its_fifth_material() {
    use crate::industry::catalog::{FARM, LATHE};
    let click = |r: Rect| Controls {
        pressed: true,
        pointer: r.center(),
        ..Default::default()
    };
    let mut book = Book::default();
    book.update(&click(tab(TABS.len() - 1)));
    book.update(&click(tip(0)));
    assert_eq!((book.tab, book.id), (ITEMS, LATHE));
    let cost = ingredients(LATHE);
    assert_eq!(cost.len(), 5);
    let last = mat(4, cost.len());
    assert!(last.x + last.w <= 1107.);
    book.update(&click(last));
    assert_eq!(book.id, cost[4].0);
    assert!(!ingredients(FARM).is_empty());
    assert_eq!(ingredients(377), [(339, 1)]);
}
const SEARCH: Rect = Rect::new(447., 68., 511., 44.);
const PAGE: usize = 42;
impl Book {
    pub fn searchable(&self) -> bool {
        self.tab == ITEMS
    }
    pub fn preview_search(&mut self, query: &str) {
        self.tab = ITEMS;
        self.search = crate::inventory::Search::new(query);
        self.first_match();
    }
    fn first_match(&mut self) {
        self.id = self.search.ids().next().unwrap_or_default();
    }
    pub fn search_input(&mut self, c: &mut Controls) {
        if self.searchable() && self.search.input(SEARCH, c) {
            self.first_match();
        }
    }
    fn results(&self) -> (Vec<usize>, usize) {
        let list: Vec<_> = self.search.ids().collect();
        let page = list.binary_search(&self.id).unwrap_or_default() / PAGE;
        (list, page)
    }
    fn select(&mut self, id: usize) {
        if self.history.len() > 80 {
            self.history.remove(0);
        }
        self.history.push((self.id, self.search.clone()));
        if !self.search.ids().any(|k| k == id) {
            self.search = Default::default();
        }
        self.id = id;
        self.tab = ITEMS;
    }
    pub fn update(&mut self, c: &Controls) {
        let hit = |r: Rect| c.pressed && r.contains(c.pointer);
        if let Some(i) = (0..TABS.len()).find(|&i| hit(tab(i))) {
            self.combat_detail = None;
            self.tab = i;
            return;
        }
        if self.tab > ITEMS {
            if let Some(i) = (0..4).find(|&i| hit(tip(i))) {
                self.select(field::ids(self.tab)[i]);
            }
            return;
        }
        if self.tab == 5 {
            self.battle_input(c);
            return;
        }
        if self.tab == ITEMS {
            let (list, page) = self.results();
            let pages = list.len().div_ceil(PAGE);
            if list.is_empty() {
                return;
            }
            if hit(PREV) || c.wheel > 0. {
                self.id = list[((page + pages - 1) % pages) * PAGE];
                return;
            }
            if hit(NEXT) || c.wheel < 0. {
                self.id = list[((page + 1) % pages) * PAGE];
                return;
            }
            if hit(BACK)
                && let Some((id, search)) = self.history.pop()
            {
                self.id = id;
                self.search = search;
                return;
            }
            if let Some(i) = (0..PAGE).find(|&i| hit(tile(i)))
                && let Some(&id) = list.get(page * PAGE + i)
            {
                self.select(id);
                return;
            }
            let cost = ingredients(self.id);
            for (i, &(id, _)) in cost.iter().enumerate() {
                if hit(mat(i, cost.len())) {
                    self.select(id);
                    break;
                }
            }
        } else if self.tab > 0
            && let Some(i) = (0..4).find(|&i| hit(tip(i)))
        {
            self.select(TIPS[self.tab - 1][i].0);
        }
    }
    pub fn draw(&self, d: &Island, u: &Ui) {
        for (i, &(zh, en)) in TABS.iter().enumerate() {
            u.button(tab(i), u.tr(zh, en), i == self.tab);
        }
        if self.tab == 0 {
            return;
        }
        if self.tab == 5 {
            self.battle_draw(d, u);
            return;
        }
        if self.tab > ITEMS {
            field::draw(self.tab, d, u);
            return;
        }
        if self.tab < ITEMS {
            for (i, &(id, zh, en, z, e)) in TIPS[self.tab - 1].iter().enumerate() {
                let (zh, en, z, e) = match (d.rules.creative(), self.tab, i) {
                    (_, 1, 3) if d.rules.creative() || d.creative_origin => (
                        "创造岛 · 切换模式",
                        "Creative islands",
                        "仅创造开局的岛可切换。房主点背包左侧按钮，全岛切换创造或生存。转生存时海上无筏者回岛。",
                        "On Creative starts, the host can toggle island mode beside Bag. Switching to Survival rescues raftless swimmers.",
                    ),
                    (true, 3, 0) => (
                        "创造 · 踏海",
                        "Creative · Sea walk",
                        "无需木筏即可出海。右键空白处传送，选图形后右键放置。左键标记导航，右键改名或删除。",
                        "Walk at sea. Right-click to teleport or pick an icon to pin. On a pin: left to navigate, right to edit.",
                    ),
                    _ => (zh, en, z, e),
                };
                let (z, e) = if crate::ui::touch_hints() {
                    touch_tip(self.tab, i, d.rules.creative()).unwrap_or((z, e))
                } else {
                    (z, e)
                };
                let r = tip(i);
                u.boxy(
                    r,
                    if r.contains(u.cursor) {
                        0x317785
                    } else {
                        0x205563
                    },
                );
                u.icon(id, vec2(224., r.y + 51.), 65.);
                u.text(u.tr(zh, en), vec2(432., r.y + 29.), 21, GOLD, 310.);
                u.text(&crate::ui::desktop_hint(u.tr(z, e)), vec2(679., r.y + 69.), 18, PAPER, 793.);
                u.text(
                    u.tr("查看物品  >", "Item  >"),
                    vec2(1026., r.y + 28.),
                    15,
                    MINT,
                    128.,
                );
            }
            return;
        }
        self.search.draw(SEARCH, u);
        let (list, page) = self.results();
        if list.is_empty() {
            u.text(
                u.tr(
                    "没有匹配物品，请更换关键词或清空搜索",
                    "No matches. Try a different name or clear search.",
                ),
                vec2(640., 390.),
                22,
                MINT,
                790.,
            );
            return;
        }
        let mut gear_tip = None;
        for (i, &id) in list.iter().skip(page * PAGE).take(PAGE).enumerate() {
            let r = tile(i);
            u.boxy(
                r,
                if id == self.id {
                    GOLD
                } else if r.contains(u.cursor) {
                    MINT
                } else {
                    0x357084
                },
            );
            u.icon(id, r.center(), 48.);
            if r.contains(u.cursor) && crate::gear::unique(id) {
                gear_tip = Some((id, r));
            }
        }
        u.button(PREV, u.tr("上一页", "Previous"), false);
        u.button(NEXT, u.tr("下一页", "Next"), false);
        u.text(
            &format!("{} / {}", page + 1, list.len().div_ceil(PAGE)),
            vec2(410., 626.),
            20,
            PAPER,
            162.,
        );
        u.boxy(Rect::new(664., 198., 443., 452.), INK);
        let id = self.id;
        u.text(&format!("#{id}"), vec2(729., 231.), 17, MINT, 98.);
        u.icon(id, vec2(884., 258.), 88.);
        let (title, info) = crate::catalog::describe(
            Stack {
                id,
                ..Default::default()
            },
            d,
        );
        u.text(items::name(id, d.en), vec2(884., 323.), 24, GOLD, 404.);
        u.text(
            title.split_once("   ·   ").map_or(&title, |(_, b)| b),
            vec2(884., 368.),
            17,
            PAPER,
            417.,
        );
        u.text(&info, vec2(884., 405.), 17, MINT, 417.);
        let cost = ingredients(id);
        if !cost.is_empty() {
            u.text(
                u.tr(
                    "点材料查看来源 · 持有 / 需要",
                    "Click materials · held / needed",
                ),
                vec2(884., 442.),
                15,
                PAPER,
                410.,
            );
        }
        for (i, &(k, n)) in cost.iter().enumerate() {
            let r = mat(i, cost.len());
            u.boxy(r, 0x316675);
            u.icon(k, r.center() - vec2(0., 12.), 43.);
            u.text(
                &format!("{} / {}", items::count(&d.bag, k), n),
                r.center() + vec2(0., 24.),
                15,
                PAPER,
                r.w - 8.,
            );
        }
        u.button(
            BACK,
            u.tr("返回上件物品", "Previous item"),
            !self.history.is_empty(),
        );
        let icon = Rect::new(840., 214., 88., 88.);
        if icon.contains(u.cursor) && crate::gear::unique(id) {
            gear_tip = Some((id, icon));
        }
        if let Some((id, r)) = gear_tip {
            crate::inventory::tooltip::draw(
                d,
                u,
                Stack {
                    id,
                    ..Default::default()
                },
                r,
            );
        }
    }
}
