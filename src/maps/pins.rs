//! 标记外观和命名独立于坐标。输入框只保留草稿，确认时一次发出完整增量，
//! 即使联机时收到旧快照，也不会把输入中途的名称或旧下标写回房主存档。
use super::*;
use crate::feed::Pin;
use serde::{Deserialize, Serialize};

const CHARS: usize = 24;
const SHAPES: [Shape; 5] = [Shape::Flag, Shape::Home, Shape::Ore, Shape::Heart, Shape::Skull];
pub(super) const REVEAL: Rect = rect(900., 260., 280., 36.);
const SAVE: Rect = rect(711., 405., 135., 40.);
const CANCEL: Rect = rect(565., 405., 133., 40.);
const REMOVE: Rect = rect(430., 405., 121., 40.);
const FIELD: Rect = rect(430., 319., 416., 44.);

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Shape {
    #[default]
    Flag,
    Home,
    Ore,
    Heart,
    Skull,
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Label {
    shape: Shape,
    name: String,
}
pub(crate) fn is_button(p: Vec2) -> bool {
    SHAPES.into_iter().any(|s| s.button().contains(p))
}
impl Label {
    pub(crate) fn death() -> Self {
        Self { shape: Shape::Skull, name: "死亡地点".into() }
    }
    pub(crate) fn valid(&self) -> bool {
        self.name.chars().count() <= CHARS && !self.name.chars().any(char::is_control)
    }
    pub(crate) fn rename(&mut self, name: &str) {
        self.name = name
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(CHARS)
            .collect();
    }
}
pub(crate) fn valid_labels(marks: &[Vec2], labels: &[Label]) -> bool {
    labels.len() <= marks.len().min(MAX_PINS) && labels.iter().all(Label::valid)
}
fn label(d: &Island, i: usize) -> &Label {
    static OLD: Label = Label {
        shape: Shape::Flag,
        name: String::new(),
    };
    d.pin_labels.get(i).unwrap_or(&OLD)
}
impl Shape {
    fn title(self, ui: &Ui) -> &'static str {
        match self {
            Self::Flag => ui.tr("旗帜", "Flag"),
            Self::Home => ui.tr("小房屋", "House"),
            Self::Ore => ui.tr("矿石", "Ore"),
            Self::Heart => ui.tr("心形", "Heart"),
            Self::Skull => ui.tr("死亡", "Death"),
        }
    }
    pub(super) fn button(self) -> Rect {
        rect(872. + self as usize as f32 * 41., 53., 37., 40.)
    }
    // 锚点始终位于图标底部；大小地图及按钮复用同一套像素图。
    fn draw(self, p: Vec2, k: f32) {
        let (mask, color) = match self {
            Self::Flag => return flag(p, k),
            Self::Home => (
                [
                    0x010, 0x038, 0x07c, 0x0fe, 0x1ff, 0x0fe, 0x0ee, 0x0ee, 0x0ee,
                ],
                GOLD,
            ),
            Self::Ore => (
                [
                    0x038, 0x07c, 0x0de, 0x1df, 0x1ff, 0x0fe, 0x07c, 0x038, 0x010,
                ],
                0x5edfff,
            ),
            Self::Heart => (
                [
                    0x000, 0x0c6, 0x1ef, 0x1ff, 0x1ff, 0x0fe, 0x07c, 0x038, 0x010,
                ],
                0xff6095,
            ),
            Self::Skull => (
                [
                    0x0f8, 0x1fc, 0x1fe, 0x1fe, 0x1fe, 0x0ee, 0x0aa, 0x0ee, 0x000,
                ],
                0xe6e6e6,
            ),
        };
        let s = 2. * k;
        for outline in [true, false] {
            for (y, bits) in mask.into_iter().enumerate() {
                let mut x = 0;
                while x < 9 {
                    if bits & (1 << x) == 0 {
                        x += 1;
                        continue;
                    }
                    let begin = x;
                    while x < 9 && bits & (1 << x) != 0 {
                        x += 1;
                    }
                    let border = if outline { k } else { 0. };
                    block(
                        rect(
                            p.x + (begin as f32 - 4.5) * s - border,
                            p.y + (y as f32 - 9.) * s - border,
                            (x - begin) as f32 * s + border * 2.,
                            s + border * 2.,
                        ),
                        if outline { INK } else { color },
                    );
                }
            }
        }
    }
}
pub(super) struct Draft {
    p: Vec2,
    label: Label,
    new: bool,
    focused: bool,
}
impl Draft {
    fn draw(&self, ui: &Ui) {
        crate::viewport::veil(Color::new(0., 0., 0., 0.43));
        ui.boxy(rect(406., 246., 468., 222.), 0x133947);
        self.label.shape.draw(vec2(458., 295.), 1.5);
        ui.text(
            &format!(
                "{} · {}",
                if self.new {
                    ui.tr("标记命名", "Name pin")
                } else {
                    ui.tr("修改名称", "Rename pin")
                },
                self.label.shape.title(ui)
            ),
            vec2(640., 282.),
            24,
            GOLD,
            316.,
        );
        if self.focused {
            crate::panels::keyboard::request();
        }
        ui.boxy(FIELD, PAPER);
        ui.text(
            &format!("{}{}", self.label.name, if self.focused { "|" } else { "" }),
            FIELD.center(),
            20,
            INK,
            395.,
        );
        ui.text(
            ui.gesture(
                "可留空 · 最多24字 · Enter 保存 · Esc 取消",
                "Optional · 24 chars · Enter: save · Esc: cancel",
                "点按输入 · 可留空 · 最多 24 字",
                "Tap to type · Optional · Up to 24 characters",
            ),
            vec2(640., 383.),
            16,
            MINT,
            420.,
        );
        ui.button(SAVE, ui.tr("保存", "Save"), true);
        ui.button(CANCEL, ui.tr("取消", "Cancel"), false);
        if !self.new {
            ui.button(REMOVE, ui.tr("删除标记", "Delete pin"), false);
        }
        let b = crate::viewport::bounds();
        let pixel = (FIELD.center() - b.point()) / b.size()
            * vec2(screen_width(), screen_height())
            * screen_dpi_scale();
        macroquad::miniquad::window::set_ime_position(pixel.x as i32, pixel.y as i32);
    }
}
impl Maps {
    pub(crate) fn take_pin(&mut self) -> Option<Pin> {
        self.pending.take()
    }
    pub(super) fn palette(&self, d: &Island, ui: &Ui) {
        for s in SHAPES {
            let r = s.button();
            ui.boxy(
                r,
                if self.active_shape(d) == Some(s) {
                    GOLD
                } else if r.contains(ui.cursor) {
                    PAPER
                } else {
                    0x538291
                },
            );
            s.draw(
                r.center() + vec2(if s == Shape::Flag { -4. } else { 0. }, 10.),
                1.15,
            );
        }
    }
    fn active_shape(&self, d: &Island) -> Option<Shape> {
        self.shape
            .or_else(|| (!d.rules.creative()).then_some(Shape::Flag))
    }
    pub(super) fn select(&mut self, d: &Island, p: Vec2) -> bool {
        if let Some(s) = SHAPES.into_iter().find(|s| s.button().contains(p)) {
            self.shape = (self.shape != Some(s)).then_some(s);
        } else if !self.hunts && d.rules.creative() && REVEAL.contains(p) {
            self.show_all = !self.show_all;
            if self.show_all {
                self.view.center = Vec2::ZERO;
                self.view.scale = FIT;
            }
        } else {
            return false;
        }
        true
    }
    pub(super) fn pin_click(&mut self, d: &Island, c: &Controls) -> bool {
        if d.spirit || !CHART.contains(c.pointer) || !(c.pressed || c.right) {
            return false;
        }
        let draft = if let Some(i) = closest(&d.marks, self.view, c.pointer) {
            // 图形选择只影响空白处；已有标记始终点按导航、长按编辑。
            if !c.right {
                self.guide_pin(d, d.marks[i]);
                return true;
            }
            Draft {
                p: d.marks[i],
                label: label(d, i).clone(),
                new: false,
                focused: !crate::ui::touch_hints(),
            }
        } else if c.right
            && let Some(shape) = self.active_shape(d)
            && d.marks.len() < MAX_PINS
            && inside_world(self.view.world(c.pointer))
        {
            Draft {
                p: self.view.world(c.pointer),
                label: Label {
                    shape,
                    name: String::new(),
                },
                new: true,
                focused: !crate::ui::touch_hints(),
            }
        } else {
            return false;
        };
        self.drag = None;
        self.draft = Some(draft);
        true
    }
    /// 只在主循环取系统字符；地图编辑单元测试不依赖图形窗口。
    pub(crate) fn typing(&mut self, c: &mut Controls) {
        let chars: String = std::iter::from_fn(get_char_pressed).collect();
        let Some(draft) = self.draft.as_mut() else {
            return;
        };
        if c.pressed && crate::ui::touch_hints() {
            draft.focused = FIELD.contains(c.pointer);
            if draft.focused {
                crate::panels::keyboard::refocus();
            }
        }
        if !draft.focused {
            return;
        }
        macroquad::miniquad::window::set_ime_enabled(true);
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let text = if ctrl && is_key_pressed(KeyCode::V) {
            macroquad::miniquad::window::clipboard_get().unwrap_or_default()
        } else {
            chars
        };
        let name = &mut draft.label.name;
        if text.chars().any(|c| !c.is_control()) {
            let remaining = CHARS.saturating_sub(name.chars().count());
            name.extend(text.chars().filter(|c| !c.is_control()).take(remaining));
        } else if is_key_pressed(KeyCode::Backspace) {
            name.pop();
        } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            c.pointer = SAVE.center();
            c.pressed = true;
        }
    }
    pub(super) fn edit_pin(&mut self, d: &mut Island, c: &Controls) {
        let click = |r: Rect| c.pressed && r.contains(c.pointer);
        if c.back || click(CANCEL) || d.spirit {
            self.draft = None;
            return;
        }
        let draft = self.draft.as_ref().unwrap();
        let cmd = if click(REMOVE) && !draft.new {
            Pin::Remove(draft.p)
        } else if click(SAVE) {
            let mut label = draft.label.clone();
            label.name = label.name.trim().to_owned();
            if draft.new {
                Pin::Place(draft.p, label)
            } else {
                Pin::Rename(draft.p, label.name)
            }
        } else {
            return;
        };
        cmd.clone().apply(d);
        self.refresh_pin(d);
        self.pending = Some(cmd);
        self.draft = None;
    }
    pub(super) fn draw_editor(&self, ui: &Ui) {
        if let Some(draft) = &self.draft {
            if draft.new {
                let inner = inset(CHART, 18.);
                draft.label.shape.draw(
                    self.view
                        .screen(draft.p)
                        .clamp(inner.point(), inner.point() + inner.size()),
                    1.,
                );
            }
            draft.draw(ui);
        }
    }
}
pub(super) fn title<'a>(d: &'a Island, goal: Vec2, ui: &Ui) -> &'a str {
    let Some(i) = d.marks.iter().position(|&p| p == goal) else {
        return ui.tr("标记", "Pin");
    };
    let pin = label(d, i);
    if pin.name.is_empty() {
        pin.shape.title(ui)
    } else {
        &pin.name
    }
}
pub(super) fn draw(d: &Island, i: usize, p: Vec2, k: f32) {
    label(d, i).shape.draw(p, k);
}
pub(super) fn tooltip(d: &Island, v: Projection, ui: &Ui) -> bool {
    let Some(i) = closest(&d.marks, v, ui.cursor) else {
        return false;
    };
    let l = label(d, i);
    let point = offshore::tooltip(ui.cursor, 284., 62.);
    ui.boxy(rect(point.x - 142., point.y - 31., 284., 62.), INK);
    ui.text(
        if l.name.is_empty() {
            l.shape.title(ui)
        } else {
            &l.name
        },
        point - vec2(0., 12.),
        18,
        GOLD,
        269.,
    );
    ui.text(
        ui.gesture(
            "左键导航 · 右键改名或删除",
            "Left: guide · Right: rename/delete",
            "点按导航 · 长按改名或删除",
            "Tap: guide · Hold: rename/delete",
        ),
        point + vec2(0., 13.),
        15,
        PAPER,
        269.,
    );
    true
}

#[test]
fn creative_chart_and_named_pins_survive_round_trip() {
    let mut d = Island {
        rules: crate::rules::Mode::Creative,
        ..Default::default()
    };
    d.marks.clear();
    d.player = vec2(2300., -2600.);
    let mut m = Maps::default();
    let before = d.explored.clone();
    let left = |pointer| Controls {
        pressed: true,
        pointer,
        ..Default::default()
    };
    m.update(&mut d, &left(LOCATE.center()), true);
    assert!(m.destination(&d, &Controls { right: true, pointer: LOCATE.center(), ..Default::default() }).is_none());
    assert_eq!(m.target(&d), None);
    m.open(&d);
    assert_eq!(m.view.center, d.player);
    assert!(!m.show_all);
    assert_eq!(m.view.scale, 0.34);
    m.update(&mut d, &left(REVEAL.center()), true);
    assert!(m.show_all);
    assert_eq!(m.view.scale, FIT);
    m.open(&d);
    assert_eq!(m.view.center, d.player);
    assert!(!m.show_all);
    m.update(&mut d, &left(REVEAL.center()), true);
    assert!(m.show_all);
    for (i, s) in SHAPES.iter().enumerate() {
        let pointer = CHART.center() + vec2(45. * (i + 1) as f32, 0.);
        let right = Controls {
            pointer,
            right: true,
            ..Default::default()
        };
        assert!(m.destination(&d, &right).is_some(), "{i:?}");
        m.update(&mut d, &left(s.button().center()), true);
        assert!(m.destination(&d, &right).is_none(), "{i:?}");
        m.update(&mut d, &right, true);
        let draft = m.draft.as_mut().unwrap();
        draft.label.rename("  旧港  ");
        m.update(&mut d, &left(SAVE.center()), true);
        assert_eq!(label(&d, i).shape, *s);
        assert_eq!(label(&d, i).name, "旧港");
        m.update(&mut d, &right, true);
        m.draft.as_mut().unwrap().label.rename("新港 Bay");
        m.update(&mut d, &left(SAVE.center()), true);
        assert_eq!(label(&d, i).name, "新港 Bay");
        m.open(&d);
        assert_eq!(m.view.center, d.player);
    }
    let loaded: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    assert_eq!(loaded.pin_labels, d.pin_labels);
    assert!(!m.show_all);
    assert_eq!(before, d.explored);
}

#[test]
fn death_pin_marks_and_removes_correctly_after_reload() {
    use crate::feed::Pin;
    let mut d = Island::default();
    d.marks.clear();
    d.marks.push(d.player);
    d.pin_labels.push(Label::death());
    let mut map = Maps::default();
    map.open(&d);
    assert_eq!(map.view.screen(d.player), CHART.center());
    let saved: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    assert_eq!(label(&saved,0).shape, Shape::Skull);
    assert_eq!(label(&saved,0).name, "死亡地点");
    let near = map.view.screen(d.player) + vec2(3., -5.);
    assert!(CHART.contains(near));
    map.update(&mut d, &Controls { pointer: near, right: true, ..Default::default() }, true);
    assert!(map.draft.is_some());
    map.update(&mut d, &Controls { pointer: REMOVE.center(), pressed: true, ..Default::default()}, true);
    assert!(d.marks.is_empty());
    assert!(d.pin_labels.is_empty());
    Pin::Remove(d.player).apply(&mut d);
    assert!(d.marks.is_empty());
}
