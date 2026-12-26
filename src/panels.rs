//! 模态页只消费已经换算成 1280 × 720 的输入；切换场景、写盘和改变窗口均交给主循环。
use crate::{
    input::Controls,
    save::{Entry, Island, backup::Notice},
    ui::Ui,
};
use macroquad::prelude::*;
use std::cell::OnceCell;
pub(crate) mod keyboard;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Settings,
    Help,
    Saves,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    None,
    Close,
    Apply,
    Keys,
    Sizes,
    Save,
    Load(u64),
    Delete(u64),
    Import,
    Export(u64),
    OpenFolder(Option<u64>),
    Route(bool),
    New,
    Help,
}
#[derive(Default)]
pub struct Panels {
    pub book: crate::handbook::Book,
    sheet: usize,
    pub selected: Option<u64>,
    pub error: bool,
    notice: Option<Notice>,
    pub(crate) pending: Option<Event>,
    // 避免单元测试或无窗口逻辑初始化时访问图形设备。
    portraits: OnceCell<Texture2D>,
}
const BOARD: u32 = 0x174651;
const TEAL: u32 = 0x216171;
const NAVY: u32 = 0x0e303d;
const PAPER: u32 = 0xfff3d3;
const MINT: u32 = 0x96e7cb;
const GOLD: u32 = 0xffcd69;
const ROWS: usize = 5;
const SETTINGS: usize = 12;
const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
const FRAME: Rect = rect(144., 46., 992., 628.);
const FOLDER:Rect=rect(781.,68.,189.,44.);
const CLOSE: Rect = rect(984., 68., 124., 44.);
const HELP: Rect = rect(874., 600., 234., 48.);
const SAVE: Rect = rect(640., 600., 222., 48.);
const PREV: Rect = rect(172., 600., 72., 48.);
const NEXT: Rect = rect(323., 600., 72., 48.);
const IMPORT: Rect = rect(409., 600., 112., 48.);
const EXPORT: Rect = rect(530., 600., 112., 48.);
const DELETE: Rect = rect(656., 600., 100., 48.);
const LOAD: Rect = rect(765., 600., 114., 48.);
const NEW: Rect = rect(888., 600., 220., 48.);
const CANCEL: Rect = rect(408., 392., 222., 50.);
const ACCEPT: Rect = rect(650., 392., 222., 50.);
use crate::input::SIZES;
fn center(r: Rect) -> Vec2 {
    vec2(r.x + r.w * 0.5, r.y + r.h * 0.5)
}
fn slot(i: usize) -> Rect {
    rect(172., 137. + i as f32 * 77., 936., 71.)
}
fn settings_click(d: &mut Island, c: &Controls, mobile: bool) -> Event {
    let hit = |r: Rect| c.pressed && r.contains(c.pointer);
    if !mobile && hit(option(2, 1)) {
        return Event::Sizes;
    }
    if !mobile && hit(SAVE) {
        return Event::Keys;
    }
    if hit(HELP) {
        return Event::Help;
    }
    for i in 0..SETTINGS {
        if mobile && matches!(i, 1 | 2) {
            continue;
        }
        for j in 0..choices(i) {
            if hit(option(i, j)) && if i == 2 { j != 1 } else { j != active(d, i) } {
                choose(d, i, j);
                return Event::Apply;
            }
        }
    }
    Event::None
}
fn setting(i: usize) -> Rect {
    rect(172., 128. + i as f32 * 39., 936., 37.)
}
fn choices(i: usize) -> usize {
    if i == 7 {
        5
    } else if matches!(i, 2 | 10 | 11) {
        3
    } else {
        2
    }
}
fn option(i: usize, j: usize) -> Rect {
    let w = 516. / choices(i) as f32;
    rect(584. + j as f32 * w, setting(i).y + 2., w - 8., 33.)
}
fn active(d: &Island, i: usize) -> usize {
    let s = &d.settings;
    match i {
        0 => d.en as usize,
        1 => s.fullscreen as usize,
        2 => s.size,
        3 => !d.mute as usize,
        4 => s.follow as usize,
        5 => s.show_map as usize,
        7 => s.music as usize,
        8 => s.snap as usize,
        9 => s.show_grid as usize,
        10 => s.ui_scale as usize,
        11 => s.view_range as usize,
        _ => s.autosave as usize,
    }
}
fn choose(d: &mut Island, i: usize, j: usize) {
    let s = &mut d.settings;
    let on = j == 1;
    match i {
        0 => d.en = on,
        1 => s.fullscreen = on,
        2 => s.size = (s.size + SIZES.len() + j - 1) % SIZES.len(),
        3 => d.mute = !on,
        4 => s.follow = on,
        5 => s.show_map = on,
        7 => s.music = j as u8,
        8 => s.snap = on,
        9 => s.show_grid = on,
        10 => s.ui_scale = j as u8,
        11 => s.view_range = j as u8,
        _ => s.autosave = on,
    }
}
fn last(count: usize) -> usize {
    count.saturating_sub(1) / ROWS
}

impl Panels {
    pub fn transfer(&mut self, notice: Notice, entries: &[Entry]) {
        self.error = false;
        self.notice = Some(notice);
        if let Some(id) = notice.imported()
            && let Some(index) = entries.iter().position(|e| e.id == id)
        {
            self.sheet = index / ROWS;
            self.selected = Some(id);
        }
    }
    pub fn update(&mut self, page: Page, d: &mut Island, entries: &[Entry], c: &Controls) -> Event {
        let hit = |r: Rect| c.pressed && r.contains(c.pointer);
        if page != Page::Saves {
            self.selected = None;
            self.pending = None;
        }
        if let Some(request) = self.pending {
            if hit(ACCEPT) {
                self.pending = None;
                return request;
            }
            if c.back || c.right || hit(CANCEL) {
                self.pending = None;
            }
            return Event::None;
        }
        if c.back || c.right || hit(CLOSE) || (c.pressed && !FRAME.contains(c.pointer)) {
            return Event::Close;
        }
        if c.help && page != Page::Saves {
            return if page == Page::Help {
                Event::Close
            } else {
                Event::Help
            };
        }
        if c.save && d.id != 0 {
            return Event::Save;
        }
        match page {
            Page::Settings => return settings_click(d, c, crate::ui::touch_hints()),
            Page::Saves => {
                if c.pressed || c.wheel != 0. {
                    self.notice = None;
                    self.error = false;
                }
                if hit(FOLDER){return Event::OpenFolder(self.selected.filter(|id|entries.iter().any(|e| e.id==*id)));}
                if hit(IMPORT) {
                    return Event::Import;
                }
                let end = last(entries.len());
                self.sheet = self.sheet.min(end);
                if c.wheel > 0. || hit(PREV) {
                    self.selected = None;
                    self.sheet = self.sheet.saturating_sub(1);
                } else if c.wheel < 0. || hit(NEXT) {
                    self.selected = None;
                    self.sheet = (self.sheet + 1).min(end);
                } else if let Some(id) = self
                    .selected
                    .filter(|id| entries.iter().any(|e| e.id == *id))
                    && (hit(DELETE) || hit(LOAD) || hit(EXPORT))
                {
                    if hit(EXPORT) {
                        return Event::Export(id);
                    }
                    if hit(DELETE) {
                        self.pending = Some(Event::Delete(id));
                    } else {
                        return Event::Load(id);
                    }
                } else if hit(NEW) {
                    self.selected = None;
                    return Event::New;
                } else if c.pressed {
                    for (i, e) in entries
                        .iter()
                        .skip(self.sheet * ROWS)
                        .take(ROWS)
                        .enumerate()
                    {
                        if hit(slot(i)) {
                            self.selected = Some(e.id);
                            self.error = false;
                            return Event::None;
                        }
                    }
                }
            }
            Page::Help => {
                if let Some(outer) = self.book.route_click(d, c) {
                    return Event::Route(outer);
                }
                self.book.update(c)
            }
        }
        Event::None
    }
    pub fn draw(&self, page: Page, d: &Island, entries: &[Entry], ui: &Ui<'_>) {
        let (icon, title, sub) = match page {
            Page::Settings => (
                52,
                ui.tr("游戏设置", "Settings"),
                ui.tr("更改即时生效", "Changes take effect immediately"),
            ),
            Page::Help if self.book.tab == 5 => (
                26,
                ui.tr("岛民手册", "Island guide"),
                ui.tr(
                    "战斗指南  ·  点选章节，翻页阅读",
                    "Combat guide  ·  Select a chapter to read",
                ),
            ),
            Page::Help => (
                26,
                ui.tr("岛民手册", "Island guide"),
                ui.gesture(
                    "Esc  关闭手册",
                    "Esc  Close guide",
                    "点按卡片查看物品",
                    "Tap cards to view items",
                ),
            ),
            Page::Saves => (
                60,
                ui.tr("我的岛屿", "My islands"),
                match self.notice {
                    Some(Notice::Cancelled) => {
                        ui.tr("已取消，存档未更改", "Cancelled. No changes made.")
                    }
                    Some(Notice::Exported) => ui.tr(
                        "已导出整座岛屿与所有角色",
                        "Island and all characters exported",
                    ),
                    Some(Notice::Imported(_)) => {
                        ui.tr("已导入并选中存档", "Island imported and selected")
                    }
                    Some(Notice::Copied(_)) => ui.tr(
                        "编号已占用，已导入为副本，原档不变",
                        "Imported as a copy. Original unchanged.",
                    ),
                    Some(Notice::Invalid) => ui.tr(
                        "存档无效，请使用本版本导出的 ZIP",
                        "Invalid save. Use a ZIP from this version.",
                    ),
                    Some(Notice::FileError) => ui.tr(
                        "文件操作失败，请检查路径和权限",
                        "Check the file path and permissions",
                    ),
                    None if self.error => ui.tr("文件操作失败", "File error"),
                    None if self.selected.is_some()=>ui.tr("选中后可加载或导出","Load or export the selected save"),
                    None=>ui.tr("请选择存档，或导入 ZIP","Select a save or import a ZIP"),
                },
            ),
        };
        shade();
        ui.boxy(FRAME, BOARD);
        ui.icon(icon, vec2(204., 90.), 52.);
        ui.text(title, vec2(326., 90.), 30, GOLD, 180.);
        if page==Page::Saves {
            ui.text(sub,vec2(596.,90.),17,MINT,345.);
            ui.button(FOLDER,ui.tr("打开存档位置","Open save folder"),false);
        }else if page != Page::Help || !self.book.searchable() {
            ui.text(sub, vec2(710., 90.), 18, MINT, 488.);
        }
        ui.button(
            CLOSE,
            if page == Page::Saves {
                ui.tr("返回首页", "Title")
            } else {
                ui.tr("关闭", "Close")
            },
            false,
        );
        draw_rectangle(172., 127., 936., 3., Color::from_hex(NAVY));
        match page {
            Page::Settings => settings(d, ui),
            Page::Help => {
                self.book.draw(d, ui);
                if self.book.tab == 0 {
                    help(d, ui);
                }
            }
            Page::Saves => self.saves(d, entries, ui),
        }
    }
    fn saves(&self, _d: &Island, entries: &[Entry], ui: &Ui<'_>) {
        let end = last(entries.len());
        let sheet = self.sheet.min(end);
        if entries.is_empty() {
            ui.icon(26, vec2(640., 302.), 116.);
            ui.text(
                ui.tr("还没有存档", "No saved islands yet"),
                vec2(640., 397.),
                28,
                GOLD,
                680.,
            );
            ui.text(
                ui.tr(
                    "选择「创建新存档」，带上所选角色登岛。",
                    "Choose New island to start with your selected character.",
                ),
                vec2(640., 445.),
                20,
                PAPER,
                800.,
            );
        }
        for (i, e) in entries.iter().skip(sheet * ROWS).take(ROWS).enumerate() {
            let r = slot(i);
            let y = center(r).y;
            let here = self.selected == Some(e.id);
            ui.boxy(
                r,
                if r.contains(ui.cursor) {
                    0x347889
                } else if here {
                    0x246d60
                } else {
                    TEAL
                },
            );
            let portrait = self.portraits.get_or_init(|| {
                let t =
                    Texture2D::from_file_with_format(include_bytes!("../assets/people.png"), None);
                t.set_filter(FilterMode::Nearest);
                t
            });
            let n = e.character.min(3);
            ui.boxy(
                rect(184., y - 32., 66., 64.),
                [0x8acdc1, 0xdfa076, 0xabc988, 0x94b1cb][n],
            );
            draw_texture_ex(
                portrait,
                193.,
                y - 30.,
                WHITE,
                DrawTextureParams {
                    source: Some(rect(0., n as f32 * 40., 32., 40.)),
                    dest_size: Some(vec2(48., 60.)),
                    ..Default::default()
                },
            );
            ui.text(&e.name, vec2(402., y - 11.), 21, PAPER, 276.);
            let s = e.time.max(0.) + 80.;
            let day = ((s / 240.) as u32).saturating_add(1);
            let minutes = (s.rem_euclid(240.) * 6.) as u32;
            let date = if ui.en {
                format!("Day {day}")
            } else {
                format!("第 {day} 天")
            };
            ui.text(
                &format!("{date}   {:02}:{:02}", minutes / 60, minutes % 60),
                vec2(666., y),
                19,
                MINT,
                214.,
            );
            let label = if e.spirit {
                ui.tr("灵魂 · 只读", "Spirit")
            } else {
                e.rules.name(ui.en)
            };
            ui.text(label, vec2(853., y), 18, GOLD, 142.);
            ui.text(
                &format!("{} {}", ui.tr("种子", "Seed"), e.seed),
                vec2(401., y + 17.),
                14,
                MINT,
                273.,
            );
            if here {
                ui.text(ui.tr("已选中", "Selected"), vec2(1008., y), 19, GOLD, 147.);
                draw_rectangle(r.x, r.y, 5., r.h, Color::from_hex(GOLD));
            }
        }
        if end > 0 {
            if sheet > 0 {
                ui.button(PREV, ui.tr("上一页", "Prev"), false);
            }
            if sheet < end {
                ui.button(NEXT, ui.tr("下一页", "Next"), false);
            }
            ui.text(
                &format!("{} / {}", sheet + 1, end + 1),
                vec2(283., 624.),
                18,
                PAPER,
                70.,
            );
        }
        ui.button(IMPORT, ui.tr("导入 ZIP", "Import ZIP"), false);
        let export = ui.tr("导出 ZIP", "Export ZIP");
        if self.selected.is_some() {
            ui.button(EXPORT, export, false);
            ui.button(DELETE, ui.tr("删除", "Delete"), false);
            ui.button(LOAD, ui.tr("加载", "Load"), true);
        } else {
            ui.boxy(EXPORT, NAVY);
            ui.text(export, center(EXPORT), 18, 0x7a9ca5, EXPORT.w - 14.);
        }
        ui.button(
            NEW,
            ui.tr("创建新存档", "New island"),
            self.selected.is_none(),
        );
        if let Some(Event::Delete(id)) = self.pending {
            shade();
            ui.boxy(rect(376., 240., 528., 232.), BOARD);
            let title = entries
                .iter()
                .find(|e| e.id == id)
                .map_or("", |e| e.name.as_str());
            ui.text(
                &format!("{}「{}」?", ui.tr("删除存档", "Delete "), title),
                vec2(640., 289.),
                27,
                GOLD,
                458.,
            );
            ui.text(
                ui.tr(
                    "将删除所有角色、岛屿和备份，无法撤销。",
                    "All characters and backups will be deleted.",
                ),
                vec2(640., 347.),
                18,
                PAPER,
                472.,
            );
            ui.button(CANCEL, ui.tr("取消", "Cancel"), false);
            ui.button(ACCEPT, ui.tr("确认删除", "Delete"), true);
        }
    }
}
fn shade() {
    crate::viewport::veil(Color::new(0.01, 0.08, 0.13, 0.64));
}
fn settings(d: &Island, ui: &Ui<'_>) {
    let names = [
        ui.tr("界面语言", "Language"),
        ui.gesture("显示模式", "Display mode", "屏幕显示", "Display"),
        ui.gesture("窗口分辨率", "Window resolution", "操作方式", "Controls"),
        ui.tr("游戏音效", "Sound effects"),
        ui.gesture(
            "右键拖动转向",
            "Steer with RMB drag",
            "长按拖动转向",
            "Hold and drag to steer",
        ),
        ui.tr("显示小地图", "Mini-map"),
        ui.tr("自动存档", "Auto-save"),
        ui.tr("背景音乐", "Music"),
        ui.tr("对齐网格", "Snap to grid"),
        ui.tr("显示网格", "Show grid"),
        ui.tr("界面缩放", "UI scale"),
        ui.tr("游戏视野", "World view"),
    ];
    for (i, name) in names.iter().enumerate() {
        let r = setting(i);
        ui.boxy(r, TEAL);
        let y = center(r).y;
        ui.text(&format!("{:02}", i + 1), vec2(210., y), 16, MINT, 44.);
        ui.text(name, vec2(395., y), 21, PAPER, 300.);
        // 手机上的显示参数由系统控制；说明行与点击过滤使用同一组索引。
        if crate::ui::touch_hints() && matches!(i, 1 | 2) {
            let note = if i == 1 {
                ui.tr("自动适配屏幕尺寸", "Fits your screen automatically")
            } else {
                ui.tr(
                    "左侧摇杆移动 · 右侧按钮操作",
                    "Left stick to move · Right buttons for actions",
                )
            };
            ui.text(note, vec2(838., y), 18, MINT, 494.);
            continue;
        }
        let options: &[&str] = match i {
            0 => &["简体中文", "English"],
            1 => &[ui.tr("窗口", "Windowed"), ui.tr("全屏", "Fullscreen")],
            2 => {
                let (w, h) = SIZES[d.settings.size];
                ui.button(option(2, 0), "<", false);
                ui.button(option(2, 1), &format!("{w} × {h}  ..."), true);
                ui.button(option(2, 2), ">", false);
                continue;
            }
            7 => &["0%", "25%", "50%", "75%", "100%"],
            11 => &[
                ui.tr("原视野", "Original"),
                ui.tr("宽广 1.25×", "Wide 1.25×"),
                ui.tr("辽阔 1.5×", "Far 1.5×"),
            ],
            10 => &[
                ui.tr("小", "Small"),
                ui.tr("中", "Medium"),
                ui.tr("大", "Large"),
            ],
            _ => &[ui.tr("关闭", "Off"), ui.tr("开启", "On")],
        };
        for (j, label) in options.iter().enumerate() {
            ui.button(option(i, j), label, j == active(d, i));
        }
    }
    ui.text(
        ui.gesture(
            "本机所有世界共享设置 · 分辨率仅影响窗口模式",
            "Shared across worlds · Resolution is windowed only",
            "本机所有世界共享设置 · 点「操作帮助」查看手势",
            "Shared across worlds · Tap Controls for gestures",
        ),
        vec2(398., 624.),
        17,
        MINT,
        440.,
    );
    if !crate::ui::touch_hints() {
        ui.button(SAVE, ui.tr("快捷键设置", "Key bindings"), true);
    }
    ui.button(HELP, ui.tr("操作帮助", "Controls"), true);
}
fn help(d: &Island, ui: &Ui<'_>) {
    use crate::input::Bind::*;
    let key = |a| d.settings.keys.label(a);
    let rows = [
        (key(Up), "移动键可在设置中修改", "Edit movement in Settings"),
        (key(Bag), "背包与随身制作", "Bag and crafting"),
        (key(Action), "按住拾取或收割", "Hold to gather or harvest"),
        (
            key(Eat),
            "吃选中或背包悬停的食物",
            "Eat selected or hovered food",
        ),
        (
            ui.tr("右键", "Right click"),
            "按住跟随鼠标，点目标交互",
            "Hold to move · click to interact",
        ),
        (
            ui.tr("左键", "Left click"),
            "普攻、采集、挖坑 · Alt＋右键放置",
            "Attack, gather, dig · Alt+RMB to build",
        ),
        (
            key(Journal),
            "鱼类图鉴 · 滚轮翻页",
            "Fish guide · scroll pages",
        ),
        (
            ui.tr("鱼竿", "Rod"),
            "左键点水抛竿，按住收线",
            "Click water · hold left to reel",
        ),
        (
            key(Normal),
            "普通攻击 · 弓向鼠标方向射击",
            "Attack · bows aim at cursor",
        ),
        (
            key(Heavy),
            "武器重击技能 · 可边走边用",
            "Weapon skill · usable on the move",
        ),
        (key(Map), "展开海图", "World map"),
        (key(Save), "保存当前岛屿", "Save island"),
        (
            key(Chat),
            "打开聊天 · 回车发送",
            "Open chat · Enter to send",
        ),
        (
            "Esc",
            "取消动作、关闭界面或设置",
            "Cancel, close or settings",
        ),
    ];
    // 与桌面共用两列七行的手册布局；触屏不展示虚拟键位。
    let rows = if crate::ui::touch_hints() {
        [
            (
                ui.tr("左摇杆", "Left stick"),
                "拖动摇杆移动角色",
                "Drag the stick to move",
            ),
            (
                ui.tr("点按", "Tap"),
                "主操作：攻击、采集或使用工具",
                "Attack, gather or use a tool",
            ),
            (
                ui.tr("长按", "Hold"),
                "次操作：交互、走近或拾取",
                "Interact, walk over or pick up",
            ),
            (
                ui.tr("右侧按钮", "Right buttons"),
                "按住普攻或重击，滑动瞄准",
                "Hold Attack or Heavy; drag to aim",
            ),
            (
                ui.tr("拾取", "Gather"),
                "按住拾取附近物品或收割作物",
                "Hold to gather or harvest nearby",
            ),
            (
                ui.tr("进食", "Eat"),
                "在底栏选好食物再进食",
                "Select food on the hotbar first",
            ),
            (
                ui.tr("背包", "Bag"),
                "点按移整组，长按取半或放一件",
                "Tap: stack · Hold: take half or place one",
            ),
            (
                ui.tr("更多", "More"),
                "展开后可保存、查看帮助",
                "Open to save or view help",
            ),
            (
                ui.tr("放置", "Place"),
                "更多中开启，按住拖动预览，松开放置",
                "More → Place, drag to preview, release to build",
            ),
            (
                ui.tr("强化", "Boost"),
                "在更多中开启，持工具点按回收",
                "More → Boost, tap with tool to recover",
            ),
            (
                ui.tr("海图", "Chart"),
                "更多中打开，单指拖动，双指缩放",
                "Open via More; drag and pinch to zoom",
            ),
            (
                ui.tr("标记", "Pins"),
                "选图形后长按放置，点按编辑",
                "Pick a shape, hold to pin, tap to edit",
            ),
            (
                ui.tr("钓鱼", "Fishing"),
                "点水抛竿，按住收线，冲刺时松开",
                "Tap water, hold Reel, release on surges",
            ),
            (
                ui.tr("图鉴", "Guide"),
                "查看鱼类，滑动翻页",
                "View fish; swipe to turn pages",
            ),
        ]
    } else if cfg!(target_os = "macos") {
        let mut mac = rows;
        mac[4] = (ui.tr("右键", "Right click"), "双指点按或 Ctrl＋点按交互，按住移动", "Two-finger or Ctrl-click · hold to move");
        mac[5] = (ui.tr("左键", "Left click"), "攻击、采集 · Option＋右键放置", "Attack, gather · Option+RMB to build");
        mac[6] = (key(Journal), "鱼类图鉴 · 双指滚动翻页", "Fish guide · two-finger scroll");
        mac[10] = (key(Map), "海图 · 拖动平移，双指捏合缩放", "Chart · drag to pan, pinch to zoom");
        mac[11] = (key(Save), "保存当前岛屿 · 也可用 Cmd＋S", "Save island · Cmd+S also works");
        if d.rules.creative() {
            mac[7] = (ui.tr("Cmd＋点按", "Cmd+click"), "模拟中键 · 创造模式取样", "Middle click · sample in Creative");
        }
        mac
    } else {
        rows
    };
    for (i, (key, zh, en)) in rows.into_iter().enumerate() {
        let x = 172. + 474. * (i / 7) as f32;
        let y = 188. + 52. * (i % 7) as f32;
        ui.boxy(rect(x, y, 462., 50.), TEAL);
        ui.boxy(rect(x + 6., y + 5., 126., 40.), PAPER);
        ui.text(key, vec2(x + 69., y + 25.), 17, NAVY, 114.);
        ui.text(ui.tr(zh, en), vec2(x + 296., y + 25.), 17, PAPER, 308.);
    }
    ui.boxy(rect(172., 558., 936., 92.), NAVY);
    ui.icon(26, vec2(224., 604.), 70.);
    ui.text(
        ui.tr(
            "起步：捡 4 根树枝，在背包制作工作台；3 份草可搓成 1 根绳。",
            "First steps: craft a workbench from 4 twigs and a rope from 3 grass in your bag.",
        ),
        vec2(680., 586.),
        18,
        GOLD,
        808.,
    );
    ui.text(ui.tr("远航：工作台用 4 木材和 1 绳子造木筏。随身携带即可渡海，也可对海面放置登筏。","Sail: craft a raft with 4 wood and 1 rope at a bench. Carry it or place it on the sea to board."),vec2(680.,623.),18,MINT,808.);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn click(r: Rect) -> Controls {
        Controls {
            pointer: center(r),
            pressed: true,
            ..Default::default()
        }
    }
    #[test]
    fn mobile_settings_ignore_desktop_controls() {
        let mut d = Island::default();
        let before = (d.settings.fullscreen, d.settings.size);
        for r in [
            SAVE,
            option(1, 0),
            option(1, 1),
            option(2, 0),
            option(2, 1),
            option(2, 2),
        ] {
            assert_eq!(settings_click(&mut d, &click(r), true), Event::None);
        }
        assert_eq!((d.settings.fullscreen, d.settings.size), before);
        assert_eq!(settings_click(&mut d, &click(HELP), true), Event::Help);
        assert_eq!(settings_click(&mut d, &click(SAVE), false), Event::Keys);
    }
    #[test]
    fn settings_round_trip() {
        let mut p = Panels::default();
        let mut d = Island::default();
        for i in 0..SETTINGS {
            for j in 0..choices(i) {
                if i == 2 {
                    let old = d.settings.size;
                    p.update(Page::Settings, &mut d, &[], &click(option(i, j)));
                    assert_eq!(d.settings.size, (old + SIZES.len() + j - 1) % SIZES.len());
                    continue;
                }
                let expected = if active(&d, i) == j {
                    Event::None
                } else {
                    Event::Apply
                };
                assert_eq!(
                    p.update(Page::Settings, &mut d, &[], &click(option(i, j))),
                    expected
                );
                assert_eq!(active(&d, i), j);
            }
        }
    }
    #[test]
    fn save_paging_and_confirmation() {
        let mut p = Panels::default();
        let mut d = Island {
            id: 0,
            ..Default::default()
        };
        let entries: Vec<_> = (1..=6)
            .map(|id| Entry {
                rules: Default::default(),
                seed: id,
                spirit: false,
                id,
                name: String::new(),
                character: 0,
                time: 0.,
            })
            .collect();
        let mut hit = |d: &mut Island, r| p.update(Page::Saves, d, &entries, &click(r));
        assert_eq!(hit(&mut d, CLOSE), Event::Close);
        assert_eq!(hit(&mut d,FOLDER),Event::OpenFolder(None));
        assert_eq!(hit(&mut d, IMPORT), Event::Import);
        assert_eq!(hit(&mut d, EXPORT), Event::None);
        assert_eq!(hit(&mut d, NEW), Event::New);
        assert_eq!(hit(&mut d, NEXT), Event::None);
        assert_eq!(hit(&mut d, slot(0)), Event::None);
        assert_eq!(hit(&mut d, slot(0)), Event::None);
        assert_eq!(hit(&mut d,FOLDER),Event::OpenFolder(Some(6)));
        assert_eq!(hit(&mut d, LOAD), Event::Load(6));
        assert_eq!(hit(&mut d, EXPORT), Event::Export(6));
        assert_eq!(hit(&mut d, DELETE), Event::None);
        assert_eq!(hit(&mut d, CANCEL), Event::None);
        assert_eq!(hit(&mut d, ACCEPT), Event::None);
        assert_eq!(hit(&mut d, DELETE), Event::None);
        assert_eq!(hit(&mut d, ACCEPT), Event::Delete(6));
        p.transfer(Notice::Copied(2), &entries);
        assert_eq!((p.sheet, p.selected), (0, Some(2)));
        p.transfer(Notice::Cancelled, &entries);
        assert_eq!(p.selected, Some(2));
        assert_eq!(p.notice, Some(Notice::Cancelled));
        assert_eq!(
            p.update(Page::Saves, &mut d, &[], &click(IMPORT)),
            Event::Import
        );
    }
}
