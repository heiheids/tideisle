//! 设备交互使用世界中现有的槽位，不持有拖动中的临时物品。
//! 客户端只上报点击位置；房主按当前库存核算整笔转移，满格时不会丢失物品。
mod lathe;
mod storage;
#[cfg(test)]
mod tests;
mod work;

use super::{Transfer, Unit, catalog::*, production};
use crate::{
    input::Controls,
    items::{self, Recipe, Stack},
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;

const CARD: u32 = 0x1b4351;
const WELL: u32 = 0x102e3c;
const WARN: u32 = 0xff9477;
const CLOSE: Rect = Rect::new(1110., 42., 130., 42.);
const TURN: Rect = Rect::new(825., 42., 270., 42.);
const MID: f32 = 842.;
const RETURN: Rect = Rect::new(454., 42., 338., 42.);

#[derive(Clone, Copy, PartialEq)]
enum Grid {
    Bag,
    Cargo,
    Input,
    Output,
    Lube,
    Service,
    Single,
    Internal,
    Fuel,
}
impl Grid {
    // 同一份布局用于绘制和命中测试，方格之间的空隙不响应点击。
    fn cell(self, i: usize) -> Rect {
        let (x, y, pitch, columns) = match self {
            Self::Bag => (40., 153., 48., 8),
            Self::Cargo => (453., 153., 39., 20),
            Self::Input => (488., 462., 50., 6),
            Self::Output => (952., 462., 50., 4),
            Self::Lube => (825., 462., 50., 1),
            Self::Service => (482., 540., 50., 1),
            Self::Single => (613., 462., 50., 1),
            Self::Internal => (922., 462., 48., 6),
            Self::Fuel => (666., 462., 50., 1),
        };
        Rect::new(
            x + (i % columns) as f32 * pitch,
            y + (i / columns) as f32 * pitch,
            pitch - 2.,
            pitch - 2.,
        )
    }
    fn hit(self, items: &[Stack], p: Vec2) -> Option<usize> {
        (0..items.len()).find(|&i| self.cell(i).contains(p))
    }
    fn draw(self, u: &Ui, items: &[Stack]) -> Option<Stack> {
        let mut hovered = None;
        for (i, &s) in items.iter().enumerate() {
            let r = self.cell(i);
            let on = r.contains(u.cursor);
            let tint = if on {
                GOLD
            } else if self == Self::Bag && i >= 56 {
                0x326764
            } else {
                WELL
            };
            u.boxy(r, tint);
            if s.n == 0 {
                continue;
            }
            if on {
                hovered = Some(s);
            }
            u.icon(s.id, r.center(), r.w - 5.);
            crate::gear::border(s, r);
            if s.n > 1 {
                let x = r.x + r.w - 13.;
                let y = r.y + r.h - 8.;
                draw_rectangle(x - 12., y - 7., 24., 14., Color::from_hex(WELL));
                u.text(&s.n.to_string(), vec2(x, y), 14, PAPER, 23.);
            }
        }
        hovered
    }
}

fn input_grid(id: usize) -> Grid {
    match id {
        CONTAINER => Grid::Cargo,
        GENERATOR => Grid::Fuel,
        PUMP | LOGGER | STILL | KILN => Grid::Single,
        _ => Grid::Input,
    }
}
fn output_grid(id: usize) -> Grid {
    if matches!(id, MINER | PUMP | LOGGER) {
        Grid::Internal
    } else {
        Grid::Output
    }
}
fn oil_grid(id: usize) -> Grid {
    if id == STORAGE {
        Grid::Service
    } else {
        Grid::Lube
    }
}

/// 单件或整堆原样交接。装备、符石使用 put，不能重掷词条或抹去重铸次数。
fn move_stack(from: &mut Stack, to: &mut [Stack], one: bool) {
    if from.n == 0 {
        return;
    }
    let n = if one { 1 } else { from.n };
    if items::put(to, Stack { n, ..*from }) {
        from.n -= n;
        if from.n == 0 {
            *from = Stack::default();
        }
    }
}

fn deposit(s: &mut Stack, m: &mut Unit, one: bool) {
    match m.id {
        // 单段传送带或管道只有一个在途槽。其余设备输出槽不允许放入。
        BELT => move_stack(s, &mut m.output, one),
        PIPE if matches!(s.id, OIL | FUEL | LUBE) => move_stack(s, &mut m.output, one),
        PIPE | CABLE | ROAD | LATHE => (),
        CONTAINER => move_stack(s, &mut m.input, one),
        _ if !crate::gear::unique(s.id) && production::accepts(m, s.id) => {
            // 与自动配送共用接收上限，避免首批原料占满槽位，给其余配料留空间。
            let n = s.n.min(production::capacity(m, s.id));
            let mut batch = Stack { n, ..*s };
            move_stack(&mut batch, m.intake(s.id), one);
            s.n -= n - batch.n;
            if s.n == 0 {
                *s = Stack::default();
            }
        }
        _ => (),
    }
}

/// 仅扫过起始一侧，避免拖过两栏时把刚存进的东西又取出。
#[derive(Default)]
pub(crate) struct Sweep(Option<(usize, Vec2, bool)>);
impl Sweep {
    pub(crate) fn update(&mut self, d: &mut Island, idx: usize, c: &Controls) -> bool {
        if !c.shift || !(c.right || c.right_held) || c.back || c.bag || c.pack {
            self.0 = None;
            return update(d, idx, c);
        }
        let Some(m) = d.world.factory.units.get(idx) else { return true };
        if matches!(m.id, LATHE | FARM | STORAGE) { return update(d, idx, c); }
        let p = c.pointer;
        if !p.is_finite() { self.0 = None; return false; }
        let (previous, bag) = match self.0 {
            Some((k, q, bag)) if k == idx && !c.right => (q, bag),
            _ => (p, p.x < 438.),
        };
        self.0 = Some((idx, p, bag));
        if p == previous && !c.right { return false; }
        let steps = (p.distance(previous) / 8.).ceil().clamp(1., 240.) as usize;
        for i in 1..=steps {
            let point = previous.lerp(p, i as f32 / steps as f32);
            if (point.x < 438.) != bag { continue; }
            let m = &mut d.world.factory.units[idx];
            if bag {
                if let Some(j) = Grid::Bag.hit(&d.bag, point) { deposit(&mut d.bag[j], m, false); }
            } else if let Some(j) = input_grid(m.id).hit(&m.input, point) {
                move_stack(&mut m.input[j], &mut d.bag, false);
            } else if let Some(j) = output_grid(m.id).hit(&m.output, point) {
                move_stack(&mut m.output[j], &mut d.bag, false);
            } else if production::mechanical(m.id) && oil_grid(m.id).cell(0).contains(point) {
                move_stack(&mut m.lube, &mut d.bag, false);
            }
        }
        false
    }
}

pub fn update(d: &mut Island, idx: usize, c: &Controls) -> bool {
    let p = c.pointer;
    if c.back || c.bag || c.pack || c.pressed && CLOSE.contains(p) {
        return true;
    }
    let Some(m) = d.world.factory.units.get_mut(idx) else {
        return true;
    };
    if c.middle_pressed && d.rules.creative() {
        let slot = |grid: Grid, slots: &[Stack]| grid.hit(slots, p).map(|i| slots[i]);
        let src = slot(Grid::Bag, &d.bag)
            .or_else(|| slot(input_grid(m.id), &m.input))
            .or_else(|| slot(output_grid(m.id), &m.output))
            .or_else(|| slot(oil_grid(m.id), std::slice::from_ref(&m.lube)));
        if let Some(s) = src.filter(|s| s.n > 0) {
            crate::game::sample::copy(d, s, c.shift);
        }
        return false;
    }
    if m.id == FARM {
        return true;
    }
    if c.pressed && TURN.contains(p) {
        m.direction = (m.direction % 4 + 1) % 4;
        if m.id == BELT {
            d.belt_direction = m.direction;
        }
        return false;
    }
    if (c.pressed || c.right)
        && RETURN.contains(p)
        && let Some(s) = m.returns.last_mut()
    {
        move_stack(s, &mut d.bag, c.right);
        if s.n == 0 {
            m.returns.pop();
        }
        return false;
    }
    if m.id != LATHE && (c.pressed || c.right) {
        if production::mechanical(m.id) && oil_grid(m.id).cell(0).contains(p) {
            move_stack(&mut m.lube, &mut d.bag, c.right);
            return false;
        }
        if let Some(i) = Grid::Bag.hit(&d.bag, p) {
            if m.id == STORAGE {
                if c.pressed && d.bag[i].n != 0 {
                    m.filter = Some(d.bag[i].id);
                }
            } else {
                deposit(&mut d.bag[i], m, c.right);
            }
            return false;
        }
        if let Some(i) = input_grid(m.id).hit(&m.input, p) {
            move_stack(&mut m.input[i], &mut d.bag, c.right);
            return false;
        }
        if let Some(i) = output_grid(m.id).hit(&m.output, p) {
            move_stack(&mut m.output[i], &mut d.bag, c.right);
            return false;
        }
    }
    match m.id {
        STORAGE => storage::update(m, c),
        LATHE => lathe::update(m, &mut d.bag, c, d.rules.creative()),
        _ => work::update(m, c),
    }
    false
}

fn direction(u: &Ui, dir: u8) -> &'static str {
    match dir % 4 {
        0 => u.tr("右", "East"),
        1 => u.tr("下", "South"),
        2 => u.tr("左", "West"),
        _ => u.tr("上", "North"),
    }
}

fn line(u: &Ui, y: f32, text: &str, tint: u32) {
    u.text(text, vec2(MID, y), 18, tint, 760.);
}

pub fn draw(d: &Island, idx: usize, u: &Ui) {
    let Some(m) = d.world.factory.units.get(idx) else {
        return;
    };
    let b = crate::viewport::bounds();
    draw_rectangle(b.x, b.y, b.w, b.h, Color::new(0.02, 0.08, 0.13, 0.63));
    u.boxy(Rect::new(16., 22., 1248., 676.), INK);
    u.boxy(Rect::new(30., 100., 404., 527.), CARD);
    u.boxy(Rect::new(444., 100., 797., 527.), CARD);
    u.icon(m.id, vec2(69., 63.), 60.);
    u.text(items::name(m.id, u.en), vec2(244., 63.), 27, GOLD, 285.);
    if let Some(s) = m.returns.last() {
        u.button(
            RETURN,
            &format!(
                "{} · {} ×{} ({})",
                u.tr("取回旧货", "Reclaim"),
                items::name(s.id, u.en),
                s.n,
                m.returns.len()
            ),
            true,
        );
    } else {
        u.text(
            u.tr("工业设施  /  操作台", "INDUSTRY  /  CONTROL"),
            vec2(617., 63.),
            18,
            MINT,
            354.,
        );
    }
    u.button(
        TURN,
        &format!(
            "{}: {}   /   {}",
            u.tr("正面", "Front"),
            direction(u, m.direction),
            u.tr("旋转", "Rotate")
        ),
        false,
    );
    u.button(CLOSE, u.gesture("关闭  Esc", "Close  Esc", "关闭", "Close"), false);
    let count = d.bag.iter().filter(|s| s.n != 0).count();
    u.text(
        &format!("{}   {count} / 64", u.tr("背包", "Inventory")),
        vec2(232., 127.),
        20,
        GOLD,
        350.,
    );
    let mut hovered = Grid::Bag.draw(u, &d.bag);
    u.text(
        u.tr("绿色底行为快捷栏", "Teal row: hotbar"),
        vec2(232., 567.),
        17,
        MINT,
        355.,
    );
    u.text(
        if m.id == LATHE {
            u.tr("机床自动取用背包材料", "Uses inventory materials directly.")
        } else if m.id == STORAGE {
            u.tr("点背包物品设过滤，不消耗物品", "Tap an item to set the filter. No cost.")
        } else {
            u.gesture("右键单件 · Shift＋右键滑动整堆转移", "Right: one · Shift + right drag: stacks", "满格时整堆转移取消，可长按逐个转移", "Not enough space? Hold to move one.")
        },
        vec2(232., 598.),
        16,
        PAPER,
        363.,
    );
    match m.id {
        CONTAINER => {
            let used = m.input.iter().filter(|s| s.n != 0).count();
            line(
                u,
                127.,
                &format!(
                    "{}   20 x 10    /    {used} {}",
                    u.tr("集装箱", "Cargo"),
                    u.tr("格已用", "slots filled")
                ),
                GOLD,
            );
            line(
                u,
                567.,
                u.tr(
                    "材料每格可存 500 个，装备独立存放并保留词条。",
                    "500 per stack. Equipment keeps its attributes and takes its own slot.",
                ),
                PAPER,
            );
            line(u,598.,u.tr("将储存机背面紧贴箱壁，正面朝向机器或传送带。", "Place a storage unit with its back to the container and its front facing a belt or machine."), MINT);
        }
        LATHE => lathe::draw(d, m, u),
        STORAGE => storage::draw(d, m, u),
        _ => work::draw(d, m, u),
    }
    if m.id != LATHE {
        hovered = input_grid(m.id).draw(u, &m.input).or(hovered);
        hovered = output_grid(m.id).draw(u, &m.output).or(hovered);
        if production::mechanical(m.id) && (m.id != STORAGE || m.lube.n > 0) {
            hovered = oil_grid(m.id)
                .draw(u, std::slice::from_ref(&m.lube))
                .or(hovered);
        }
    }
    let info = if let Some(s) = hovered {
        let mut text = format!("{}  x {}", items::name(s.id, u.en), s.n);
        for v in s.roll.mods.into_iter().filter(|&v| v > 0) {
            text.push_str("    /    ");
            text.push_str(&crate::gear::label(v, u.en));
        }
        text
    } else {
        match m.id {
            LATHE => u.tr("点击列表选择配方，再制作一批。", "Click a recipe, then craft a batch."),
            STORAGE => u.tr("过滤同时用于进箱和出箱；修改速率后重新计时。", "Filters apply both ways. Changing the rate restarts the timer."),
            CABLE | ROAD => u.tr("点击上方旋转按钮更改朝向。", "Use Rotate to change direction."),
            _ => u.gesture("点击背包放入，点击设备槽取回    /    左键整堆    ·    右键单件", "Click inventory to deposit or machine to withdraw    /    Left: stack    ·    Right: one", "点背包放入，点设备槽取回    /    点按整堆    ·    长按单件", "Tap bag to deposit or machine to withdraw    /    Tap: stack    ·    Hold: one"),
        }.into()
    };
    u.text(&info, vec2(640., 660.), 19, GOLD, 1170.);
}
