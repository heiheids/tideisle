//! 铁匠副页复用主机同步的交易状态。选中真实背包槽，不按物品 ID 合并同款。
use super::*;
use crate::{gear, items::Stack};

pub(super) const OPEN: Rect = Rect::new(891., 634., 210., 39.);
const BACK: Rect = Rect::new(190., 591., 184., 50.);
const APPLY: Rect = Rect::new(715., 507., 335., 48.);
const EMPTY: usize = 65;

fn cell(i: usize) -> Rect {
    Rect::new(
        190. + (i % 8) as f32 * 52.,
        188. + (i / 8) as f32 * 48.,
        47.,
        44.,
    )
}
fn weapon(s: Stack) -> bool {
    s.n == 1 && gear::weapon(s.id) && gear::valid(s)
}

pub(super) fn update(d: &mut Island, c: &Controls, status: &mut usize) -> bool {
    let page = *status >> 8;
    if page == 0 {
        if !c.pressed || !OPEN.contains(c.pointer) {
            return false;
        }
        let hand = 56 + d.selected;
        let selected = std::iter::once(hand)
            .chain(0..64)
            .find(|&i| weapon(d.bag[i]));
        *status = selected.map_or(EMPTY, |i| i + 1) << 8;
    } else if c.pressed {
        if BACK.contains(c.pointer) {
            *status = 0;
        } else if let Some(i) = (0..64).find(|&i| cell(i).contains(c.pointer) && weapon(d.bag[i])) {
            *status = (i + 1) << 8;
        } else if page <= 64 && APPLY.contains(c.pointer) {
            *status = (page << 8)
                | if gear::reforge(&mut d.bag, page - 1, d.rules.creative()) {
                    1
                } else {
                    2
                };
        }
    }
    true // 副页内点击永不穿透到交易、赠礼。
}

pub(super) fn draw(d: &Island, u: &Ui, page: usize, result: usize) {
    u.text(
        u.tr("背包 · 选择武器", "Bag · select a weapon"),
        vec2(395., 165.),
        21,
        MINT,
        400.,
    );
    for (i, &s) in d.bag.iter().take(64).enumerate() {
        let r = cell(i);
        let active = weapon(s);
        let color = if i + 1 == page {
            GOLD
        } else if active && r.contains(u.cursor) {
            MINT
        } else if active {
            0x256071
        } else if i >= 56 {
            0x214859
        } else {
            0x142635
        };
        u.boxy(r, color);
        if active {
            u.icon(s.id, r.center(), 41.);
            gear::badges(s, r);
        }
    }
    u.button(BACK, u.tr("返回交易", "Back to trade"), false);
    u.boxy(Rect::new(651., 154., 458., 412.), 0x193f4c);
    let row = |text: &str, y, size, color| u.text(text, vec2(880., y), size, color, 413.);
    let Some(&s) = d.bag.get(page - 1).filter(|&&s| weapon(s)) else {
        row(
            u.tr("请携带武器再来重铸", "Bring a weapon to reforge"),
            353.,
            23,
            GOLD,
        );
        return;
    };
    u.icon(s.id, vec2(880., 197.), 72.);
    row(
        &format!(
            "{} · {}",
            items::name(s.id, d.en),
            gear::GRADES[s.roll.grade as usize][d.en as usize]
        ),
        246.,
        25,
        gear::COLORS[s.roll.grade as usize],
    );
    for (i, &attr) in s.roll.mods.iter().take(gear::cap(s)).enumerate() {
        let label = if attr == 0 {
            u.tr("空槽", "Open socket").to_owned()
        } else {
            gear::label(attr, d.en)
        };
        row(&label, 280. + i as f32 * 26., 19, PAPER);
    }
    row(
        &format!(
            "{}   {} / {}",
            u.tr("重铸", "Reforged"),
            s.reforges,
            gear::REFORGE_LIMIT
        ),
        374.,
        23,
        GOLD,
    );
    let mut ready = false;
    if let Some((id, n)) = gear::price(s) {
        let stock = items::count(&d.bag, id);
        ready = d.rules.creative() || stock >= n;
        u.icon(id, vec2(715., 416.), 37.);
        u.text(
            &format!(
                "{} ×{}  ·  {} {}",
                items::name(id, d.en),
                n,
                u.tr("持有", "Owned"),
                stock
            ),
            vec2(910., 416.),
            19,
            PAPER,
            321.,
        );
    }
    let label = if s.reforges >= gear::REFORGE_LIMIT {
        u.tr("已达重铸上限", "Limit reached")
    } else if !ready {
        u.tr("材料不足", "Not enough materials")
    } else if d.rules.creative() {
        u.tr("免费重铸", "Reforge for free")
    } else {
        u.tr("确认重铸", "Reforge now")
    };
    if result == 1 {
        row(
            u.tr("重铸成功 · 已更新属性", "Reforged · stats updated"),
            471.,
            20,
            MINT,
        );
    }
    u.button(APPLY, label, ready);
    u.text(
        u.tr(
            "重铸将替换品质和全部词条，已镶符文不返还。",
            "Quality and all affixes reroll. Socketed runes are lost.",
        ),
        vec2(750., 603.),
        19,
        GOLD,
        690.,
    );
    u.text(
        if d.rules.creative() {
            u.tr(
                "创造模式免耗材。固有毒、冰属性保留。",
                "No materials spent. Innate Venom and Chill remain.",
            )
        } else {
            u.tr(
                "每次多耗 1 份材料。固有毒、冰属性保留。",
                "Each round costs one more. Innate Venom and Chill remain.",
            )
        },
        vec2(750., 636.),
        18,
        PAPER,
        690.,
    );
}

#[test]
fn slot_choice_and_hidden_trade_are_isolated() {
    let mut d = Island::default();
    d.bag.fill(Stack::default());
    d.bag[1] = Stack {
        id: 360,
        n: 1,
        ..Default::default()
    };
    d.bag[2] = d.bag[1];
    d.bag[3] = Stack {
        id: 19,
        n: 2,
        ..Default::default()
    };
    let mut status = 0;
    let mut click = |r: Rect| {
        let c = Controls {
            pointer: r.center(),
            pressed: true,
            ..Default::default()
        };
        assert!(update(&mut d, &c, &mut status));
    };
    for r in [OPEN, cell(2), APPLY, APPLY, BACK] {
        click(r);
    }
    assert_eq!(status, 0);
    assert_eq!(
        (d.bag[1].reforges, d.bag[2].reforges, d.bag[3].n),
        (0, 1, 1)
    );
}
