//! 铁匠零件加工。客户端仅提交点击；主机检查材料、背包和随机判定后一次结算。
use super::*;
use crate::industry::catalog::{ALLOY, BEARING, LATHE, SHAFT};

pub(super) const PAGE: usize = 66;
pub(super) const OPEN: Rect = Rect::new(672., 634., 210., 39.);
const BACK: Rect = Rect::new(184., 589., 192., 53.);
const PARTS: [(usize, u32); 2] = [(BEARING, 10), (SHAFT, 30)];
const CHANCE: u32 = 30;
const FAIL_LIMIT: u8 = 4;
const MISSING: usize = 1;
const FULL: usize = 2;
const FAILED: usize = 3;
const MADE: usize = 4;

fn apply(index: usize) -> Rect {
    Rect::new(227. + index as f32 * 478., 432., 348., 53.)
}

// 先在副本上扣料，允许恰好用完的材料格接收成品；放不下不扣料，也不抽签。
fn prepare(d: &Island, index: usize) -> Result<items::Bag, usize> {
    let (part, cost) = PARTS[index];
    let mut bag = d.bag.clone();
    if !d.rules.creative() && !items::take(&mut bag, ALLOY, cost) {
        return Err(MISSING);
    }
    if !items::fits(&bag, part, 1) {
        return Err(FULL);
    }
    Ok(bag)
}

fn attempt(d: &mut Island, index: usize, roll: impl FnOnce() -> u32) -> usize {
    let mut bag = match prepare(d, index) {
        Ok(bag) => bag,
        Err(code) => return code,
    };
    let bearing = PARTS[index].0 == BEARING;
    let success =
        d.rules.creative() || (bearing && d.bearing_failures >= FAIL_LIMIT) || roll() < CHANCE;
    if success && !items::add(&mut bag, PARTS[index].0, 1) {
        return FULL;
    }
    d.bag = bag;
    if bearing {
        d.bearing_failures = if success { 0 } else { d.bearing_failures + 1 };
    }
    if success { MADE + index } else { FAILED }
}

pub(super) fn update(d: &mut Island, c: &Controls, status: &mut usize) -> bool {
    match *status >> PAGE_BITS {
        0 if c.pressed && OPEN.contains(c.pointer) => *status = PAGE << PAGE_BITS,
        PAGE => {
            if c.pressed {
                if BACK.contains(c.pointer) {
                    *status = 0;
                } else if let Some(index) = (0..PARTS.len()).find(|&i| apply(i).contains(c.pointer))
                {
                    // 即使按住 Shift 也只试制一件，避免瞬间消耗整组合金。
                    *status = (PAGE << PAGE_BITS)
                        | attempt(d, index, || macroquad::rand::gen_range(0, 100));
                }
            }
        }
        _ => return false,
    }
    true
}

pub(super) fn draw(d: &Island, u: &Ui, result: usize) {
    let free = d.rules.creative();
    let owned = |id| items::count(&d.bag, id);
    u.icon(LATHE, vec2(225., 179.), 67.);
    u.text(
        u.tr(
            "工作台制作机床 · 先备好 2 个轴承和 1 根主轴",
            "Lathe at workbench · first get 2 bearings and 1 spindle",
        ),
        vec2(565., 179.),
        22,
        GOLD,
        592.,
    );
    u.icon(ALLOY, vec2(911., 179.), 42.);
    u.text(
        &format!("{} × {}", items::name(ALLOY, d.en), owned(ALLOY)),
        vec2(1015., 179.),
        20,
        PAPER,
        158.,
    );
    for (i, (id, cost)) in PARTS.into_iter().enumerate() {
        let x = apply(i).center().x;
        let row = |s: &str, y, size, color| u.text(s, vec2(x, y), size, color, 386.);
        u.boxy(Rect::new(x - 217., 222., 434., 287.), 0x193f4c);
        u.icon(id, vec2(x, 274.), 81.);
        row(
            &format!(
                "{}  ·  {} {}",
                items::name(id, d.en),
                u.tr("持有", "Owned"),
                owned(id)
            ),
            336.,
            26,
            PAPER,
        );
        let guaranteed = id == BEARING && d.bearing_failures >= FAIL_LIMIT;
        row(
            &format!(
                "{} × {cost}  ·  {} {}%",
                items::name(ALLOY, d.en),
                u.tr("成功率", "Chance"),
                if free || guaranteed { 100 } else { CHANCE }
            ),
            374.,
            21,
            GOLD,
        );
        if !free && id == BEARING {
            row(
                &format!(
                    "{} {}/{FAIL_LIMIT} · {}",
                    u.tr("连续失败", "Failures"),
                    d.bearing_failures,
                    u.tr("满 4 次后下次必成", "Guaranteed after 4 failures")
                ),
                407.,
                17,
                MINT,
            );
        }
        let ready = prepare(d, i);
        let label = match ready {
            Err(MISSING) => u.tr("合金不足", "Not enough alloy"),
            Err(_) => u.tr("背包已满", "Bag full"),
            Ok(_) if free => u.tr("免费加工 × 1", "Make one for free"),
            Ok(_) if guaranteed => u.tr("保底加工 × 1", "Guaranteed × 1"),
            Ok(_) => u.tr("试制 × 1", "Try once"),
        };
        u.button(apply(i), label, ready.is_ok());
    }
    let (note, color) = match result {
        MISSING => (
            u.tr("合金不足，未开工。", "Not enough alloy. No charge."),
            GOLD,
        ),
        FULL => (
            u.tr(
                "请为成品腾出空间，未扣材料。",
                "Make room for the part. No charge.",
            ),
            GOLD,
        ),
        FAILED => (
            u.tr("试制失败 · 本次合金已损耗。", "Trial failed · alloy spent."),
            0xff9384,
        ),
        MADE => (u.tr("试制成功 · 轴承 +1", "Success · Bearing +1"), MINT),
        n if n == MADE + 1 => (u.tr("试制成功 · 主轴 +1", "Success · Spindle +1"), MINT),
        _ => (
            u.tr(
                "铁匠：有了机床，轴承就不用再看我手气了。",
                "Smith: With a lathe, bearings won’t depend on my luck.",
            ),
            MINT,
        ),
    };
    u.text(note, vec2(640., 547.), 22, color, 880.);
    u.button(BACK, u.tr("返回交易", "Back to trade"), false);
    u.text(
        if free {
            u.tr(
                "创造模式：免材料，必定成功。",
                "Creative: no materials spent, guaranteed success.",
            )
        } else {
            u.tr(
                "轴承成功后保底清零；主轴独立试制。失败仍消耗本次用料。",
                "Bearing success resets the streak. Spindles roll separately. Failed trials cost alloy.",
            )
        },
        vec2(750., 615.),
        20,
        GOLD,
        690.,
    );
}

#[cfg(test)]
mod tests;
