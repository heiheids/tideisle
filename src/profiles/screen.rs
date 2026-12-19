use super::*;
pub(super) const CLOSE: Rect = Rect::new(984., 68., 124., 44.);
const CREATE: Rect = Rect::new(185., 575., 255., 57.);
const DELETE: Rect = Rect::new(468., 575., 238., 57.);
const PLAY: Rect = Rect::new(736., 575., 356., 57.);
const STRIP: Rect = Rect::new(172., 525., 936., 62.);
const PREV: Rect = Rect::new(355., 533., 62., 46.);
const NEXT: Rect = Rect::new(801., 533., 62., 46.);
const MANAGE: Rect = Rect::new(881., 533., 212., 46.);
fn card(i: usize) -> Rect {
    Rect::new(
        184. + (i % 4) as f32 * 231.,
        145. + (i / 4) as f32 * 178.,
        215.,
        163.,
    )
}
pub(super) fn portrait(tex: &Texture2D, p: Vec2, skin: usize, h: f32) {
    draw_texture_ex(
        tex,
        p.x - h * 0.4,
        p.y - h * 0.5,
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(0., skin as f32 * 40., 32., 40.)),
            dest_size: Some(vec2(h * 0.8, h)),
            ..Default::default()
        },
    )
}
pub(super) fn header(u: &Ui, title: &str) {
    crate::viewport::veil(Color::new(0.01, 0.07, 0.13, 0.72));
    u.boxy(Rect::new(144., 46., 992., 628.), 0x174651);
    u.text(title, vec2(345., 91.), 30, GOLD, 345.);
    u.button(CLOSE, u.tr("返回", "Back"), false);
}
impl Front {
    pub fn strip(&self, u: &Ui, tex: &Texture2D) {
        u.boxy(STRIP, INK);
        u.text(
            u.tr("登岛角色", "Character"),
            vec2(260., 556.),
            19,
            MINT,
            145.,
        );
        u.button(PREV, "<", false);
        u.button(NEXT, ">", false);
        if let Some(h) = self.current() {
            portrait(tex, vec2(456., 555.), h.character, 50.);
            u.text(&h.name, vec2(604., 554.), 21, GOLD, 240.);
            u.text(
                &format!("{}/{}", self.selected + 1, self.book.heroes.len()),
                vec2(760., 555.),
                16,
                PAPER,
                62.,
            );
        }
        u.button(MANAGE, u.tr("选择角色", "Choose character"), true);
    }
    pub fn strip_click(&mut self, c: &Controls) -> bool {
        if !c.pressed || !STRIP.contains(c.pointer) {
            return false;
        }
        let n = self.book.heroes.len();
        if n > 0 && (PREV.contains(c.pointer) || NEXT.contains(c.pointer)) {
            self.selected = (self.selected + if PREV.contains(c.pointer) { n - 1 } else { 1 }) % n;
        } else {
            self.show(Page::Manage)
        }
        true
    }
    pub fn update(&mut self, c: &Controls) -> Action {
        let hit = |r: Rect| c.pressed && r.contains(c.pointer);
        if self.confirm {
            if hit(PLAY) {
                self.delete();
            }
            if c.back || c.right || c.pressed {
                self.confirm = false;
            }
            return Action::None;
        }
        if c.back || c.right || hit(CLOSE) {
            return Action::Close;
        }
        if hit(CREATE) && self.book.heroes.len() < MAX && !self.failed {
            return Action::Create;
        }
        if self.empty() {
            return Action::None;
        }
        if hit(DELETE) && self.page == Page::Manage {
            self.confirm = true;
            return Action::None;
        }
        if hit(PLAY) {
            return Action::Play;
        }
        if let Some(i) = (0..self.book.heroes.len()).find(|&i| hit(card(i))) {
            self.selected = i;
        }
        Action::None
    }
    pub fn draw(&self, u: &Ui, tex: &Texture2D, d: &Island) {
        header(
            u,
            match self.page {
                Page::New => u.tr("选择登岛角色", "Choose character"),
                Page::Switch => u.tr("切换角色", "Switch character"),
                _ => u.tr("角色管理", "Characters"),
            },
        );
        u.text(
            &format!("{} / 8", self.book.heroes.len()),
            vec2(900., 92.),
            22,
            MINT,
            116.,
        );
        for i in 0..MAX {
            let r = card(i);
            let p = r.center();
            let active = i == self.selected && !self.empty();
            u.boxy(
                r,
                if active {
                    GOLD
                } else if r.contains(u.cursor) {
                    MINT
                } else {
                    0x113440
                },
            );
            u.boxy(
                Rect::new(r.x + 4., r.y + 4., r.w - 8., r.h - 8.),
                if active { 0x27716a } else { 0x1a5260 },
            );
            if let Some(h) = self.book.heroes.get(i) {
                portrait(tex, p - vec2(0., 19.), h.character, 101.);
                u.text(
                    &h.name,
                    p + vec2(0., 53.),
                    20,
                    if active { GOLD } else { PAPER },
                    190.,
                );
            } else {
                u.text(u.tr("空位", "Empty"), p, 18, MINT, 170.);
            }
            u.text(&format!("{:02}", i + 1), p - vec2(81., 57.), 15, MINT, 34.);
        }
        if self.confirm {
            u.text(u.tr("删除后无法再用此角色取回各岛的随身物品。岛屿和储物箱保留。","Deleting this character loses access to their inventory. Islands and chests remain."),vec2(640.,534.),19,GOLD,910.);
            u.button(DELETE, u.tr("取消", "Cancel"), false);
            u.button(PLAY, u.tr("确认删除所选角色", "Confirm deletion"), true);
            return;
        }
        let hint = if self.failed {
            u.tr(
                "角色文件读写失败，请检查存储空间",
                "Cannot read or write character file",
            )
        } else {
            u.tr(
                "同一角色在每座岛都有独立的背包、装备和进度",
                "Inventory, equipment and progress stay on each island",
            )
        };
        if self.page == Page::Switch
            && !self.failed
            && let Some(p) = self.current()
        {
            let status = if let Some(h) = p.index(d).and_then(|i| d.heroes().nth(i)) {
                format!(
                    "{}    HP {:.0}    {} Lv.{}",
                    p.name,
                    h.stats.hp,
                    u.tr("钓鱼", "Fishing"),
                    h.angler.level()
                )
            } else {
                u.tr(
                    "首次登岛 · 背包独立，储物箱共享",
                    "First visit · Personal inventory and shared chests",
                )
                .into()
            };
            u.text(&status, vec2(640., 532.), 19, MINT, 870.);
        } else {
            u.text(hint, vec2(640., 532.), 19, MINT, 870.);
        }
        if self.book.heroes.len() < MAX {
            u.button(CREATE, u.tr("创建角色", "Create character"), false);
        }
        if !self.empty() {
            if self.page == Page::Manage {
                u.button(DELETE, u.tr("删除角色", "Delete character"), false);
            }
            u.button(
                PLAY,
                match self.page {
                    Page::Switch => u.tr("切换角色", "Switch"),
                    Page::New => u.tr("下一步 · 世界设定", "Next · World settings"),
                    _ => u.tr("使用此角色", "Use character"),
                },
                true,
            );
        }
    }
}
