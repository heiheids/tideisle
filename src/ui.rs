//! 共享像素控件：所有界面用同一套字体度量与图集单元。
use macroquad::prelude::*;
/// 操作提示与输入方式同步；只在展示层切换，不改用户键位与存档。
pub(crate) fn touch_hints() -> bool {
    cfg!(target_os = "android")
}

/// 仅用于图鉴、手册和采集预览的内置说明。组合键先匹配，避免将放置误写为长按。
/// 不可用于玩家名称、聊天、存档或可编辑文本。
pub(crate) fn guide_text(text: &str) -> std::borrow::Cow<'_, str> {
    if touch_hints() {
        touch_guide_text(text)
    } else {
        desktop_hint(text)
    }
}

/// 只处理内置提示。不要改动聊天、名称或已经适配触屏的文案。
pub(crate) fn desktop_hint(text: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    if cfg!(target_os = "macos") && (text.contains("Alt") || text.contains("中键") || text.contains("MMB")) {
        Cow::Owned(text.replace("Alt+", "Option+")
            .replace("Alt＋", "Option＋").replace("Alt ", "Option ")
            .replace("中键", "Cmd＋点按").replace("MMB", "Cmd+click"))
    } else {
        Cow::Borrowed(text)
    }
}

#[cfg(target_os = "macos")]
#[test]
fn mac_key_names_in_both_languages() {
    assert_eq!(guide_text("Alt＋右键放置"), "Option＋右键放置");
    assert_eq!(guide_text("Alt+RMB, release Alt to use"), "Option+RMB, release Option to use");
    assert_eq!(guide_text("Alternating attacks"), "Alternating attacks");
    assert_eq!(guide_text("Shift＋中键整组"), "Shift＋Cmd＋点按整组");
    assert_eq!(guide_text("Shift+MMB"), "Shift+Cmd+click");
}

fn touch_guide_text(text: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    let mut out = Cow::Borrowed(text);
    for (old, new) in [
        ("左键一件，Shift＋左键一组", "点按一件，双指整组"),
        (
            "Click for one, Shift-click for a stack",
            "Tap for one, two fingers for a stack",
        ),
        ("Alt＋右键点击", "开启「放置」后点按"),
        ("Alt＋右键", "开启「放置」后点按"),
        ("Alt+RMB", "Place + tap"),
        ("Shift＋右键", "开启「强化」后长按"),
        ("Shift + 右键", "强化 + 长按"),
        ("Shift＋左键", "开启「强化」后点按"),
        ("Shift+RMB", "Boost + hold"),
        ("Shift + RMB", "Boost + hold"),
        ("Shift+LMB", "Boost + tap"),
        ("Shift-click", "Tap with a second finger down"),
        ("Shift 挖大坑", "强化挖大坑"),
        ("Shift: large", "Boost: large"),
        ("长按右键吃", "按「进食」吃"),
        ("hold RMB to eat", "press Eat"),
        ("按住左键", "按住普攻"),
        ("hold LMB", "hold Attack"),
        ("左键拖动", "拖动"),
        ("Drag with LMB", "Drag"),
        ("右键", "长按"),
        ("左键", "点按"),
        ("RMB", "Hold"),
        ("LMB", "Tap"),
        ("Right-click", "Hold"),
        ("right-click", "hold"),
        ("悬停", "点按"),
        ("Hover", "Tap"),
    ] {
        if out.contains(old) {
            out = Cow::Owned(out.replace(old, new));
        }
    }
    out
}

#[test]
fn touch_guide_combinations_take_priority() {
    for (original, expected) in [
        (
            "Alt＋右键种植，长按右键吃",
            "开启「放置」后点按种植，按「进食」吃",
        ),
        (
            "Alt+RMB plant, hold RMB to eat",
            "Place + tap plant, press Eat",
        ),
        ("Shift+RMB / LMB / RMB", "Boost + hold / Tap / Hold"),
        ("左键一件，Shift＋左键一组", "点按一件，双指整组"),
        ("按住左键", "按住普攻"),
    ] {
        assert_eq!(touch_guide_text(original), expected);
        if !touch_hints() && !cfg!(target_os = "macos") {
            assert_eq!(guide_text(original), original);
        }
    }
}

pub const INK: u32 = 0x113443;
pub const PAPER: u32 = 0xfff1cc;
pub const GOLD: u32 = 0xffcd62;
pub const MINT: u32 = 0x9fe3cc;
pub struct Ui<'a> {
    pub font: &'a Font,
    pub icons: &'a Texture2D,

    pub cursor: Vec2,
    pub en: bool,
}
pub fn source(id: usize) -> Rect {
    // 商贩与村民原图集使用 288–303；将新增物品放到旧特供让出的空位。
    let id = match id {
        281..=284 => id + 15,
        288..=291 => id - 7,
        // 320–351 为群岛动植物；新厨房图集直接拼在原图集后，避开村庄和生物格。
        292..=318 => id + 60,
        // 果园从物理格 384 开始，工业从 432 开始，连续排列且避开旧群系。
        319..=432 => 384 + id - 319,
        // 装饰格与物品分配在不同逻辑区间，保留原图集上的物理位置。
        1400..=1407 | 1412..=1415 => id - 1112,
        1416..=1418 => id - 1037, // 熄火篝火、点燃烤箱与第二帧火苗。
        _ => id,
    };
    cell(id)
}
/// 生物群系原图集编号是物理格，不走物品 ID 重映射。
pub fn habitat_source(index: usize) -> Rect {
    debug_assert!((320..=351).contains(&index));
    cell(index)
}
fn cell(id: usize) -> Rect {
    Rect::new((id % 16 * 96) as f32, (id / 16 * 96) as f32, 96., 96.)
}
#[test]
fn fill_and_trade_icons_do_not_overlap() {
    let mut cells = std::collections::HashSet::new();
    for p in (320..=351).map(habitat_source) {
        assert!(cells.insert((p.x as u32, p.y as u32)));
    }
    for id in (0..crate::items::LIMIT)
        .chain(1400..=1407)
        .chain(1412..=1418)
    {
        let p = source(id);
        assert!(
            cells.insert((p.x as u32, p.y as u32)),
            "duplicate icon {id}"
        );
    }
    let sheet = ::image::load_from_memory(include_bytes!("../assets/reclamation.png"))
        .unwrap()
        .into_rgba8();
    assert_eq!(sheet.dimensions(), (8 * 96, 96));
    let mut icons = std::collections::HashSet::new();
    for i in 0..8 {
        let tile = ::image::imageops::crop_imm(&sheet, i * 96, 0, 96, 96).to_image();
        assert!(tile.pixels().any(|pixel| pixel[3] != 0));
        assert!(icons.insert(tile.into_raw()));
    }
}
fn slab(r: Rect, c: u32) {
    let c = Color::from_hex(c);
    draw_rectangle(r.x + 4., r.y, r.w - 8., r.h, c);
    draw_rectangle(r.x, r.y + 4., r.w, r.h - 8., c);
    draw_rectangle(r.x + 2., r.y + 2., r.w - 4., r.h - 4., c);
}
impl Ui<'_> {
    pub fn text(&self, s: &str, p: Vec2, size: u16, color: u32, width: f32) {
        if s.is_empty() {
            return;
        }
        let m = measure_text(s, Some(self.font), size, 1.);
        let scale = (width / m.width.max(1.)).min(1.);
        draw_text_ex(
            s,
            (p.x - m.width * 0.5 * scale).round(),
            (p.y + (m.offset_y - m.height * 0.5) * scale).round(),
            TextParams {
                font: Some(self.font),
                font_size: size,
                font_scale: scale,
                color: Color::from_hex(color),
                ..Default::default()
            },
        );
    }
    pub fn boxy(&self, r: Rect, color: u32) {
        slab(r, 0x091f2c);
        slab(Rect::new(r.x + 2., r.y + 2., r.w - 4., r.h - 4.), color);
        draw_rectangle(
            r.x + 7.,
            r.y + 2.,
            r.w - 14.,
            2.,
            Color::new(1., 1., 1., 0.13),
        );
    }
    pub fn bag_icon(&self, d: &crate::save::Island, id: usize, p: Vec2, size: f32) {
        let alpha = if id == crate::game::placement::RAFT && raft_in_use(d) { 0.32 } else { 1. };
        self.icon_alpha(id, p, size, alpha);
    }
    pub fn icon(&self, id: usize, p: Vec2, size: f32) {
        self.icon_alpha(id, p, size, 1.);
    }
    fn icon_alpha(&self, id: usize, p: Vec2, size: f32, alpha: f32) {
        let q = (p - Vec2::splat(size / 2.)).round();
        draw_texture_ex(
            self.icons,
            q.x,
            q.y,
            Color::new(1., 1., 1., alpha),
            DrawTextureParams {
                source: Some(source(id)),
                dest_size: Some(Vec2::splat(size)),
                ..Default::default()
            },
        );
    }
    pub fn button(&self, r: Rect, s: &str, on: bool) {
        self.boxy(
            r,
            if r.contains(self.cursor) {
                0xfffef0
            } else if on {
                GOLD
            } else {
                PAPER
            },
        );
        self.text(s, r.center(), 18, INK, r.w - 14.)
    }
    /// 一条提示同时保留桌面和触屏双语版本，避免替换玩家自定义的名称或聊天内容。
    pub fn gesture(
        &self,
        zh: &'static str,
        en: &'static str,
        tap_zh: &'static str,
        tap_en: &'static str,
    ) -> &'static str {
        if touch_hints() {
            self.tr(tap_zh, tap_en)
        } else {
            self.tr(zh, en)
        }
    }
    pub fn tr(&self, zh: &'static str, en: &'static str) -> &'static str {
        if self.en { en } else { zh }
    }
}

pub(crate) fn raft_in_use(d: &crate::save::Island) -> bool {
    let slot = d.bag[56 + d.selected];
    crate::render::aboard(d, d.player, (slot.n > 0).then_some(slot.id))
}
