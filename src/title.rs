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

// 只保存本机操作和显示偏好。世界规则、角色数据与进度不得进入这个文件。
use crate::save::{self, Island, Settings};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};
const PREFS: &str = ".settings.json";
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Preferences {
    en: bool,
    mute: bool,
    settings: Settings,
}
impl Preferences {
    fn capture(d: &Island) -> Self {
        Self {
            en: d.en,
            mute: d.mute,
            settings: d.settings,
        }
    }
    fn valid(&self) -> bool {
        let s = self.settings;
        s.size < crate::input::SIZES.len()
            && s.ui_scale < 3
            && s.view_range < 3
            && s.music <= 4
            && s.keys.valid()
    }
    pub fn open(dir: &Path, entries: &[save::Entry]) -> Self {
        if let Some(p) = fs::read(dir.join(PREFS))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(Self::valid)
        {
            return p;
        }
        // 存档列表按最近写入排序。仅首次升级时从旧岛继承，不依赖用户先加载哪个岛。
        let p = entries
            .iter()
            .find_map(|entry| save::load(dir, entry.id))
            .map(|d| Self::capture(&d))
            .unwrap_or_default();
        if let Err(e) = p.store(dir) {
            eprintln!("Could not initialize device settings: {e}");
        }
        p
    }
    fn store(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let temp = dir.join(".settings.tmp");
        let mut file = fs::File::create(&temp)?;
        file.write_all(&serde_json::to_vec(self)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(temp, dir.join(PREFS))
    }
    pub fn record(&mut self, dir: &Path, d: &Island) -> io::Result<()> {
        let current = Self::capture(d);
        if current == *self {
            return Ok(());
        }
        // 即使磁盘写入失败，本次会话仍使用新设置，避免逐帧重复写盘和弹错。
        *self = current;
        self.store(dir)
    }
    pub fn apply(&self, d: &mut Island) {
        d.en = self.en;
        d.mute = self.mute;
        d.settings = self.settings;
    }
}

#[test]
fn device_settings_survive_world_changes_without_sharing_progress() {
    use crate::input::{Bind, Key};
    let dir = std::env::temp_dir().join(format!("tide-settings-{}", getrandom::u64().unwrap()));
    let mut first = Island {
        id: 1,
        name: "First".into(),
        en: true,
        mute: true,
        ..Default::default()
    };
    first.settings.music = 1;
    first.settings.view_range = 2;
    first.settings.show_grid = true;
    first.settings.keys.assign(Bind::Bag, Key::Tab);
    save::store(&dir, &first).unwrap();
    let mut prefs = Preferences::open(&dir, &save::list(&dir));
    assert_eq!(prefs, Preferences::capture(&first));
    let mut other = Island {
        id: 2,
        rules: crate::rules::Mode::Hardcore,
        coins: 99,
        ..Default::default()
    };
    prefs.apply(&mut other);
    assert_eq!(
        (other.id, other.rules, other.coins),
        (2, crate::rules::Mode::Hardcore, 99)
    );
    assert_eq!(other.settings, first.settings);
    assert!(other.en && other.mute);
    other.settings.music = 0;
    other.settings.autosave = false;
    other.settings.keys.assign(Bind::Chat, Key::P);
    prefs.record(&dir, &other).unwrap();
    let reopened = Preferences::open(&dir, &save::list(&dir));
    reopened.apply(&mut first);
    assert_eq!(first.settings, other.settings);
    assert_eq!(first.settings.keys.label(Bind::Chat), "P");
    assert_eq!(first.settings.keys.label(Bind::Bag), "Tab");
    assert_eq!(save::load(&dir, 1).unwrap().settings.music, 1);
    let mut invalid = reopened;
    invalid.settings.size = crate::input::SIZES.len();
    invalid.store(&dir).unwrap();
    assert_eq!(Preferences::open(&dir, &[]), Preferences::default());
    fs::remove_dir_all(dir).unwrap();
}
