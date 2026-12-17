//! 背包、装备、工作站与独立储物箱。选择仅记录来源及数量，关闭、取消和存档都不需归还物品。
use crate::ui::{GOLD, INK, MINT, PAPER};
use crate::{
    input::Controls,
    items::{self, Recipe, Stack},
    save::Island,
    ui::Ui,
};
use macroquad::prelude::*;
mod creative;
mod search;
pub(crate) use search::Search;
pub(crate) mod tooltip;
const SORT: Rect = Rect::new(370., 91., 82., 37.);
const SEARCH: Rect = Rect::new(878., 89., 345., 39.);
const CARD: u32 = 0x194656;
const ERROR: u32 = 0xffac91;
const DEEP: u32 = 0x0e2c3a;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Mode {
    Bag,
    Bench,
    Furnace,
    Kitchen(usize),
    Oven(usize),
    Sleep(usize),
    Chest(usize),
    Waystone(usize),
    Trade(usize, usize),
    Machine(usize),
}
impl Mode {
    fn recipes(self) -> Vec<Recipe> {
        match self {
            Self::Kitchen(_) | Self::Oven(_) | Self::Sleep(_) => vec![],
            Self::Bag => items::recipes(0),
            Self::Bench => items::recipes(1),
            Self::Furnace => items::recipes(2),
            Self::Chest(_) | Self::Waystone(_) | Self::Trade(..) | Self::Machine(_) => vec![],
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
enum Cell {
    Bag(usize),
    Gear(usize),
    Chest(usize, usize),
}
impl Cell {
    fn get(self, d: &Island) -> Stack {
        match self {
            Self::Bag(i) => d.bag[i],
            Self::Gear(i) => d.gear[i],
            Self::Chest(k, i) => d.world.built[k].chest[i],
        }
    }
    fn set(self, d: &mut Island, s: Stack) {
        let s = if s.n == 0 { Stack::default() } else { s };
        match self {
            Self::Bag(i) => d.bag[i] = s,
            Self::Gear(i) => d.gear[i] = s,
            Self::Chest(k, i) => d.world.built[k].chest[i] = s,
        }
    }
    fn limit(self, id: usize) -> u32 {
        match self {
            Self::Gear(i) => u32::from(items::slot(id) == Some(i)),
            _ if items::tier(id) > 0 || crate::gear::unique(id) => 1,
            _ => 100,
        }
    }
    fn rect(self) -> Rect {
        match self {
            Self::Bag(i) => grid(204., 141., 58., 8, i),
            Self::Gear(i) => grid(46., 141., 66., 1, i),
            Self::Chest(_, i) => grid(713., 117., 51., 10, i),
        }
    }
    fn at(mode: Mode, p: Vec2) -> Option<Self> {
        (0..64)
            .map(Self::Bag)
            .chain((0..7).map(Self::Gear))
            .find(|s| s.rect().contains(p))
            .or_else(|| {
                if let Mode::Chest(k) = mode {
                    (0..100)
                        .map(|i| Self::Chest(k, i))
                        .find(|s| s.rect().contains(p))
                } else {
                    None
                }
            })
    }
}
fn grid(x: f32, y: f32, pitch: f32, cols: usize, i: usize) -> Rect {
    Rect::new(
        x + (i % cols) as f32 * pitch,
        y + (i / cols) as f32 * pitch,
        pitch - 4.,
        pitch - 4.,
    )
}
fn gear_label(i: usize, en: bool) -> &'static str {
    let (zh, english) = [
        ("头部", "Head"),
        ("上衣", "Body"),
        ("下装", "Legs"),
        ("鞋靴", "Feet"),
        ("护符", "Charm"),
        ("戒指", "Ring"),
        ("吊坠", "Pendant"),
    ][i];
    tr(en, zh, english)
}
// 熔炉内保留背包索引，打开词条页后不允许并行搬动物品。
fn category(id: usize) -> usize {
    match id {
        222..=241 | 360..=365 => 2,
        40..=51 | 242..=249 => 3,
        4 | 8 | 56 | 67..=75 | 325..=330 | 402 | 422..=424 => 5,
        61 | 264..=267 => 6,
        52..=63 | 250..=263 | 279 | 280 | 286 | 287 | 292 | 346..=359 | 367..=383 | 403..=421 => 4,
        _ => 1,
    }
}
// 创造模式单独分组，避免在百余种鱼之间翻找建筑。
fn creative_group(id: usize) -> usize {
    match id {
        102..=221 => 6,
        4 | 8 | 56 | 67..=75 | 325..=330 | 402 | 422..=424 => 8,
        52..=55
        | 57..=63
        | 250..=267
        | 271..=273
        | 279..=280
        | 286
        | 287
        | 292
        | 346..=359
        | 367..=383
        | 403..=421 => 1,
        26 | 30..=39 | 64..=66 | 284 | 384..=387 | 398 => 2,
        222..=241 | 360..=365 => 3,
        27..=29 | 40..=51 | 242..=249 | 274..=278 => 4,
        76..=101 | 281..=283 | 293..=324 | 331..=338 | 366 | 425..=427 => 5,
        _ => 7,
    }
}
fn group_rect(i: usize) -> Rect {
    rect(224. + 74. * i as f32, 31., 70., 42.)
}
fn filter_rect(i: usize) -> Rect {
    Rect::new(260. + 119. * i as f32, 31., 114., 42.)
}
fn forge_tab() -> Rect {
    rect(900., 31., 160., 42.)
}
fn rune_slot(i: usize) -> Rect {
    rect(728., 217. + i as f32 * 60., 462., 50.)
}
impl Inventory {
    fn displayed(&self, s: Cell, mut stack: Stack) -> Stack {
        // 拿起时仅在源格扣除显示数量，实际物品保留到落下，取消或断线不丢失。
        if let Some((cell, n)) = self.source
            && cell == s
        {
            stack.n = stack.n.saturating_sub(n);
        }
        stack
    }
    fn cell(&self, d: &Island, s: Cell, ui: &Ui) {
        let r = s.rect();
        let p = r.center();
        let stack = self.displayed(s, s.get(d));
        let chosen = self.source.is_some_and(|(src, _)| src == s);
        let hover = r.contains(ui.cursor);
        let hot = matches!(s,Cell::Bag(i) if i>=56);
        let active = s == Cell::Bag(56 + d.selected);
        let compatible = matches!(s, Cell::Gear(_))
            && self
                .source
                .is_some_and(|(src, _)| s.limit(src.get(d).id) > 0);
        let bg = if chosen {
            GOLD
        } else if hover {
            PAPER
        } else if compatible {
            MINT
        } else if active {
            0xf0ab50
        } else if hot {
            0x796044
        } else if stack.n > 0 {
            0x407282
        } else if matches!(s,Cell::Gear(i) if i>=4) {
            0x4d4866
        } else {
            0x245362
        };
        ui.boxy(r, bg);
        if stack.n > 0 {
            crate::gear::border(stack, r);
            if matches!(s, Cell::Bag(_)) {
                ui.bag_icon(d, stack.id, p, r.w - 8.);
            } else {
                ui.icon(stack.id, p, r.w - 8.);
            }
            crate::gear::badges(stack, r);
            if stack.n > 1 {
                let w = if stack.n >= 100 { 32. } else { 24. };
                let b = rect(r.x + r.w - w, r.y + r.h - 19., w, 19.);
                ui.boxy(b, DEEP);
                ui.text(&stack.n.to_string(), b.center(), 14, PAPER, w - 5.);
            }
        } else if let Cell::Gear(i) = s
            && !chosen
        {
            // 空装备栏用低对比度图标表示类型。
            let id = if i < 4 { 40 + i } else { 23 + i };
            draw_texture_ex(
                ui.icons,
                p.x - 21.,
                p.y - 21.,
                Color::new(1., 1., 1., 0.32),
                DrawTextureParams {
                    source: Some(crate::ui::source(id)),
                    dest_size: Some(Vec2::splat(42.)),
                    ..Default::default()
                },
            );
        }
        if let Cell::Bag(i) = s
            && i >= 56
        {
            let b = rect(r.x, r.y, 17., 18.);
            ui.boxy(b, DEEP);
            ui.text(
                d.settings.keys.hot_label(i - 56),
                b.center(),
                13,
                if active { GOLD } else { PAPER },
                12.,
            )
        }
    }
    /// 制作、悬停、翻页都取同一份过滤结果，避免筛选后扣错材料。
    fn visible(&self, d: &Island, mode: Mode) -> Vec<Recipe> {
        if d.rules.creative() && mode == Mode::Bag {
            return self
                .search
                .ids()
                .filter(|&id| self.category == 0 || creative_group(id) == self.category)
                .map(|out| Recipe {
                    out,
                    n: 1,
                    cost: vec![],
                })
                .collect();
        }
        let mut list = mode.recipes();
        if mode == Mode::Bench && self.category > 0 {
            list.retain(|r| self.category == category(r.out));
        }
        list
    }
    fn hovered(&self, d: &Island, mode: Mode, cursor: Vec2) -> Option<(Stack, Rect)> {
        if let Some(cell) = Cell::at(mode, cursor) {
            let s = match cell {
                Cell::Chest(k, i) => *d.world.built.get(k)?.chest.get(i)?,
                _ => cell.get(d),
            };
            let s = self.displayed(cell, s);
            return (s.n > 0).then_some((s, cell.rect()));
        }
        if self.forge {
            for (index, label) in [
                (self.target, rect(744., 162., 444., 34.)),
                (self.rune, rect(729., 535., 475., 34.)),
            ] {
                if label.contains(cursor) {
                    let s = *d.bag.get(index?)?;
                    return (s.n > 0 && crate::gear::unique(s.id)).then_some((s, label));
                }
            }
            return None;
        }
        if self.sheet || matches!(mode, Mode::Chest(_)) {
            return None;
        }
        let i = (0..ROWS).find(|&i| row(i).contains(cursor))?;
        let list = self.visible(d, mode);
        let page = self.page.min(list.len().saturating_sub(1) / ROWS);
        let id = list.get(page * ROWS + i)?.out;
        Some((
            Stack {
                id,
                ..Default::default()
            },
            row(i),
        ))
    }
    fn recipes(&self, d: &Island, mode: Mode, ui: &Ui) {
        let list = self.visible(d, mode);
        let pages = list.len().div_ceil(ROWS).max(1);
        let page = self.page.min(pages - 1);
        let title = match mode {
            Mode::Kitchen(_) | Mode::Oven(_) | Mode::Sleep(_) => return,
            Mode::Bag if d.rules.creative() => ui.tr("创造物品", "Creative"),
            Mode::Bag => ui.tr("随身制作", "Handcraft"),
            Mode::Bench => ui.tr("工作台", "Workbench"),
            Mode::Furnace => ui.tr("熔炉", "Furnace"),
            Mode::Chest(_) | Mode::Waystone(_) | Mode::Trade(..) | Mode::Machine(_) => return,
        };
        ui.text(title, vec2(798., 108.), 23, GOLD, 156.);
        let catalog = mode == Mode::Bag && d.rules.creative();
        if catalog {
            self.search.draw(SEARCH, ui);
            if list.is_empty() {
                ui.text(
                    ui.tr(
                        "没有匹配物品，请更换分类或清空搜索",
                        "No matches. Change group or clear search.",
                    ),
                    vec2(967., 333.),
                    19,
                    MINT,
                    475.,
                );
                return;
            }
        } else {
            ui.text(
                if d.rules.creative() {
                    ui.tr(
                        "创造免耗材 · 持有量与原用量",
                        "Free craft · owned / normal cost",
                    )
                } else {
                    ui.tr(
                        "点击制作  /  持有量与用量",
                        "Click to craft  /  Owned vs. needed",
                    )
                },
                vec2(1052., 108.),
                16,
                MINT,
                321.,
            );
        }
        for (j, r) in list.iter().skip(page * ROWS).take(ROWS).enumerate() {
            let card = row(j);
            let y = card.y;
            let good = creative::transaction(d, r).can(&d.bag);
            let hover = card.contains(ui.cursor);
            ui.boxy(
                card,
                if hover {
                    0xfff9df
                } else if good {
                    0xffe8b0
                } else {
                    0xd1d7c5
                },
            );
            ui.boxy(
                rect(720., y + 7., 51., 51.),
                if good { 0x75b6a4 } else { 0x819da0 },
            );
            ui.icon(r.out, vec2(745., y + 32.), 44.);
            let mut label = items::name(r.out, d.en).to_owned();
            if r.n > 1 {
                label.push_str(&format!(" ×{}", r.n));
            }
            ui.text(&label, vec2(888., y + 18.), 19, INK, 211.);
            if catalog {
                ui.text(&format!("#{}", r.out), vec2(1028., y + 18.), 15, INK, 56.);
            }
            let status = if good {
                if catalog {
                    ui.tr("免费获取", "Take free")
                } else if mode == Mode::Furnace {
                    ui.tr("熔炼", "Smelt")
                } else {
                    ui.tr("制作", "Craft")
                }
            } else if d.rules.creative() {
                ui.tr("背包已满", "Bag full")
            } else {
                ui.tr("材料或空位不足", "Missing / full")
            };
            let badge = rect(1062., y + 6., 151., 24.);
            ui.boxy(badge, if good { 0x1d725c } else { 0x815143 });
            ui.text(status, badge.center(), 14, PAPER, 138.);
            // 目录仍按件领取；批量产出的配方单独标注正常产量。
            let r = if catalog {
                creative::reference(r.out).unwrap_or(r)
            } else {
                r
            };
            if catalog && r.n > 1 {
                ui.text(
                    &format!("{} ×{}", ui.tr("配方", "Yield"), r.n),
                    vec2(1180., y + 46.),
                    14,
                    INK,
                    76.,
                );
            }
            if r.cost.is_empty() {
                ui.text(
                    ui.tr("无制作配方", "No crafting recipe"),
                    vec2(911., y + 46.),
                    15,
                    INK,
                    238.,
                );
            }
            let w = if catalog && r.n > 1 { 355. } else { 428. } / r.cost.len().max(1) as f32;
            for (i, &(id, n)) in r.cost.iter().enumerate() {
                let x = 780. + w * i as f32;
                let have = items::count(&d.bag, id);
                ui.icon(id, vec2(x + 13., y + 46.), 26.);
                ui.text(
                    &format!("{} {}/{}", items::name(id, d.en), have, n),
                    vec2(x + 13. + w / 2., y + 46.),
                    15,
                    if have >= n || d.rules.creative() {
                        0x135748
                    } else {
                        0x8b3827
                    },
                    w - 32.,
                );
            }
        }
        if catalog || pages > 1 || mode == Mode::Bench {
            ui.button(prev(), ui.tr("< 上一页", "< Prev"), false);
            ui.button(next(), ui.tr("下一页 >", "Next >"), false);
            ui.text(
                &format!(
                    "{}  {} / {}",
                    ui.gesture("滚轮翻页", "Scroll", "滑动翻页", "Swipe"),
                    page + 1,
                    pages
                ),
                vec2(967., 587.),
                17,
                PAPER,
                226.,
            );
        } else {
            ui.boxy(rect(712., 443., 511., 151.), DEEP);
            ui.icon(52, vec2(790., 518.), 96.);
            ui.text(
                ui.tr("工具需要工作台", "Tools need a workbench"),
                vec2(1028., 485.),
                21,
                GOLD,
                345.,
            );
            ui.text(
                ui.tr(
                    "收集树枝，制作工作台并放置。",
                    "Gather twigs, craft and place a bench.",
                ),
                vec2(1028., 520.),
                16,
                PAPER,
                344.,
            );
            ui.text(
                ui.tr(
                    "在工作台旁打开专属配方。",
                    "Open it nearby for more recipes.",
                ),
                vec2(1028., 551.),
                16,
                MINT,
                344.,
            );
        }
    }
    pub fn draw(&self, d: &Island, mode: Mode, ui: &Ui) {
        if let Mode::Machine(i) = mode {
            return crate::industry::panel::draw(d, i, ui);
        }
        if let Mode::Trade(i, n) = mode {
            return crate::village::panel(d, ui, i, n, self.page);
        }
        if let Mode::Sleep(i) = mode {
            return crate::rest::draw(d, i, ui);
        }
        if matches!(mode, Mode::Kitchen(_) | Mode::Oven(_)) {
            crate::kitchen::draw(d, mode, self.page, ui);
            if let Some((ref msg, until)) = self.stove_note
                && until > d.time
            {
                ui.boxy(rect(47., 649., 1186., 45.), INK);
                ui.text(msg, vec2(640., 673.), 19, GOLD, 540.);
            }
            return;
        }
        if let Mode::Waystone(i) = mode {
            return crate::travel::draw(d, ui, i, self.page);
        }
        crate::viewport::veil(Color::new(0.01, 0.08, 0.12, 0.66));
        ui.boxy(panel(), INK);
        ui.text(
            ui.tr("行囊与装备", "Inventory"),
            vec2(129., 51.),
            28,
            GOLD,
            191.,
        );
        if mode == Mode::Bag && d.rules.creative() && !self.sheet {
            for (i, (z, e)) in [
                ("全部", "All"),
                ("建设", "Build"),
                ("工具", "Tools"),
                ("武器", "Arms"),
                ("装备", "Gear"),
                ("餐食", "Food"),
                ("鱼类", "Fish"),
                ("材料", "Goods"),
                ("作物", "Crops"),
            ]
            .iter()
            .enumerate()
            {
                ui.button(group_rect(i), ui.tr(z, e), self.category == i);
            }
        } else if mode != Mode::Bench {
            ui.text(
                ui.gesture(
                    "左键选取或拖动  /  同类合并  /  右键放一件",
                    "Click or drag to move  /  Match to stack  /  Right-click to place one",
                    "点按选取或拖动  /  同类合并  /  长按放一件",
                    "Tap or drag to move  /  Match to stack  /  Hold to place one",
                ),
                vec2(585., 52.),
                17,
                PAPER,
                590.,
            );
        }
        if mode == Mode::Bag {
            ui.button(
                forge_tab(),
                if self.sheet {
                    ui.tr("返回制作", "Craft")
                } else {
                    ui.tr("角色属性", "Attributes")
                },
                self.sheet,
            );
        }
        if mode == Mode::Furnace {
            ui.button(
                forge_tab(),
                if self.forge {
                    ui.tr("返回冶炼", "Smelting")
                } else {
                    ui.tr("词条转移", "Runes")
                },
                true,
            );
        }
        if mode == Mode::Bench {
            for (i, (zh, en)) in [
                ("全部", "All"),
                ("工具", "Tools"),
                ("武器", "Arms"),
                ("护甲", "Armor"),
                ("建设", "Build"),
                ("作物", "Crops"),
                ("光源", "Lights"),
            ]
            .into_iter()
            .enumerate()
            {
                ui.button(filter_rect(i), ui.tr(zh, en), self.category == i);
            }
        }
        ui.button(
            close(),
            ui.gesture("关闭  Esc", "Close  Esc", "关闭", "Close"),
            false,
        );
        ui.boxy(rect(34., 83., 161., 545.), CARD);
        ui.boxy(rect(197., 83., 475., 545.), CARD);
        ui.boxy(rect(691., 83., 550., 550.), CARD);
        ui.text(
            ui.tr("装备 · 饰品", "Gear & charms"),
            vec2(114., 110.),
            18,
            GOLD,
            142.,
        );
        for i in 0..7 {
            let s = Cell::Gear(i);
            self.cell(d, s, ui);
            ui.text(
                gear_label(i, d.en),
                vec2(149., s.rect().center().y),
                16,
                if i < 4 { PAPER } else { MINT },
                71.,
            )
        }
        ui.text(
            &format!(
                "{}   {} / 64",
                ui.tr("背包", "Bag"),
                d.bag.iter().filter(|s| s.n > 0).count()
            ),
            vec2(284., 110.),
            20,
            GOLD,
            153.,
        );
        if !self.sheet && !self.forge {
            ui.button(SORT, ui.tr("排序", "Sort"), false);
        }
        if mode == Mode::Bag && d.rules.creative() {
            self.clear_buttons(ui);
        } else {
            ui.text(
                ui.tr("底行工具栏   1 – 8", "Bottom row: hotbar   1 – 8"),
                vec2(558., 110.),
                16,
                MINT,
                192.,
            );
        }
        for i in 0..64 {
            self.cell(d, Cell::Bag(i), ui)
        }
        if let Mode::Chest(k) = mode {
            if let Some(site) = d.world.built.get(k)
                && site.chest.len() == 100
            {
                ui.text(
                    &format!(
                        "{}   {} / 100",
                        ui.tr("储物箱", "Chest"),
                        site.chest.iter().filter(|s| s.n > 0).count()
                    ),
                    vec2(967., 100.),
                    18,
                    GOLD,
                    456.,
                );
                for i in 0..100 {
                    self.cell(d, Cell::Chest(k, i), ui)
                }
            }
        } else if self.sheet && mode == Mode::Bag {
            crate::sheet::draw(d, ui, Cell::at(mode, ui.cursor).map(|c| c.get(d)));
        } else {
            if self.forge {
                ui.text(
                    ui.tr("词条熔炼", "Rune forge"),
                    vec2(966., 125.),
                    25,
                    GOLD,
                    460.,
                );
                ui.text(
                    ui.tr(
                        "先点背包装备，再点已占用的槽提取词条",
                        "Select bag gear, then a filled slot to extract",
                    ),
                    vec2(966., 440.),
                    17,
                    PAPER,
                    490.,
                );
                ui.text(
                    ui.tr(
                        "选择符石后点空槽镶嵌，等级不变，同类不叠加",
                        "Select rune then empty slot · no duplicates",
                    ),
                    vec2(966., 478.),
                    17,
                    MINT,
                    490.,
                );
                if let Some(i) = self.target {
                    let s = d.bag[i];
                    ui.text(
                        items::name(s.id, d.en),
                        vec2(966., 179.),
                        22,
                        crate::gear::COLORS[s.roll.grade as usize],
                        444.,
                    );
                    for (j, &m) in s.roll.mods.iter().enumerate().take(crate::gear::cap(s)) {
                        let text = if m == 0 {
                            ui.tr("空槽 · 镶嵌", "Empty · insert").into()
                        } else {
                            format!(
                                "{} · {}",
                                crate::gear::label(m, d.en),
                                ui.tr("提取", "Extract")
                            )
                        };
                        ui.button(rune_slot(j), &text, m > 0);
                    }
                }
                if let Some(j) = self.rune {
                    ui.text(
                        &format!(
                            "{} · {}",
                            items::name(274, d.en),
                            crate::gear::label(d.bag[j].roll.mods[0], d.en)
                        ),
                        vec2(966., 552.),
                        20,
                        GOLD,
                        475.,
                    );
                }
            } else {
                self.recipes(d, mode, ui)
            }
        }
        if self.confirm_clear && mode == Mode::Bag && d.rules.creative() {
            ui.text(
                ui.tr(
                    "将永久删除背包及快捷栏物品，保留穿戴装备。",
                    "Permanently clear bag and hotbar. Worn gear stays.",
                ),
                vec2(640., 664.),
                18,
                ERROR,
                1000.,
            );
            return;
        }
        let hint = if matches!(mode, Mode::Chest(_)) {
            ui.gesture(
                "Shift＋右键快速存取整组  /  左键选中后可拆半",
                "Shift+RMB to transfer a stack  /  Select to split",
                "点按选中后可拆半  /  长按时另一指按住屏幕，整组存取",
                "Tap to select and split  /  Hold a stack with a second finger down to transfer it",
            )
        } else {
            ui.gesture("右键拿整组或放一件 · 左键全放 · Shift＋右键穿戴", "RMB: pick stack / drop one · LMB: drop all · Shift+RMB: equip", "点按拿放整组 · 长按放一件 · 长按时另一指按住屏幕可穿戴", "Tap to move a stack · Hold to place one · Hold gear with a second finger down to equip")
        };
        let mut message = hint.to_owned();
        let mut color = MINT;
        if let Some((src, n)) = self.source {
            let s = src.get(d);
            message = format!(
                "{}  × {}    {}",
                items::name(s.id, d.en),
                n,
                ui.gesture(
                    "点击目标放置，右键逐个放",
                    "Click to place, right-click for one",
                    "点按放整组，长按放一件",
                    "Tap to place all, hold to place one"
                )
            );
            color = GOLD;
            ui.button(half(), ui.tr("拆半", "Split"), true);
            ui.button(cancel(), ui.tr("取消", "Cancel"), false);
            // 保留源格作为撤销依据，光标只显示当前准备放下的数量。
            let pos = ui.cursor + vec2(19., 17.);
            ui.icon(s.id, pos, 38.);
            if n > 1 {
                let badge = rect(pos.x - 1., pos.y + 4., 31., 18.);
                ui.boxy(badge, DEEP);
                ui.text(&n.to_string(), badge.center(), 14, PAPER, 27.);
            }
        } else if let Some((s, anchor)) = self.hovered(d, mode, ui.cursor) {
            // 操作通知只占底栏，不延迟详情。搬运时保留原本的鼠标图标。
            if crate::gear::unique(s.id) {
                tooltip::draw(d, ui, s, anchor);
            }
            if self
                .notice
                .as_ref()
                .is_none_or(|(_, _, t)| t.elapsed().as_secs_f32() >= 1.75)
            {
                let (title, info) = crate::catalog::describe(s, d);
                ui.text(
                    &title,
                    vec2(640., 653.),
                    15,
                    if s.n > 0 && crate::gear::unique(s.id) {
                        crate::gear::COLORS[s.roll.grade as usize]
                    } else {
                        GOLD
                    },
                    920.,
                );
                ui.text(&info, vec2(640., 675.), 14, PAPER, 920.);
                return;
            }
        }
        if let Some((text, ok, start)) = &self.notice
            && start.elapsed().as_secs_f32() < 1.75
        {
            message = text.clone();
            color = if *ok { GOLD } else { ERROR }
        }
        let x = if self.source.is_some() { 518. } else { 640. };
        // 触控版左下角留给取样按钮，右侧仍避开拆半和取消。
        let pad = if crate::ui::touch_hints() { 256. } else { 99. };
        ui.text(&message, vec2(x, 664.), 18, color, x * 2. - pad);
    }
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
}
fn panel() -> Rect {
    rect(18., 16., 1244., 688.)
}
fn close() -> Rect {
    rect(1116., 31., 124., 43.)
}
fn half() -> Rect {
    rect(1008., 645., 105., 39.)
}
fn cancel() -> Rect {
    rect(1123., 645., 110., 39.)
}
fn prev() -> Rect {
    rect(712., 566., 132., 42.)
}
fn next() -> Rect {
    rect(1091., 566., 132., 42.)
}
const ROWS: usize = 6;
fn row(i: usize) -> Rect {
    rect(712., 134. + 71. * i as f32, 511., 65.)
}

/// 同类优先合并、异类整组交换；双向都合法才提交，不能把材料反向换进装备格。
fn transfer(d: &mut Island, src: Cell, dst: Cell, n: u32) -> u32 {
    let mut a = src.get(d);
    let mut b = dst.get(d);
    if src == dst || n == 0 || a.n == 0 {
        return 0;
    }
    let n = n.min(a.n);
    let moved = if b.n == 0 || a.id == b.id && !crate::gear::unique(a.id) {
        let moved = n.min(dst.limit(a.id).saturating_sub(b.n));
        if moved == 0 {
            return 0;
        }
        // 整件复制保留词条和重铸次数，堆叠时只累加数量。
        b = Stack {
            n: b.n + moved,
            ..a
        };
        a.n -= moved;
        moved
    } else {
        if n != a.n || dst.limit(a.id) < n || src.limit(b.id) < b.n {
            return 0;
        }
        std::mem::swap(&mut a, &mut b);
        n
    };
    src.set(d, a);
    dst.set(d, b);
    moved
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Inventory {
    #[serde(skip)]
    search: Search,
    #[serde(default)]
    confirm_clear: bool,
    category: usize,
    forge: bool,
    pub sheet: bool,
    target: Option<usize>,
    rune: Option<usize>,
    source: Option<(Cell, u32)>,
    // 只记录点选时的快照，队友换掉箱格后不能误取替换物。
    #[serde(skip)]
    expected: Option<Stack>,
    dragging: bool,
    page: usize,
    // 联机访客与房主共用岛屿时钟，提示随面板一起同步。
    #[serde(default)]
    stove_note: Option<(String, f32)>,
    // 不依赖窗口时钟，纯逻辑测试也可调用 update。
    #[serde(skip)]
    notice: Option<(String, bool, std::time::Instant)>,
}
fn tr(en: bool, zh: &'static str, english: &'static str) -> &'static str {
    if en { english } else { zh }
}
impl Inventory {
    pub fn preview_search(&mut self, query: &str) {
        *self = Self {
            search: Search::new(query),
            ..Default::default()
        };
    }
    pub fn search_input(&mut self, d: &Island, mode: Mode, c: &mut Controls, guest: bool) {
        if mode != Mode::Bag || !d.rules.creative() || self.sheet {
            return;
        }
        if self.search.input(SEARCH, c) {
            self.page = 0;
        }
        if guest {
            self.guest_catalog(d, c);
        }
    }
    // 访客的分页、分类和搜索均在本地即时显示。只提交实际命中的物品编号；
    // 房主按自己的规则和目录重新取配方，不接受客户端指定的消耗或数量。
    fn guest_catalog(&mut self, d: &Island, c: &mut Controls) {
        if c.pressed
            && let Some(i) = (0..9).find(|&i| group_rect(i).contains(c.pointer))
        {
            self.page = 0;
            self.category = i;
        } else if (c.pressed || c.middle_pressed) && (0..ROWS).any(|i| row(i).contains(c.pointer)) {
            c.creative_item = self.hovered(d, Mode::Bag, c.pointer).map(|(s, _)| s.id);
            c.pressed &= c.creative_item.is_some();
            c.middle_pressed &= c.creative_item.is_some();
            c.wheel = 0.;
        } else if c.pressed || c.wheel != 0. {
            self.navigate(c, self.visible(d, Mode::Bag).len());
        }
    }
    pub fn keep_catalog(&mut self, old: &mut Self) {
        self.search = std::mem::take(&mut old.search);
        self.page = old.page;
        self.category = old.category;
    }
    fn navigate(&mut self, c: &Controls, count: usize) -> bool {
        if c.wheel > 0. || c.pressed && prev().contains(c.pointer) {
            self.page = self.page.saturating_sub(1);
        } else if c.wheel < 0. || c.pressed && next().contains(c.pointer) {
            self.page = (self.page + 1).min(count.saturating_sub(1) / ROWS);
        } else {
            return false;
        }
        true
    }
    pub fn preview_forge(&mut self, d: &Island) {
        self.forge = true;
        self.target = d.bag.iter().position(|s| crate::gear::weapon(s.id));
    }
    fn note(&mut self, s: &str, ok: bool) {
        self.notice = Some((s.into(), ok, std::time::Instant::now()))
    }
    fn clear(&mut self) {
        self.source = None;
        self.expected = None;
        self.dragging = false;
        self.notice = None
    }
    fn drop_at(&mut self, d: &mut Island, dst: Cell, single: bool) {
        let Some((src, n)) = self.source else { return };
        if src == dst {
            self.clear();
            return;
        }
        let moved = transfer(d, src, dst, if single { 1 } else { n });
        if moved == 0 {
            self.note(
                tr(
                    d.en,
                    "位置不匹配或堆叠已满",
                    "Incompatible slot or full stack",
                ),
                false,
            );
            return;
        }
        self.clear();
        if moved < n {
            self.expected = Some(src.get(d));
            self.source = Some((src, n - moved))
        }
    }
    fn quick(&mut self, d: &mut Island, mode: Mode, src: Cell) {
        let s = src.get(d);
        if s.n == 0 {
            return;
        }
        self.clear();
        let ok = match (src, mode) {
            (Cell::Bag(_), Mode::Chest(k)) => items::put(&mut d.world.built[k].chest, s),
            (Cell::Chest(..) | Cell::Gear(_), _) => items::put(&mut d.bag, s),
            (Cell::Bag(_), _) => {
                if let Some(i) = items::slot(s.id) {
                    // 从同一堆中穿戴一件，旧装备优先回背包；没有空位时整笔回滚。
                    let old = d.gear[i];
                    let mut bag = d.bag.clone();
                    let Cell::Bag(j) = src else { unreachable!() };
                    bag[j].n -= 1;
                    if bag[j].n == 0 {
                        bag[j] = Stack::default()
                    }
                    if old.n == 0 || items::put(&mut bag, old) {
                        d.bag = bag;
                        d.gear[i] = Stack { n: 1, ..s };
                        return;
                    }
                    false
                } else {
                    self.source = Some((src, s.n.div_ceil(2)));
                    return;
                }
            }
        };
        if ok {
            src.set(d, Stack::default())
        } else {
            self.note(tr(d.en, "没有足够的空位", "Not enough space"), false)
        }
    }
    pub fn update(&mut self, d: &mut Island, mode: Mode, c: &Controls) -> bool {
        if d.spirit {
            return true;
        }
        if let Mode::Machine(i) = mode {
            return crate::industry::panel::update(d, i, c);
        }
        if let Mode::Trade(i, n) = mode {
            return crate::village::update(d, c, i, n, &mut self.page);
        }
        if let Mode::Sleep(i) = mode {
            return crate::rest::input(d, i, c);
        }
        if matches!(mode, Mode::Kitchen(_) | Mode::Oven(_)) {
            if c.back
                || c.bag
                || c.pack
                || c.pressed && crate::kitchen::close().contains(c.pointer)
                || !crate::kitchen::active(d, mode)
            {
                return true;
            }
            if let Some(msg) = crate::kitchen::input(d, mode, &mut self.page, c) {
                self.stove_note = Some((msg, d.time + 1.6));
            }
            return false;
        }
        if let Mode::Waystone(i) = mode {
            return crate::travel::update(d, c, i, &mut self.page);
        }
        let p = c.pointer;
        if c.back || c.bag || c.pack || c.pressed && (!panel().contains(p) || close().contains(p)) {
            return true;
        }
        if let Mode::Chest(k) = mode
            && d.world
                .built
                .get(k)
                .is_none_or(|s| s.id != 8 || s.chest.len() != 100)
        {
            return true;
        }
        if c.middle_pressed && d.rules.creative() {
            let hovered = if let Some(id) = c.creative_item {
                (mode == Mode::Bag
                    && (0..ROWS).any(|i| row(i).contains(p))
                    && Search::default().ids().any(|k| k == id))
                .then_some(Stack {
                    id,
                    ..Default::default()
                })
            } else {
                self.hovered(d, mode, c.pointer).map(|(s, _)| s)
            };
            if let Some(s) = hovered {
                self.clear();
                if !crate::game::sample::copy(d, s, c.shift) {
                    self.note(tr(d.en, "背包空间不足", "Bag full"), false);
                }
            }
            return false;
        }
        if self.clear_input(d, mode, c) {
            return false;
        }
        if let Some((src, _)) = self.source
            && let Some(old) = self.expected
            && src.get(d) != old
        {
            self.clear();
            self.note(
                tr(
                    d.en,
                    "物品已变化，请重新选取",
                    "Stack changed. Select it again.",
                ),
                false,
            );
            return false;
        }
        if mode == Mode::Bag
            && d.rules.creative()
            && !self.sheet
            && c.pressed
            && let Some(i) = (0..9).find(|&i| group_rect(i).contains(p))
        {
            self.clear();
            self.page = 0;
            self.category = i;
            return false;
        }
        if mode == Mode::Bench
            && c.pressed
            && let Some(i) = (0..7).find(|&i| filter_rect(i).contains(p))
        {
            self.clear();
            self.page = 0;
            self.category = i;
            return false;
        }
        if mode == Mode::Bag && c.pressed && forge_tab().contains(p) {
            self.clear();
            self.sheet = !self.sheet;
            return false;
        }
        if mode == Mode::Furnace && c.pressed && forge_tab().contains(p) {
            self.clear();
            self.forge = !self.forge;
            self.target = None;
            self.rune = None;
            return false;
        }
        if self.forge {
            if c.pressed {
                if let Some(Cell::Bag(i)) = Cell::at(mode, p) {
                    let s = d.bag[i];
                    if s.n > 0 && crate::gear::equipment(s.id) {
                        self.target = Some(i);
                    } else if s.id == 274 {
                        self.rune = Some(i);
                    }
                    self.notice = None;
                } else if let Some(i) = self.target
                    && let Some(j) =
                        (0..crate::gear::cap(d.bag[i])).find(|&j| rune_slot(j).contains(p))
                {
                    let rune = if d.bag[i].roll.mods[j] == 0 {
                        self.rune
                    } else {
                        None
                    };
                    if crate::gear::forge(&mut d.bag, i, j, rune) {
                        self.rune = None;
                        self.note(tr(d.en, "词条已转移", "Transferred"), true);
                    } else {
                        self.note(
                            tr(
                                d.en,
                                "检查背包空位、符石选择和重复词条",
                                "Check free space, rune and duplicate effects",
                            ),
                            false,
                        );
                    }
                }
            }
            return false;
        }
        if let Some(i) = c.hot {
            d.selected = i.min(7)
        }
        // 快捷栏保留玩家指定的顺序，整理只移动完整栈，避免合并有独立词条的装备。
        if c.pressed && SORT.contains(p) {
            self.clear();
            d.bag[..56]
                .sort_by_key(|s| (s.n == 0, creative_group(s.id), s.id, std::cmp::Reverse(s.n)));
            return false;
        }
        let target = Cell::at(mode, p);
        if c.eat
            && self.source.is_none()
            && let Some(Cell::Bag(i)) = target
        {
            crate::food::eat(d, i);
            return false;
        }
        if self.dragging && !c.held {
            self.dragging = false;
            if let Some(dst) = target
                && self.source.is_some_and(|(src, _)| src != dst)
            {
                self.drop_at(d, dst, false);
                return false;
            }
        }
        if c.right {
            if let Some(dst) = target {
                if self.source.is_some() {
                    self.drop_at(d, dst, true)
                } else {
                    if !c.shift && matches!(dst, Cell::Bag(_)) {
                        let s = dst.get(d);
                        if s.n > 0 {
                            self.clear();
                            self.expected = Some(s);
                            self.source = Some((dst, s.n));
                        }
                    } else {
                        self.quick(d, mode, dst)
                    }
                }
            } else {
                self.clear()
            }
            return false;
        }
        if c.pressed {
            if let Some(dst) = target {
                if self.source.is_some() {
                    self.drop_at(d, dst, false)
                } else {
                    self.clear();
                    let s = dst.get(d);
                    if let Cell::Bag(i) = dst
                        && i >= 56
                    {
                        d.selected = i - 56
                    }
                    if s.n > 0 {
                        self.expected = Some(s);
                        self.source = Some((dst, s.n));
                        self.dragging = c.held
                    }
                }
                return false;
            }
            if self.source.is_some() {
                if half().contains(p) {
                    if let Some((_, n)) = &mut self.source {
                        *n = n.div_ceil(2)
                    }
                    self.notice = None
                } else {
                    self.clear()
                }
                return false;
            }
        }
        if self.sheet {
            return false;
        }
        if (c.wheel != 0. && panel().contains(p)) || c.pressed {
            let recipes = self.visible(d, mode);
            if !self.navigate(c, recipes.len())
                && c.pressed
                && let Some(i) = (0..ROWS).find(|&i| row(i).contains(p))
                && let Some(r) = match c.creative_item {
                    Some(id) if mode == Mode::Bag && d.rules.creative() => {
                        recipes.iter().find(|r| r.out == id)
                    }
                    Some(_) => None,
                    None => recipes.get(self.page * ROWS + i),
                }
            {
                if creative::transaction(d, r).make(&mut d.bag) {
                    self.note(&format!("+ {} × {}", items::name(r.out, d.en), r.n), true)
                } else if d.rules.creative() {
                    self.note(tr(d.en, "背包已满", "Bag full"), false);
                } else {
                    self.note(
                        tr(
                            d.en,
                            "材料不足或背包已满",
                            "Missing ingredients or bag full",
                        ),
                        false,
                    )
                }
            }
        }
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft::Site;
    fn click(p: Vec2) -> Controls {
        Controls {
            pointer: p,
            pressed: true,
            ..Default::default()
        }
    }
    #[test]
    fn split_merge_drag_and_cancel() {
        let mut d = Island::default();
        let mut inv = Inventory::default();
        let a = Cell::Bag(0);
        let b = Cell::Bag(1);
        a.set(
            &mut d,
            Stack {
                id: 7,
                n: 11,
                ..Default::default()
            },
        );
        b.set(
            &mut d,
            Stack {
                id: 7,
                n: 98,
                ..Default::default()
            },
        );
        inv.update(
            &mut d,
            Mode::Bag,
            &Controls {
                right: true,
                pointer: a.rect().center(),
                ..Default::default()
            },
        );
        assert_eq!(inv.source, Some((a, 11)));
        assert_eq!(a.get(&d).n, 11);
        inv.update(&mut d, Mode::Bag, &click(b.rect().center()));
        assert_eq!(inv.source, Some((a, 9)));
        assert_eq!(b.get(&d).n, 100);
        assert!(inv.update(
            &mut d,
            Mode::Bag,
            &Controls {
                back: true,
                ..Default::default()
            }
        ));
        assert_eq!(items::count(&d.bag, 7), 109);
        let mut inv = Inventory::default();
        let mut press = click(a.rect().center());
        press.held = true;
        inv.update(&mut d, Mode::Bag, &press);
        inv.update(
            &mut d,
            Mode::Bag,
            &Controls {
                pointer: Cell::Bag(56).rect().center(),
                ..Default::default()
            },
        );
        assert_eq!(d.bag[56].n, 9);
        assert_eq!(a.get(&d).n, 0);
    }
    #[test]
    fn worn_items_cannot_swap_with_material() {
        let mut d = Island::default();
        let mut inv = Inventory::default();
        d.bag[0] = Stack {
            id: 40,
            n: 2,
            ..Default::default()
        };
        d.bag[1] = Stack {
            id: 1,
            n: 1,
            ..Default::default()
        };
        d.gear[0] = Stack {
            id: 44,
            n: 1,
            ..Default::default()
        };
        inv.quick(&mut d, Mode::Bag, Cell::Bag(0));
        assert_eq!(
            d.gear[0],
            Stack {
                id: 40,
                n: 1,
                ..Default::default()
            }
        );
        assert_eq!(items::count(&d.bag, 44), 1);
        assert_eq!(transfer(&mut d, Cell::Gear(0), Cell::Bag(1), 1), 0);
        assert_eq!(transfer(&mut d, Cell::Bag(0), Cell::Gear(1), 1), 0);
        assert_eq!(transfer(&mut d, Cell::Gear(0), Cell::Bag(0), 1), 1);
        assert_eq!(d.bag[0].n, 1);
        assert_eq!(d.gear[0].n, 1);
    }
    #[test]
    fn chest_transfer_is_atomic_and_isolated() {
        let mut d = Island::default();
        let mut inv = Inventory::default();
        for _ in 0..2 {
            d.world.built.push(Site {
                p: Vec2::ZERO,
                id: 8,
                since: 0.,
                vertical: false,
                chest: vec![
                    Stack {
                        id: 1,
                        n: 100,
                        ..Default::default()
                    };
                    100
                ],
            })
        }
        d.bag[0] = Stack {
            id: 0,
            n: 80,
            ..Default::default()
        };
        inv.quick(&mut d, Mode::Chest(1), Cell::Bag(0));
        assert_eq!(d.bag[0].n, 80);
        d.world.built[1].chest[99] = Stack::default();
        inv.quick(&mut d, Mode::Chest(1), Cell::Bag(0));
        assert_eq!(d.bag[0].n, 0);
        assert_eq!(d.world.built[0].chest[99].n, 100);
        assert_eq!(d.world.built[1].chest[99].n, 80);
        inv.quick(&mut d, Mode::Chest(1), Cell::Chest(1, 99));
        assert_eq!(d.bag[0].n, 80);
    }
    #[test]
    fn station_pages_and_hitboxes() {
        for m in [Mode::Bag, Mode::Furnace] {
            assert!(m.recipes().iter().all(|r| items::tier(r.out) == 0))
        }
        let mut d = Island::default();
        let mut inv = Inventory::default();
        inv.update(&mut d, Mode::Furnace, &click(next().center()));
        assert_eq!(inv.page, 1);
        let recipe = &Mode::Furnace.recipes()[ROWS];
        for &(id, n) in &recipe.cost {
            assert!(items::add(&mut d.bag, id, n))
        }
        inv.update(&mut d, Mode::Furnace, &click(row(0).center()));
        assert_eq!(items::count(&d.bag, recipe.out), 1);
        for s in (0..64)
            .map(Cell::Bag)
            .chain((0..7).map(Cell::Gear))
            .chain((0..100).map(|i| Cell::Chest(0, i)))
        {
            assert_eq!(Cell::at(Mode::Chest(0), s.rect().center()), Some(s))
        }
    }
}

#[test]
fn changed_chest_cancels_drag() {
    let mut d = Island::default();
    d.world.nodes.clear();
    assert!(d.world.place(8, d.player, 0.));
    let mut inv = Inventory::default();
    let src = Cell::Chest(0, 0);
    src.set(
        &mut d,
        Stack {
            id: 25,
            n: 3,
            ..Default::default()
        },
    );
    let pick = Controls {
        pressed: true,
        pointer: src.rect().center(),
        ..Default::default()
    };
    inv.update(&mut d, Mode::Chest(0), &pick);
    assert!(inv.source.is_some());
    src.set(
        &mut d,
        Stack {
            id: 0,
            n: 3,
            ..Default::default()
        },
    );
    inv.update(
        &mut d,
        Mode::Chest(0),
        &Controls {
            pointer: Cell::Bag(0).rect().center(),
            ..pick
        },
    );
    assert!(inv.source.is_none());
    assert_eq!(src.get(&d).n, 3);
    assert_eq!(d.bag[0].n, 0);
}

#[test]
fn creative_catalog_creates_valid_stacks_and_requires_no_costs() {
    let mut d = Island {
        id: 7,
        name: "Cloud".into(),
        rules: crate::rules::Mode::Creative,
        ..Default::default()
    };
    let mut inv = Inventory::default();
    for m in [Mode::Bag, Mode::Kitchen(0), Mode::Bench, Mode::Furnace] {
        let list = inv.visible(&d, m);
        if m == Mode::Bag {
            assert_eq!(list.len(), items::LIMIT - 5);
        }
        for r in list {
            d.bag.fill(Default::default());
            assert_eq!(r.cost.is_empty(), m == Mode::Bag);
            assert!(creative::transaction(&d, &r).make(&mut d.bag));
            assert!(crate::save::valid(&d), "invalid item {}", r.out);
        }
    }
    let click = |r: Rect| Controls {
        pressed: true,
        pointer: r.center(),
        ..Default::default()
    };
    inv.update(&mut d, Mode::Bag, &click(group_rect(1)));
    let id = inv.visible(&d, Mode::Bag)[0].out;
    inv.update(&mut d, Mode::Bag, &click(row(0)));
    assert_eq!(items::count(&d.bag, id), 1);
}

#[test]
fn bag_right_click_stack_then_single_left_rest_and_sort() {
    let mut d = Island::default();
    let mut inv = Inventory::default();
    let src = Cell::Bag(9);
    src.set(
        &mut d,
        Stack {
            id: 5,
            n: 34,
            ..Default::default()
        },
    );
    let button = |i, r: bool| Controls {
        right: r,
        pressed: !r,
        pointer: Cell::Bag(i).rect().center(),
        ..Default::default()
    };
    inv.update(&mut d, Mode::Bag, &button(9, true));
    assert_eq!(inv.displayed(src, src.get(&d)).n, 0);
    assert_eq!(src.get(&d).n, 34);
    assert!(inv.hovered(&d, Mode::Bag, src.rect().center()).is_none());
    for c in [button(2, true), button(2, true), button(4, false)] {
        inv.update(&mut d, Mode::Bag, &c);
    }
    assert_eq!((d.bag[2].n, d.bag[4].n, d.bag[9].n), (2, 32, 0));
    d.bag[17] = Stack {
        id: 61,
        n: 3,
        ..Default::default()
    };
    let bar = d.bag[56..].to_vec();
    inv.update(
        &mut d,
        Mode::Bag,
        &Controls {
            pressed: true,
            pointer: SORT.center(),
            ..Default::default()
        },
    );
    assert_eq!(d.bag[0].id, 61);
    assert_eq!((d.bag[1].n, d.bag[2].n), (32, 2));
    assert_eq!(&d.bag[56..], bar);
    d.rules = crate::rules::Mode::Creative;
    inv.update(
        &mut d,
        Mode::Bag,
        &Controls {
            pointer: Cell::Bag(0).rect().center(),
            shift: true,
            middle_pressed: true,
            ..Default::default()
        },
    );
    assert_eq!(items::count(&d.bag, 61), 103);
}
