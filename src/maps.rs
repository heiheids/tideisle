//! 群岛海图。两张地图共用坐标投影和实际岛屿数据；标记与探索写入存档，视口不入档。
use crate::{input::Controls, save::Island, ui::Ui, world::base};
use macroquad::prelude::*;

pub const MINI: Rect = rect(16., 16., 190., 166.);
const SMALL: Rect = rect(21., 48., 180., 129.);
const CHART: Rect = rect(83., 111., 782., 518.);
pub(super) const CLOSE: Rect = rect(1078., 53., 118., 40.);
pub(super) const HOME: Rect = rect(719., 53., 146., 40.);
pub(super) const LOCATE: Rect = rect(576., 53., 132., 40.);
pub(super) const PLUS: Rect = rect(522., 53., 42., 40.);
pub(super) const MINUS: Rect = rect(468., 53., 42., 40.);
const LIMIT: f32 = crate::world::LIMIT;
const FIT: f32 = 248. / LIMIT;
const INK: u32 = 0x092737;
const PAPER: u32 = 0xfff2cc;
const GOLD: u32 = 0xffcd67;
const MINT: u32 = 0x8de6c5;
const CORAL: u32 = 0xff765e;
const OCEAN: u32 = crate::ocean_zone::CHART[1];
const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
fn col(rgb: u32) -> Color {
    Color::from_hex(rgb)
}
fn block(r: Rect, rgb: u32) {
    draw_rectangle(r.x, r.y, r.w, r.h, col(rgb))
}
fn inset(r: Rect, x: f32) -> Rect {
    rect(r.x + x, r.y + x, r.w - 2. * x, r.h - 2. * x)
}
fn middle(r: Rect) -> Vec2 {
    r.point() + r.size() * 0.5
}
fn inside_world(p: Vec2) -> bool {
    p.abs().max_element() <= LIMIT
}
fn bounded(p: Vec2) -> Vec2 {
    p.clamp(Vec2::splat(-LIMIT), Vec2::splat(LIMIT))
}

#[derive(Clone, Copy, PartialEq)]
struct Projection {
    area: Rect,
    center: Vec2,
    scale: f32,
}
impl Projection {
    fn clamp_pin(&self, p: Vec2) -> Vec2 {
        let inner = inset(self.area, 18.);
        let y = p.y.clamp(inner.y + 19., inner.bottom());
        let x = if (inner.y + 30. .. inner.bottom() - 30.).contains(&y) {
            inner.right() - 66.
        } else {
            inner.right()
        };
        vec2(p.x.clamp(inner.x, x), y)
    }
    fn screen(self, p: Vec2) -> Vec2 {
        middle(self.area) + (p - self.center) * self.scale
    }
    fn world(self, p: Vec2) -> Vec2 {
        self.center + (p - middle(self.area)) / self.scale
    }
    // 缩放保持鼠标下面的世界位置不动；边界上优先限制视口中心。
    fn zoom(&mut self, anchor: Vec2, wheel: f32) {
        self.zoom_to(anchor, zoomed(self.scale, wheel, FIT, 1.1));
    }
    fn zoom_to(&mut self, anchor: Vec2, scale: f32) {
        let fixed = self.world(anchor);
        self.scale = scale.clamp(FIT, 1.1);
        self.center = bounded(self.center + fixed - self.world(anchor));
    }
    fn visible(self, p: Vec2, pad: f32) -> bool {
        inset(self.area, pad).contains(p)
    }
}
fn zoomed(s: f32, delta: f32, lo: f32, hi: f32) -> f32 {
    if delta == 0. {
        return s;
    }
    (s * 1.34_f32.powf(delta.signum())).clamp(lo, hi)
}

mod exploration;
pub use exploration::Exploration;
pub const MAX_PINS: usize = 512;
pub(crate) mod pins;
pub(crate) use pins::{Label, valid_labels};
pub(super) mod gates;
pub(super) mod hunts;
pub(super) mod offshore;
mod route;
pub struct Maps {
    hunts: bool,
    route: Option<Vec2>,
    // 点击标记显示临时方向箭头；到期或靠近目标后自动清除。
    pin_route: Option<route::PinRoute>,
    view: Projection,
    mini_scale: f32,
    // 记录拖动起始键，避免释放中键后被仍按着的左键接管。
    drag: Option<(Vec2, bool)>,
    shape: Option<pins::Shape>,
    draft: Option<pins::Draft>,
    pending: Option<crate::feed::Pin>,
    show_all: bool,
    opened: bool,
}
impl Default for Maps {
    fn default() -> Self {
        Self {
            hunts: false,
            route: None,
            pin_route: None,
            view: Projection {
                area: CHART,
                center: Vec2::ZERO,
                scale: FIT,
            },
            mini_scale: 0.165,
            drag: None,
            shape: None,
            draft: None,
            pending: None,
            show_all: false,
            opened: false,
        }
    }
}
// 命中半径用屏幕像素计算：总览和近景中均可点旗帜末端撤销标记。
fn closest(marks: &[Vec2], v: Projection, cursor: Vec2) -> Option<usize> {
    marks
        .iter()
        .enumerate()
        .map(|(i, &m)| {
            let p = v.screen(m);
            let rendered = v.clamp_pin(p);
            let near = if v.area.contains(p) {
                cursor
                    .distance_squared(rendered + vec2(3., -5.))
                    .min(cursor.distance_squared(p))
            } else {
                f32::INFINITY
            };
            (i, near)
        })
        .filter(|(_, dist)| *dist <= 14. * 14.)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}
impl Maps {
    /// 每次打开都定位玩家；保留导航目标和已选缩放。
    pub fn open(&mut self, d: &Island) {
        self.drag = None;
        self.shape = None;
        self.draft = None;
        self.show_all = false;
        self.view.center = crate::ruins::at(&d.world, d.player).map_or(bounded(d.player), |r| r.isle.p);
        if !self.opened && self.target(d).is_none() {
            self.view.scale = 0.34;
        }
        self.opened = true;
    }
    pub fn destination(&self, d: &Island, c: &Controls) -> Option<Vec2> {
        if !d.rules.creative()
            || self.shape.is_some()
            || self.draft.is_some()
            || d.spirit
            || !c.right
            || !CHART.contains(c.pointer)
            || closest(&d.marks, self.view, c.pointer).is_some()
        {
            return None;
        }
        // 避让后的徽章并不位于实际岛心，直接右键应到对应岛，而非投影下的海面。
        if self.shape.is_none() && let Some(isle) = gates::hit(&gates::layout(self.view, d), c.pointer) {
            return Some(isle.p);
        }
        let q = self.view.world(c.pointer);
        inside_world(q).then_some(q)
    }
    #[cfg(any(test, target_os = "macos"))]
    pub fn pinch(&mut self, d: &Island, p: Vec2, delta: f32) {
        if self.draft.is_none() && CHART.contains(p) && delta.is_finite()
            && (d.rules.creative() || crate::ruins::at(&d.world, d.player).is_none())
        {
            self.view.zoom_to(p, self.view.scale * delta.exp());
        }
    }
    pub fn update(&mut self, d: &mut Island, c: &Controls, big: bool) -> bool {
        let p = c.pointer;
        if !d.rules.creative() && crate::ruins::at(&d.world, d.player).is_some() {
            self.drag = None;
            return big && (c.back || c.map || c.pressed);
        }
        self.refresh_pin(d);
        if !big {
            self.drag = None;
            if MINI.contains(p - crate::viewport::corner()) {
                self.mini_scale = zoomed(self.mini_scale, c.wheel, 0.02, 0.55);
            }
            return false;
        }
        if self.draft.is_some() {
            self.edit_pin(d, c);
            return false;
        }
        if c.back || c.map || (c.pressed && CLOSE.contains(p)) {
            self.drag = None;
            return true;
        }
        if c.pressed && (self.hunt_click(d, p) || self.offshore_click(d, p) || self.gate_click(d, p)) {
            self.drag = None;
            return false;
        }
        if c.pressed && route::STOP.contains(p) && self.target(d).is_some() {
            self.route = None;
            self.pin_route = None;
            self.drag = None;
            return false;
        }
        if (c.pressed && self.select(d, p)) || self.pin_click(d, c) {
            self.drag = None;
            return false;
        }
        let v = &mut self.view;
        if c.pressed {
            self.drag = None;
            if HOME.contains(p) {
                v.center = Vec2::ZERO;
                v.scale = FIT;
            } else if LOCATE.contains(p) {
                v.center = crate::ruins::at(&d.world, d.player).map_or(d.player, |r| r.isle.p);
                v.scale = 0.65;
            } else if PLUS.contains(p) {
                v.zoom(middle(CHART), 1.)
            } else if MINUS.contains(p) {
                v.zoom(middle(CHART), -1.)
            } else if CHART.contains(p) {
                self.drag = Some((p, false));
            }
        }
        if c.middle_pressed && CHART.contains(p) {
            self.drag = Some((p, true));
        }
        if let Some((previous, middle)) = self.drag {
            let dragging = if middle { c.middle_down } else { c.held };
            if dragging {
                v.center = bounded(v.center + (previous - p) / v.scale);
                self.drag = Some((p, middle));
            } else {
                self.drag = None;
            }
        }
        if CHART.contains(p) && c.wheel != 0. {
            v.zoom(p, c.wheel)
        }
        false
    }
    pub fn mini(&self, d: &Island, ui: &Ui<'_>, art: &crate::render::Art) {
        if let Some(r) = crate::ruins::at(&d.world, d.player) {
            return r.map(d, ui, false);
        }
        ui.boxy(MINI, 0x133947);
        let zone = crate::ocean_zone::at(&d.world, d.player);
        let target = self.target(d);
        ui.text(
            crate::ocean_zone::name(zone, ui.en),
            vec2(64., 33.),
            15,
            crate::ocean_zone::RIM[zone],
            82.,
        );
        if target.is_none() {
            ui.text(
                &format!("{:.1}x", self.mini_scale / 0.165),
                vec2(127., 33.),
                14,
                MINT,
                38.,
            );
        }
        ui.text(
            if crate::ui::touch_hints() { "" } else { d.settings.keys.label(crate::input::Bind::Map) },
            vec2(182., 33.),
            15,
            PAPER,
            34.,
        );
        let v = Projection {
            area: SMALL,
            center: d.player,
            scale: self.mini_scale,
        };
        draw_chart(v, d, ui, art, false, target, false);
        if let Some(p) = target {
            ui.text(
                &format!(
                    "{} {:.0}",
                    offshore::bearing(p - d.player, ui.en),
                    p.distance(d.player)
                ),
                vec2(132., 33.),
                14,
                GOLD,
                51.,
            );
        }
        ui.text("N", vec2(189., 60.), 13, PAPER, 18.);
    }
    pub fn draw(&self, d: &Island, ui: &Ui<'_>, art: &crate::render::Art) {
        if !d.rules.creative()
            && let Some(r) = crate::ruins::at(&d.world, d.player)
        {
            return r.map(d, ui, true);
        }
        let v = self.view;
        crate::viewport::veil(Color::new(0.02, 0.09, 0.13, 0.66));
        ui.boxy(rect(63., 34., 1154., 652.), 0x133947);
        ui.text(
            ui.tr("群岛海图", "Archipelago"),
            vec2(191., 72.),
            29,
            GOLD,
            213.,
        );
        ui.text(
            &format!("{:.1}x", v.scale / FIT),
            vec2(391., 73.),
            21,
            MINT,
            100.,
        );
        for (r, s) in [
            (PLUS, "+"),
            (MINUS, "-"),
            (LOCATE, ui.tr("定位自己", "Find me")),
            (HOME, ui.tr("全图", "Overview")),
            (CLOSE, ui.tr("关闭", "Close")),
        ] {
            ui.button(r, s, r == LOCATE);
        }
        self.palette(d, ui);
        draw_chart(
            v,
            d,
            ui,
            art,
            true,
            self.target(d),
            self.show_all && d.rules.creative(),
        );
        // 创造模式地牢层独立于「显示全图」，生存只为已探明入口绘制航线。
        ui.boxy(rect(884., 109., 313., 521.), 0x1c4b57);
        ui.button(hunts::KEY, ui.tr("图例", "Chart key"), !self.hunts);
        ui.button(hunts::HUNT, ui.tr("词条寻宝", "Affix hunt"), self.hunts);
        if self.hunts {
            self.draw_hunts(d, ui);
        } else {
            for (i, s) in [
                ui.tr("自己", "You"),
                ui.tr("标记", "Pin"),
                ui.tr("已探索", "Charted"),
                ui.tr("未探索", "Unknown"),
            ]
            .iter()
            .enumerate()
            {
                let p = vec2(916. + (i % 2) as f32 * 142., 182. + (i / 2) as f32 * 42.);
                match i {
                    0 => player(p, 7.),
                    1 => flag(p + vec2(0., 6.), 1.),
                    _ => {
                        block(rect(p.x - 11., p.y - 9., 22., 18.), 0x477589);
                        block(
                            rect(p.x - 10., p.y - 8., 20., 16.),
                            if i == 2 { OCEAN } else { 0 },
                        );
                    }
                }
                ui.text(s, p + vec2(67., 0.), 17, PAPER, 102.);
            }
            block(rect(903., 252., 273., 2.), 0x326a73);
            let pin_tip = ui.gesture(
                "标记：左键导航 · 右键改名或删除", "Pin: left guide · right rename/delete",
                "标记：点按导航 · 长按改名或删除", "Pin: tap guide · hold rename/delete",
            );
            if d.rules.creative() {
                ui.button(pins::REVEAL, if self.show_all {
                    ui.tr("恢复迷雾", "Restore fog")
                } else {
                    ui.tr("一键显示全图", "Reveal map")
                }, self.show_all);
                ui.text(ui.gesture("数字为地牢等级 · 悬停看详情", "Dungeon tiers · Hover for details", "数字为地牢等级 · 点按看详情", "Dungeon tiers · Tap for details"), vec2(1040., 314.), 16, PAPER, 282.);
            } else {
                self.draw_gate_guide(d, ui);
            }
            for (row, text) in [
                ui.gesture("悬停查看海域", "Hover for sea", "点按看海域", "Tap for sea"),
                pin_tip,
                if cfg!(target_os = "macos") {
                    ui.tr("按住拖动 · 双指捏合或滚动缩放", "Drag to pan · Pinch or scroll to zoom")
                } else {
                    ui.gesture("左键或中键拖动 · 滚轮缩放", "Left / middle drag · Scroll to zoom", "单指拖动 · 双指缩放", "Drag to pan · Pinch to zoom")
                },
                ui.tr("已探索的特色岛", "Discovered islands"),
            ]
            .into_iter()
            .enumerate()
            {
                if row == 0 {
                    ui.text(text, vec2(957., 349.), 15, PAPER, 104.);
                    for (z, label) in ["寒", "温", "亚热", "热"].into_iter().enumerate() {
                        let x = 1031. + z as f32 * 40.;
                        block(rect(x - 18., 338., 36., 22.), crate::ocean_zone::CHART[z]);
                        let label = if ui.en {
                            ["Pol", "Tmp", "Sub", "Trp"][z]
                        } else {
                            label
                        };
                        ui.text(label, vec2(x, 349.), 14, PAPER, 33.);
                    }
                    continue;
                }
                let title = row == 3;
                ui.text(
                    text,
                    vec2(1040., 349. + row as f32 * 35.),
                    if title { 19 } else { 16 },
                    if title { GOLD } else { PAPER },
                    282.,
                );
            }
            self.draw_offshore(d, ui);
            block(rect(903., 550., 273., 2.), 0x326a73);
            let mouse = v.world(ui.cursor);
            for (j, (title, p)) in [
                (ui.tr("自己", "You"), Some(route::origin(d))),
                (
                    ui.gesture("指针", "Cursor", "触点", "Touch"),
                    (CHART.contains(ui.cursor) && inside_world(mouse)).then_some(mouse),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 572. + j as f32 * 32.;
                ui.text(title, vec2(949., y), 16, MINT, 89.);
                let coords =
                    p.map_or_else(|| "-".to_string(), |p| format!("{:.0} , {:.0}", p.x, p.y));
                ui.text(&coords, vec2(1082., y), 17, PAPER, 176.);
            }
        }
        if self.draft.is_some() {
            self.draw_editor(ui);
            return;
        }
        if let Some(goal) = self.target(d) {
            ui.button(route::STOP, ui.tr("结束导航", "End route"), false);
            let title = if self.pin_route.is_some() {
                pins::title(d, goal, ui)
            } else {
                d.world.isles.iter().find(|i| i.p == goal).map_or("", |i| i.title(ui.en))
            };
            let status = d.world.isles.iter()
                .find(|i| self.pin_route.is_none() && i.p == goal && crate::dungeon::site(&d.world.isles, i))
                .map(|i| format!(" · {}", gates::reset_status(d, i, ui.en)))
                .unwrap_or_default();
            ui.text(
                &format!(
                    "{} · {} · {}{status}",
                    ui.tr("直线参考", "Direct bearing"),
                    title,
                    offshore::distance(goal - route::origin(d), ui.en)
                ),
                vec2(535., 655.),
                19,
                GOLD,
                850.,
            );
            return;
        }
        if d.rules.creative() && self.shape.is_none() && self.draft.is_none() {
            ui.text(
                ui.gesture("右键空白传送 · 选图形后右键放置 · 左键标记导航 · 右键标记改名", "Right: teleport · Pick a shape to place · Pin: left to guide, right to rename", "长按空白传送 · 选图形后长按放置 · 点按标记导航 · 长按标记改名", "Hold: teleport · Pick a shape to place · Pin: tap to guide, hold to rename"),
                vec2(640., 655.),
                18,
                GOLD,
                1096.,
            );
            return;
        }
        ui.text(
            ui.gesture(
                "右键空白放置 · 左键标记导航 · 右键标记改名 · 再点图形取消选择",
                "Right: place · Pin: left guide, right rename · Click selected shape to deselect",
                "长按空白放置 · 点按标记导航 · 长按标记改名 · 再点图形取消选择",
                "Hold: place · Pin: tap guide, hold rename · Tap selected shape to deselect",
            ),
            vec2(640., 655.), 18, PAPER, 1096.,
        );
    }
}

/// 仅供手动导航按钮使用，不在海图上自动标示岛屿。
fn emblem(p: Vec2, kind: u8) {
    draw_circle(p.x, p.y, 7.5, col(INK));
    let c = col(match kind {
        1 => 0xf3a3ff,
        2 => 0x96f876,
        _ => 0x8defff,
    });
    let line = |a: Vec2, b: Vec2| draw_line(p.x + a.x, p.y + a.y, p.x + b.x, p.y + b.y, 2., c);
    match kind {
        1 => {
            for pair in [
                vec2(3., -4.),
                vec2(-3., -3.),
                vec2(-3., -1.),
                vec2(3., 1.),
                vec2(3., 3.),
                vec2(-3., 4.),
            ]
            .windows(2)
            {
                line(pair[0], pair[1]);
            }
        }
        2 => {
            draw_triangle(p - vec2(0., 6.), p + vec2(-5., 3.), p + vec2(5., 3.), c);
            line(vec2(0., 2.), vec2(0., 6.));
        }
        _ => {
            for axis in [vec2(0., 6.), vec2(5., 3.), vec2(-5., 3.)] {
                line(-axis, axis);
            }
        }
    }
}
fn player(p: Vec2, r: f32) {
    draw_circle(p.x, p.y, r + 2., col(INK));
    draw_circle(p.x, p.y, r, col(PAPER));
    draw_circle(p.x, p.y, r * 0.63, col(0x128cf5));
}
fn flag(p: Vec2, k: f32) {
    let line = |x, y, w, h, c| block(rect(p.x + x * k, p.y + y * k, w * k, h * k), c);
    line(-2., -18., 5., 20., INK);
    line(-1., -17., 2., 17., PAPER);
    line(1., -18., 13., 11., INK);
    line(1., -16., 11., 7., CORAL);
    line(-4., 0., 9., 2., INK);
}

// 按地图面板的逻辑边界裁剪扫描线，不依赖窗口像素或硬件裁剪矩形。
fn stripe(r: Rect, x0: f32, x1: f32, y: f32, h: f32, c: u32) {
    let x = x0.max(r.x);
    let top = y.max(r.y);
    let w = x1.min(r.right()) - x;
    let height = (y + h).min(r.bottom()) - top;
    if w > 0. && height > 0. {
        block(rect(x, top, w, height), c);
    }
}
mod coastline;

/// 先按视口裁掉不可能最近的岛；全图时再分小块，避免逐像素遍历整个群岛。
fn climate(v: Projection, area: Rect, world: &crate::world::World) {
    use crate::ocean_zone::{Source, sources};
    // Cache just the natural climate, never fog, edits, tide or entities.
    type Layer = (Projection, Rect, Vec<Source>, Vec<(Rect,u32)>);
    thread_local! { static LAYERS: std::cell::RefCell<[Option<Layer>;2]> = const { std::cell::RefCell::new([None,None]) }; }
    LAYERS.with(|layers| {
        let mut layers = layers.borrow_mut();
        let slot = &mut layers[usize::from(v.area == CHART)];
        if !slot.as_ref().is_some_and(|(old,r,list,_)| *old == v && *r == area && sources(world).eq(list.iter().copied())) {
            let list: Vec<_> = sources(world).collect();
            let mut runs = slot.take().map(|l|l.3).unwrap_or_default();
            runs.clear();
            climate_runs(v,area,&list,&mut runs);
            *slot=Some((v,area,list,runs));
        }
        for &(r,c) in &slot.as_ref().unwrap().3 { block(r,c); }
    });
}
fn climate_runs(v:Projection,area:Rect,list:&[crate::ocean_zone::Source],runs:&mut Vec<(Rect,u32)>) {
    use crate::ocean_zone::{CHART,Field};
    let size = (9000. * v.scale).clamp(52., 1024.);
    let mut top = area.y;
    while top < area.bottom() {
        let h = size.min(area.bottom() - top);
        let mut left = area.x;
        while left < area.right() {
            let w = size.min(area.right() - left);
            let tile = rect(left, top, w, h);
            let center = v.world(middle(tile));
            let radius = tile.size().length() * 0.5 / v.scale;
            let field = Field::new(list, center, radius);
            let (zone, reach) = field.chart(center);
            if reach > radius {
                runs.push((tile,CHART[zone]));
            } else {
                let mut stripe = |r:Rect,x:f32,end:f32,y:f32,h:f32,c:u32| {
                    let w = end.min(r.right())-x;
                    let height = (y+h).min(r.bottom())-y;
                    if w>0. && height>0. {runs.push((rect(x,y,w,height),c));}
                };
                let step = if v.scale < 0.025 { 4. } else { 3. };
                let mut y = top;
                while y < tile.bottom() {
                    let mut x = left;
                    let mut start = x;
                    let mut last = zone;
                    while x < tile.right() {
                        let p = v.world(vec2(x, y) + Vec2::splat(step * 0.5));
                        let (z, span) = field.chart(p);
                        if z != last {
                            stripe(tile, start, x, y, step, CHART[last]);
                            start = x;
                            last = z;
                        }
                        x += step * (span * v.scale / step).floor().max(1.);
                    }
                    stripe(tile, start, tile.right(), y, step, CHART[last]);
                    y += step;
                }
            }
            left += w;
        }
        top += h;
    }
}
fn terrain(v: Projection, big: bool, d: &Island, reveal: bool, ui: &Ui, art: &crate::render::Art) {
    let a = v.area;
    block(inset(a, -3.), INK);
    block(a, 0x0f364d);
    let edge = v.screen(Vec2::splat(-LIMIT));
    let sea = rect(edge.x, edge.y, 2. * LIMIT * v.scale, 2. * LIMIT * v.scale);
    let Some(r) = sea.intersect(a) else { return };
    climate(v, r, &d.world);
    let origin = v.screen(Vec2::ZERO);
    let mut grid = 800. * v.scale;
    while grid < 23. {
        grid *= 2.;
    }
    while grid > if big { 124. } else { 52. } {
        grid *= 0.5;
    }
    let mut x = r.x + (origin.x - r.x).rem_euclid(grid);
    while x < r.right() {
        stripe(r, x, x + 1., r.y, r.h, 0x225f77);
        x += grid;
    }
    let mut y = r.y + (origin.y - r.y).rem_euclid(grid);
    while y < r.bottom() {
        stripe(r, r.x, r.right(), y, 1., 0x225f77);
        y += grid;
    }
    for i in 0..if big { 90 } else { 12 } {
        let x = r.x + ((i * 211 + 91) as f32 + origin.x).rem_euclid(a.w);
        let y = r.y + ((i * 73 + 53) as f32 + origin.y).rem_euclid(a.h);
        stripe(r, x, x + 7., y, 2., 0x34798b);
        stripe(r, x + 8., x + 12., y + 2., 2., 0x34798b);
    }
    // 海岛用同一距离场采样，将同色横向像素合并绘制，保留主岛海岬细节。
    // 总览时让一条开挖河道至少占一个采样间隔。
    let step = if v.scale < 0.12 {
        1.5
    } else if big {
        3.
    } else {
        2.
    };
    let lo = v.screen(vec2(-525., -375.)).max(r.point());
    let hi = v.screen(vec2(525., 375.)).min(r.point() + r.size());
    let tide = crate::shore::width(d.time);
    let cuts = coastline::nearby(v, lo, hi, d);
    let mut y = lo.y.floor();
    while y < hi.y {
        let mut x = lo.x.floor();
        let mut start = x;
        let mut last = 0;
        while x < hi.x {
            let q = v.world(vec2(x, y) + Vec2::splat(step * 0.5));
            let dist = coastline::cut(&cuts, q, base(q));
            let color = if dist > 58. {
                0
            } else if dist >= tide {
                crate::ocean_zone::RIM[1]
            } else if dist > -33. {
                0xffdb8c
            } else if dist > -95. {
                0x89c773
            } else {
                0x6cb261
            };
            if color != last {
                if last != 0 {
                    stripe(r, start, x, y, step, last);
                }
                last = color;
                start = x;
            }
            x += step;
        }
        if last != 0 {
            stripe(r, start, x, y, step, last);
        }
        y += step;
    }
    for island in &d.world.isles {
        let p = v.screen(island.p);
        let radius = (island.r * 1.16 + 55.) * v.scale;
        let lo = (p - Vec2::splat(radius)).max(r.point());
        let hi = (p + Vec2::splat(radius)).min(r.point() + r.size());
        if lo.x >= hi.x || lo.y >= hi.y {
            continue;
        }
        // 总览时跳过未知的小岛，避免为数百座黑雾下的岛逐一计算岸线。
        if radius < 7. && v.visible(p, 6.) {
            if reveal || d.explored.contains(island.p) {
                draw_circle(
                    p.x,
                    p.y,
                    (radius * 0.70).clamp(2., 5.),
                    col(island.colors()[0]),
                );
            }
            continue;
        }
        let colors = island.colors();
        let shallow = crate::ocean_zone::RIM[crate::ocean_zone::zone(island.biome)];
        let cuts = coastline::nearby(v, lo, hi, d);
        let step = if v.scale < 0.12 { 1.5 } else { step };
        let mut y = lo.y;
        while y < hi.y {
            let mut start = lo.x;
            let mut x = lo.x;
            let mut prev = 0;
            while x < hi.x {
                let q = v.world(vec2(x, y) + Vec2::splat(step * 0.5));
                let dist = coastline::cut(&cuts, q, island.distance(q));
                let color = if dist > 55. {
                    0
                } else if dist >= tide {
                    shallow
                } else if dist > -24. {
                    0xffdb8c
                } else if dist > -0.34 * island.r {
                    colors[0]
                } else {
                    colors[1]
                };
                if prev != color {
                    if prev != 0 {
                        stripe(r, start, x, y, step, prev);
                    }
                    prev = color;
                    start = x;
                }
                x += step;
            }
            if prev != 0 {
                stripe(r, start, x, y, step, prev);
            }
            y += step;
        }
    }
    coastline::fill(v, r, d, tide);
    // 水域也是地形，必须在迷雾之前绘制。
    for (center, r) in d.water.basins(d.time) {
        let p = v.screen(center);
        let size = r * v.scale;
        if v.visible(p, size.x + 2.) {
            draw_ellipse(p.x, p.y, size.x.max(2.), size.y.max(2.), 0., col(0x208eb6));
        }
    }
    let area = Rect::new(v.world(r.point()).x, v.world(r.point()).y, r.w/v.scale,r.h/v.scale);
    art.chart_objects(d, ui, area, r, v.scale, big, reveal);
    if !reveal {
        d.explored.fog(v, r, |mask| block(mask, 0));
    }
}
fn draw_chart(v: Projection, d: &Island, ui: &Ui<'_>, art: &crate::render::Art, big: bool, goal: Option<Vec2>, reveal: bool) {
    terrain(v, big, d, reveal, ui, art);
    for (id, isle) in d.world.isles.iter().enumerate() {
        let p = v.screen(isle.p);
        if !big
            && v.visible(p, 10.)
            && (reveal || d.explored.contains(isle.p))
            && let Some(theme) = crate::ruins::theme(&d.world, id)
        {
            let size = if big { 9. } else { 6. };
            draw_poly(p.x, p.y, 4, size, 0., col(INK));
            draw_poly(p.x, p.y, 4, size - 2., 0., col(theme.accent()));
            draw_circle(p.x, p.y, 2., col(INK));
        }
    }
    let start = route::origin(d);
    if let Some(p) = goal {
        route::draw(v, start, p, big);
    }
    let badges = if big { gates::layout(v, d) } else { Vec::new() };
    if big {
        gates::draw(&badges, ui);
    }
    for (i, &m) in d.marks.iter().enumerate() {
        let p = v.screen(m);
        if v.area.contains(p) {
            pins::draw(
                d,
                i,
                v.clamp_pin(p),
                if big { 1. } else { 0.55 },
            );
        }
    }
    let p = v.screen(start);
    if v.visible(p, 9.) {
        player(p, if big { 7. } else { 5. });
    } else if big {
        let safe = inset(v.area, 12.);
        let q = p.clamp(safe.point(), safe.point() + safe.size());
        let f = (p - q).normalize_or_zero();
        let s = f.perp() * 6.;
        draw_triangle(q + f * 10., q - f * 6. + s, q - f * 6. - s, col(PAPER));
    }
    if big {
        let north = vec2(836., 150.);
        ui.text("N", north - vec2(0., 19.), 15, PAPER, 20.);
        draw_triangle(
            north - vec2(0., 8.),
            north + vec2(-7., 8.),
            north + vec2(7., 8.),
            col(GOLD),
        );
        if !CHART.contains(ui.cursor) || pins::tooltip(d, v, ui) {
            return;
        }
        if let Some(isle) = gates::hover(v, d, &badges, ui.cursor) {
            gates::tooltip(d, ui, &isle);
            return;
        }
        let cursor = v.world(ui.cursor);
        if !reveal && !d.explored.contains(cursor) {
            return;
        }
        if !inside_world(cursor) {
            return;
        }
        let sea = crate::ocean_zone::at(&d.world, cursor);
        ui.boxy(rect(94., 122., 164., 32.), INK);
        ui.text(
            crate::ocean_zone::name(sea, ui.en),
            vec2(176., 138.),
            16,
            crate::ocean_zone::RIM[sea],
            151.,
        );
        let region = d
            .world
            .region(cursor)
            .filter(|i| reveal || d.explored.contains(i.p));
        if let Some(isle) = region {
            let point = offshore::tooltip(ui.cursor, 234., 56.);
            ui.boxy(rect(point.x - 117., point.y - 28., 234., 56.), INK);
            ui.text(isle.title(ui.en), point - vec2(0., 11.), 16, PAPER, 222.);
            ui.text(
                &offshore::distance(isle.p - start, ui.en),
                point + vec2(0., 12.),
                15,
                GOLD,
                222.,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinch_preserves_anchor_and_ignores_sidebar() {
        let d = Island::default();
        let mut map = Maps::default();
        map.open(&d);
        let point = middle(CHART) + vec2(75., 44.);
        let fixed = map.view.world(point);
        let start = map.view.scale;
        map.pinch(&d, point, 0.15);
        assert!(map.view.scale > start);
        assert!(map.view.screen(fixed).distance(point) < 0.01);
        let enlarged = map.view;
        map.pinch(&d, vec2(1010., 260.), -0.2);
        assert!(map.view == enlarged);
        map.pinch(&d, point, -10.);
        assert_eq!(map.view.scale, FIT);
        map.pinch(&d, point, 10.);
        assert_eq!(map.view.scale, 1.1);
    }
    #[test]
    fn chart_fits_and_zoom_keeps_pointer() {
        let mut v = Maps::default().view;
        for x in [-LIMIT, LIMIT] {
            for y in [-LIMIT, LIMIT] {
                assert!(v.area.contains(v.screen(vec2(x, y))));
            }
        }
        let point = vec2(591., 267.);
        let world = v.world(point);
        v.zoom(point, 120.);
        assert!(v.screen(world).distance(point) < 0.01);
        for _ in 0..100 {
            v.zoom(point, 1.);
        }
        assert_eq!(v.scale, 1.1);
    }
    #[test]
    fn middle_drag_releases_without_additional_pan_or_discovery() {
        let mut map = Maps::default();
        let mut d = Island::default();
        let before = d.explored.clone();
        map.open(&d);
        assert_eq!(map.view.center, d.player);
        let mut c = Controls {
            pointer: CHART.center(),
            middle_pressed: true,
            middle_down: true,
            ..Default::default()
        };
        map.update(&mut d, &c, true);
        c.middle_pressed = false;
        c.pointer += vec2(50., -36.);
        map.update(&mut d, &c, true);
        let moved = map.view.center;
        assert!(map.view.screen(d.player).distance(c.pointer) < 0.01);
        c.middle_down = false;
        c.held = true;
        c.pointer += Vec2::X * 10.;
        map.update(&mut d, &c, true);
        assert_eq!(moved, map.view.center);
        assert_eq!(d.explored, before);
        assert!(d.marks.is_empty());
    }
    #[test]
    fn creative_pins_are_explicit_and_never_teleport_or_reveal() {
        let mut d = Island {
            rules: crate::rules::Mode::Creative,
            ..Default::default()
        };
        let mut map = Maps::default();
        let click = Controls {
            right: true,
            // 测试空海面；总览中央的地牢数字会把传送落点吸附至岛心。
            pointer: CHART.center() + Vec2::X * 235.,
            ..Default::default()
        };
        let switch = Controls {
            pressed: true,
            pointer: pins::Shape::Home.button().center(),
            ..Default::default()
        };
        let p = map.destination(&d, &click).unwrap();
        map.update(&mut d, &switch, true);
        assert_eq!(map.destination(&d, &click), None);
        map.update(&mut d, &click, true);
        assert!(map.draft.is_some());
        assert!(d.marks.is_empty());
        let confirm = Controls {
            pressed: true,
            pointer: vec2(755., 420.),
            ..Default::default()
        };
        map.update(&mut d, &confirm, true);
        assert_eq!(d.marks, [p]);
        assert!(!d.explored.contains(p));
        map.update(&mut d, &click, true);
        map.update(
            &mut d,
            &Controls {
                pointer: vec2(480., 420.),
                ..confirm
            },
            true,
        );
        assert!(d.marks.is_empty());
        map.update(&mut d, &switch, true);
        assert_eq!(map.destination(&d, &click), Some(p));
        d.marks = vec![Vec2::ZERO; MAX_PINS];
        map.update(&mut d, &switch, true);
        map.update(&mut d, &click, true);
        assert!(map.draft.is_none());
        map.update(
            &mut d,
            &Controls {
                pointer: CHART.center(),
                ..click
            },
            true,
        );
        map.update(
            &mut d,
            &Controls {
                pointer: vec2(480., 420.),
                ..confirm
            },
            true,
        );
        assert_eq!(d.marks.len(), MAX_PINS - 1);
    }
    #[test]
    fn place_and_remove_after_zoom() {
        let mut map = Maps::default();
        let mut d = Island::default();
        let p = vec2(127., -76.);
        let right = Controls {
            right: true,
            pointer: map.view.screen(p),
            ..Default::default()
        };
        let left = Controls {
            pressed: true,
            pointer: vec2(755., 420.),
            ..Default::default()
        };
        map.update(&mut d, &right, true);
        map.update(&mut d, &left, true);
        assert!(d.marks[0].distance(p) < 0.1);
        map.view.zoom(middle(CHART), 1.);
        map.update(
            &mut d,
            &Controls {
                pointer: map.view.screen(p) + vec2(3., -11.),
                ..left
            },
            true,
        );
        assert_eq!(map.target(&d), Some(d.marks[0]));
        assert!(map.draft.is_none());
        map.update(
            &mut d,
            &Controls {
                pointer: map.view.screen(p) + vec2(3., -11.),
                ..right
            },
            true,
        );
        assert!(map.draft.is_some());
        map.update(
            &mut d,
            &Controls {
                pointer: vec2(480., 420.),
                ..left
            },
            true,
        );
        assert!(d.marks.is_empty());
        assert!(map.pin_route.is_none());
        map.update(
            &mut d,
            &Controls {
                pointer: CHART.point(),
                ..right
            },
            true,
        );
        assert!(map.draft.is_none());
    }
}
