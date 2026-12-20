//! 启动页只发出菜单意图，不创建世界或写存档。海面闪光不消耗世界随机数。
use crate::{
    input::Controls,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
use std::cell::OnceCell;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Choice {
    Resume,
    New,
    Saves,
    Characters,
    Online,
    Settings,
    Guide,
    Quit,
    Statement,
}
use Choice::*;
const ROWS: [Choice; 8] = [
    Resume, New, Saves, Characters, Online, Settings, Guide, Quit,
];
// 首页的单色像素图标：三角、船、档案、齿轮、书、门。
const STATEMENT_SIZE: Vec2 = vec2(138., 34.);
fn statement_rect() -> Rect {
    let b = crate::viewport::bounds();
    Rect::new(
        b.x + 10.,
        b.y + b.h - STATEMENT_SIZE.y - 10.,
        STATEMENT_SIZE.x,
        STATEMENT_SIZE.y,
    )
}
const SIGNS: [[u8; 8]; 8] = [
    [64, 96, 120, 126, 126, 120, 96, 64],
    [8, 24, 58, 122, 251, 8, 255, 126],
    [254, 146, 146, 254, 130, 186, 130, 254],
    [24, 60, 60, 24, 126, 255, 219, 153],
    [60, 36, 60, 24, 126, 66, 231, 231],
    [24, 90, 126, 231, 231, 126, 90, 24],
    [0, 102, 153, 153, 153, 153, 102, 0],
    [248, 136, 132, 190, 190, 132, 136, 248],
];
fn button(i: usize) -> Rect {
    Rect::new(77., 230. + 53. * i as f32, 284., 46.)
}
#[derive(Default)]
pub struct Title {
    artwork: OnceCell<Texture2D>,
    focus: usize,
    pointer: Vec2,
}
impl Title {
    pub fn update(&mut self, c: &Controls, saves: bool) -> Option<Choice> {
        if c.pressed && statement_rect().contains(c.pointer) {
            return Some(Statement);
        }
        let count = if saves { 8 } else { 7 };
        self.focus = self.focus.min(count - 1);
        if c.pointer != self.pointer || c.pressed {
            self.pointer = c.pointer;
            if let Some(i) = (0..count).find(|&i| button(i).contains(c.pointer)) {
                self.focus = i;
                if c.pressed {
                    return Some(ROWS[i + 8 - count]);
                }
            }
        }
        match c.raw? {
            KeyCode::Down | KeyCode::S => self.focus = (self.focus + 1) % count,
            KeyCode::Up | KeyCode::W => self.focus = (self.focus + count - 1) % count,
            KeyCode::Enter | KeyCode::KpEnter => return Some(ROWS[self.focus + 8 - count]),
            _ => (),
        }
        None
    }
    pub fn paint(&self, u: &Ui, t: f32, saves: bool, covered: bool) {
        let art = self.artwork.get_or_init(|| {
            Texture2D::from_file_with_format(
                include_bytes!("../assets/title.png"),
                Some(ImageFormat::Png),
            )
        });
        // 封面等比铺满，保留画面中心。菜单使用安全区坐标，不受裁切影响。
        let b = crate::viewport::bounds();
        let size = crate::viewport::DESIGN * (b.w / 1280.).max(b.h / 720.);
        let top = b.center() - size * 0.5;
        draw_texture_ex(
            art,
            top.x,
            top.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
        for (i, (x, y)) in [
            (639., 173.),
            (683., 166.),
            (412., 296.),
            (399., 442.),
            (567., 497.),
            (742., 552.),
            (812., 500.),
            (498., 603.),
            (912., 545.),
            (385., 517.),
            (648., 530.),
            (606., 182.),
        ]
        .into_iter()
        .enumerate()
        {
            let a = (t * 2.1 + i as f32 * 4.3).sin().max(0.).powi(4);
            let color = Color::new(1., 1., 0.85, a);
            let [x, y] = (top + vec2(x, y) * size / crate::viewport::DESIGN).to_array();
            draw_rectangle(x - 7. * a, y, 14. * a, 2., color);
            draw_rectangle(x - 1., y - 4. * a, 2., 9. * a, color);
        }
        if covered {
            return;
        }
        let cx = 219.;
        for (dx, dy, color) in [(0., 5., 0x072337), (0., 3., 0xc58139), (0., 0., 0xfff0bb)] {
            u.text(
                u.tr("潮生岛", "Tide Isle"),
                vec2(cx + dx, 134. + dy),
                87,
                color,
                326.,
            );
        }
        for x in [76., 310.] {
            draw_rectangle(x, 198., 52., 2., Color::from_hex(GOLD));
        }
        u.text(
            u.tr("T I D E   I S L E", "潮  生  岛"),
            vec2(cx, 198.),
            20,
            GOLD,
            164.,
        );
        let labels = [
            u.tr("继续游戏", "Continue"),
            u.tr("新的旅程", "New game"),
            u.tr("加载存档", "Load game"),
            u.tr("角色管理", "Characters"),
            u.tr("联机游戏", "LAN game"),
            u.tr("游戏设置", "Settings"),
            u.tr("岛民手册", "Island guide"),
            u.tr("退出游戏", "Quit game"),
        ];
        let start = usize::from(!saves);
        for (i, k) in (start..8).enumerate() {
            let mut r = button(i);
            let active = i == self.focus.min(7 - start);
            let fg = if active { INK } else { PAPER };
            if active {
                r.x += 5.;
            }
            u.boxy(r, if active { GOLD } else { 0x124458 });
            let p = r.center();
            let tint = Color::from_hex(if active { INK } else { MINT });
            for (y, b) in SIGNS[k].iter().enumerate() {
                for x in 0..8 {
                    if b & (128 >> x) != 0 {
                        draw_rectangle(
                            r.x + 24. + x as f32 * 3.,
                            p.y - 12. + y as f32 * 3.,
                            3.,
                            3.,
                            tint,
                        );
                    }
                }
            }
            u.text(labels[k], p + vec2(5., 0.), 23, fg, 162.);
            if active {
                let q = p + vec2(110. + 2. * (t * 3.).sin(), 0.);
                draw_triangle(
                    q + vec2(-3., -7.),
                    q + vec2(5., 0.),
                    q + vec2(-3., 7.),
                    tint,
                );
            }
        }
        u.button(statement_rect(), u.tr("声明", "Notice"), false);
        u.text(
            if crate::ui::touch_hints() {
                u.tr("轻点选项开始", "Tap an option to begin")
            } else {
                u.tr("方向键选择  /  Enter 确认", "Arrows to select  /  Enter")
            },
            vec2(cx, button(8 - start).y + 11.),
            16,
            MINT,
            282.,
        );
    }
}

#[test]
fn first_visit_and_resume() {
    let mut title = Title::default();
    let key = |raw| Controls {
        raw: Some(raw),
        ..Default::default()
    };
    assert_eq!(title.update(&key(KeyCode::Enter), false), Some(New));
    assert_eq!(title.update(&key(KeyCode::Enter), true), Some(Resume));
    for saves in [false, true] {
        for (i, choice) in ROWS.iter().skip(usize::from(!saves)).enumerate() {
            let c = Controls {
                pointer: button(i).center(),
                pressed: true,
                ..Default::default()
            };
            assert_eq!(title.update(&c, saves), Some(*choice));
        }
        title.update(&key(KeyCode::Down), saves);
        assert_eq!(title.focus, 0);
    }
}

#[test]
fn title_settings_only_replace_touched_fields() {
    let mut p = Preferences::default();
    let mut d = Island::default();
    let old = d.settings;
    d.settings.view_range = 2;
    d.settings.music = 0;
    d.settings.snap = true;
    p.record(&d, old, d.en, d.mute);
    d.settings = old;
    d.settings.ui_scale = 0;
    d.settings.autosave = false;
    d.en = true;
    p.apply(&mut d);
    assert_eq!((d.settings.view_range, d.settings.ui_scale), (2, 0));
    assert_eq!(d.settings.music, 0);
    assert!(d.settings.snap && !d.settings.autosave && d.en);
    d.settings = old;
    p.apply(&mut d);
    assert_eq!(d.settings, old);
}

// 只传递玩家在首页实际修改过的项目，不能用临时世界的默认值覆盖老存档的按键等设置。
use crate::save::{Island, Settings};
#[derive(Default)]
pub struct Preferences {
    en: Option<bool>,
    mute: Option<bool>,
    settings: Settings,
    changed: [bool; 10],
}
impl Preferences {
    pub fn record(&mut self, d: &Island, old: Settings, en: bool, mute: bool) {
        if d.en != en {
            self.en = Some(d.en);
        }
        if d.mute != mute {
            self.mute = Some(d.mute);
        }
        let s = d.settings;
        self.settings = s;
        for (flag, new) in self.changed.iter_mut().zip([
            s.fullscreen != old.fullscreen,
            s.size != old.size,
            s.keys != old.keys,
            s.music != old.music,
            s.autosave != old.autosave,
            s.follow != old.follow,
            s.show_map != old.show_map,
            s.snap != old.snap,
            s.ui_scale != old.ui_scale,
            s.view_range != old.view_range,
        ]) {
            *flag |= new;
        }
    }
    pub fn apply(&mut self, d: &mut Island) {
        let prefs = std::mem::take(self);
        d.en = prefs.en.unwrap_or(d.en);
        d.mute = prefs.mute.unwrap_or(d.mute);
        let s = &mut d.settings;
        let v = prefs.settings;
        let [
            fullscreen,
            size,
            keys,
            music,
            autosave,
            follow,
            map,
            snap,
            scale,
            range,
        ] = prefs.changed;
        if range {
            s.view_range = v.view_range;
        }
        if scale {
            s.ui_scale = v.ui_scale;
        }
        if snap {
            s.snap = v.snap;
        }
        if fullscreen {
            s.fullscreen = v.fullscreen;
        }
        if size {
            s.size = v.size;
        }
        if keys {
            s.keys = v.keys;
        }
        if music {
            s.music = v.music;
        }
        if autosave {
            s.autosave = v.autosave;
        }
        if follow {
            s.follow = v.follow;
        }
        if map {
            s.show_map = v.show_map;
        }
    }
}
