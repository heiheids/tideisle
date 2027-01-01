//! 暂停层独占输入。角色选择和创建由 profiles 模块管理。
use crate::{
    fishing::Journal,
    input::{ACTIONS, Bind, Controls, Key},
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
pub enum Overlay {
    Keys(Option<Bind>),
    Guide(Journal),
    Sizes,
    Statement,
}
pub enum Action {
    Stay,
    Close,
}
const NOTICE_ZH: &str = "作者：哔哩哔哩 黑山大叔
本游戏免费发布，禁止售卖。
原创内容许可：CC BY-NC-SA 4.0
（署名—非商业性使用—相同方式共享）
第三方组件保留各自原许可。";
const NOTICE_EN: &str = "Author: Bilibili 黑山大叔
This game is free to publish and may not be sold.
Original content: CC BY-NC-SA 4.0
(Attribution-NonCommercial-ShareAlike)
Third-party components keep their own licenses.";
fn key_rect(i: usize) -> Rect {
    Rect::new(
        158. + 325. * (i / 9) as f32,
        124. + 51. * (i % 9) as f32,
        313.,
        50.,
    )
}
fn size_rect(i: usize) -> Rect {
    Rect::new(
        158. + 244. * (i % 4) as f32,
        140. + 72. * (i / 4) as f32,
        228.,
        58.,
    )
}
const DONE: Rect = Rect::new(838., 596., 246., 49.);
const EXTRA: Rect = Rect::new(196., 596., 246., 49.);
#[test]
fn chat_key_is_reachable_and_can_swap_with_bag() {
    for (i, action) in ACTIONS.into_iter().enumerate() {
        let r = key_rect(action as usize);
        assert!(r.right() < 1160. && r.bottom() < DONE.top());
        assert!((0..i).all(|j| !key_rect(j).overlaps(&r)));
    }
    let mut d = Island::default();
    let mut menu = Overlay::Keys(None);
    let click = |r: Rect| Controls {
        pointer: r.center(),
        pressed: true,
        ..Default::default()
    };
    menu.update(&mut d, &click(key_rect(Bind::Chat as usize)));
    menu.update(
        &mut d,
        &Controls {
            raw: Some(KeyCode::E),
            ..Default::default()
        },
    );
    assert_eq!(d.settings.keys.label(Bind::Bag), "Tab");
    assert_eq!(d.settings.keys.label(Bind::Chat), "E");
    menu.update(&mut d, &click(EXTRA));
    assert_eq!(d.settings.keys, Default::default());
}
#[test]
fn title_notice_declares_the_project_license() {
    for (notice, mark) in [(NOTICE_ZH, "非商业性使用"), (NOTICE_EN, "NonCommercial")] {
        assert_eq!(notice.lines().count(), 5);
        assert!(notice.contains("CC BY-NC-SA 4.0"));
        assert!(notice.contains(mark));
        assert!(notice.contains("第三方组件") || notice.contains("Third-party components"));
        assert!(!notice.contains("GPL"));
        assert!(!notice.contains("GNU"));
    }
    assert!(NOTICE_ZH.contains("免费发布，禁止售卖"));
    assert!(NOTICE_EN.contains("free to publish and may not be sold"));
}
impl Overlay {
    pub fn update(&mut self, d: &mut Island, c: &Controls) -> Action {
        use Action::*;
        let hit = |r: Rect| c.pressed && r.contains(c.pointer);
        if let Self::Keys(slot @ Some(_)) = self {
            if c.back || c.right {
                *slot = None;
            } else if let Some(key) = c.raw.and_then(Key::from_code) {
                d.settings.keys.assign(slot.take().unwrap(), key);
            }
            return Stay;
        }
        if c.back || c.right {
            return Close;
        }
        match self {
            Self::Sizes => {
                if hit(DONE) {
                    return Close;
                }
                if let Some(i) = (0..crate::input::SIZES.len()).find(|&i| hit(size_rect(i))) {
                    d.settings.size = i;
                    return Close;
                }
            }
            Self::Guide(j) => {
                if j.update(c) {
                    return Close;
                }
            }
            Self::Statement => {
                if hit(DONE) {
                    return Close;
                }
            }
            Self::Keys(slot) => {
                if hit(DONE) {
                    return Close;
                }
                if hit(EXTRA) {
                    d.settings.keys = Default::default();
                }
                *slot = ACTIONS.into_iter().find(|a| hit(key_rect(*a as usize)));
            }
        }
        Stay
    }
    pub fn draw(&self, d: &Island, u: &Ui) {
        crate::viewport::veil(Color::new(0., 0., 0., 0.45));
        if let Self::Guide(j) = self {
            return j.draw(d, u);
        }
        u.boxy(Rect::new(120., 46., 1040., 628.), INK);
        u.button(DONE, u.tr("返回", "Back"), false);
        let (title, desc) = match self {
            Self::Sizes => {
                for (i, (w, h)) in crate::input::SIZES.iter().enumerate() {
                    u.button(size_rect(i), &format!("{w} × {h}"), i == d.settings.size);
                }
                (
                    u.tr("窗口尺寸", "Window size"),
                    u.tr(
                        "窗口模式下生效 · 保持画面比例",
                        "Applies in windowed mode · preserves aspect ratio",
                    ),
                )
            }
            Self::Statement => (
                u.tr("声明", "Notice"),
                u.tr(NOTICE_ZH, NOTICE_EN),
            ),
            Self::Keys(slot) => {
                let names: [&str; ACTIONS.len()] = if d.en {
                    [
                        "Up",
                        "Left",
                        "Down",
                        "Right",
                        "Bag",
                        "Bag alt",
                        "Collect",
                        "Eat",
                        "Attack",
                        "Journal",
                        "Map",
                        "Help",
                        "Save",
                        "Slot 1",
                        "Slot 2",
                        "Slot 3",
                        "Slot 4",
                        "Slot 5",
                        "Slot 6",
                        "Slot 7",
                        "Slot 8",
                        "Tide Step",
                        "Pulse",
                        "Heavy attack",
                        "Chat",
                    ]
                } else {
                    [
                        "向上",
                        "向左",
                        "向下",
                        "向右",
                        "背包",
                        "背包备用",
                        "拾取",
                        "进食",
                        "普通攻击",
                        "鱼类图鉴",
                        "地图",
                        "帮助",
                        "保存",
                        "快捷栏 1",
                        "快捷栏 2",
                        "快捷栏 3",
                        "快捷栏 4",
                        "快捷栏 5",
                        "快捷栏 6",
                        "快捷栏 7",
                        "快捷栏 8",
                        "潮步",
                        "震潮",
                        "重击",
                        "聊天",
                    ]
                };
                for (i, a) in ACTIONS.into_iter().enumerate() {
                    let r = key_rect(i);
                    u.boxy(r, 0x235261);
                    u.text(names[i], r.center() - vec2(65., 0.), 18, PAPER, 154.);
                    let on = Some(a) == *slot;
                    u.button(
                        Rect::new(r.x + 174., r.y + 4., 132., 42.),
                        if on { "..." } else { d.settings.keys.label(a) },
                        on,
                    );
                }
                u.button(EXTRA, u.tr("恢复默认", "Reset defaults"), true);
                (
                    u.tr("自定义快捷键", "Keyboard"),
                    if cfg!(target_os = "macos") {
                        u.tr("点选后按新键 · 占用键互换 · Esc 取消 · Cmd＋S 保存",
                             "Press a key to swap · Esc cancels · Cmd+S also saves")
                    } else {
                        u.tr("点选后按新键 · 已占用的键会互换 · Esc 取消",
                             "Click and press a key · duplicates swap · Esc cancels")
                    },
                )
            }
            _ => unreachable!(),
        };
        u.text(title, vec2(310., 92.), 27, GOLD, 260.);
        if matches!(self, Self::Statement) {
            for (i, line) in desc.split('\n').enumerate() {
                u.text(line, vec2(640., 260. + i as f32 * 42.), 24, PAPER, 820.);
            }
        } else {
            u.text(desc, vec2(776., 92.), 18, MINT, 628.);
        }
    }
}
