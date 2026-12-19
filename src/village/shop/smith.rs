//! 铁匠副页复用主机同步的交易状态。选中真实背包槽，不按物品 ID 合并同款。
use super::*;
use crate::{gear, items::Stack};

pub(super) const OPEN: Rect = Rect::new(891., 634., 210., 39.);
const BACK: Rect = Rect::new(190., 591., 184., 50.);
const APPLY: Rect = Rect::new(666., 507., 210., 48.);
const SALVAGE: Rect = Rect::new(887., 507., 210., 48.);
const EMPTY: usize = 65;

fn cell(i: usize) -> Rect {
    Rect::new(
        190. + (i % 8) as f32 * 52.,
        188. + (i / 8) as f32 * 48.,
        47.,
        44.,
    )
}
fn eligible(s: Stack) -> bool {
    s.n == 1 && gear::equipment(s.id) && gear::valid(s)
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
            .find(|&i| eligible(d.bag[i]));
        *status = selected.map_or(EMPTY, |i| i + 1) << 8;
    } else if c.pressed {
        if BACK.contains(c.pointer) {
            *status = 0;
        } else if let Some(i) = (0..64).find(|&i| cell(i).contains(c.pointer) && eligible(d.bag[i]))
        {
            *status = (i + 1) << 8;
        } else if page <= 64 && SALVAGE.contains(c.pointer) {
            if !eligible(d.bag[page - 1]) {
                return true;
            }
            if *status & 255 != 3 {
                *status = (page << 8) | 3;
            } else if let Some(n) = gear::salvage(&mut d.bag, page - 1) {
                *status = (EMPTY << 8) | (10 + n as usize);
            } else {
                *status = (page << 8) | 4;
            }
        } else if page <= 64 && APPLY.contains(c.pointer) && gear::weapon(d.bag[page - 1].id) {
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
        u.tr("背包 · 选择武器或装备", "Bag · select gear"),
        vec2(395., 165.),
        21,
        MINT,
        400.,
    );
    for (i, &s) in d.bag.iter().take(64).enumerate() {
        let r = cell(i);
        let active = eligible(s);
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
    if result >= 10 {
        let n = result - 10;
        row(
            &format!(
                "{} {n}",
                u.tr("拆解完成 · 回收原料数量", "Salvaged · materials recovered:")
            ),
            343.,
            21,
            GOLD,
        );
        row(
            u.tr("选择下一件装备", "Select another item"),
            387.,
            18,
            MINT,
        );
        return;
    }
    let Some(&s) = d.bag.get(page - 1).filter(|&&s| eligible(s)) else {
        row(
            u.tr("请将要拆解的装备放进背包", "Place equipment in your bag"),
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
    if gear::weapon(s.id) {
        row(
            &format!(
                "{} {}/{}",
                u.tr("重铸", "Reforged"),
                s.reforges,
                gear::REFORGE_LIMIT
            ),
            374.,
            21,
            GOLD,
        );
    } else {
        row(
            u.tr("防具与饰品只能拆解", "Armor and charms: salvage only"),
            385.,
            19,
            MINT,
        );
    }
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
    } else if result == 3 {
        row(
            u.tr(
                "不可撤销 · 再点一次确认拆解",
                "Irreversible · click again to confirm",
            ),
            467.,
            18,
            0xff9776,
        );
    } else if result == 4 {
        row(
            u.tr("空间不足，装备已保留", "Bag full · item kept"),
            467.,
            18,
            GOLD,
        );
    }
    if gear::weapon(s.id) {
        u.button(APPLY, label, ready);
    }
    u.button(
        SALVAGE,
        if result == 3 {
            u.tr("确认拆解", "Confirm salvage")
        } else {
            u.tr("拆解 0%–30%", "Salvage 0–30%")
        },
        result == 3,
    );
    u.text(
        u.tr(
            "重铸替换词条，拆解销毁装备；均不返还符文。",
            "Reforge replaces affixes; salvage destroys gear. Runes are lost.",
        ),
        vec2(750., 596.),
        18,
        GOLD,
        690.,
    );
    u.text(
        u.tr(
            "随机回收 0%–30% 原料，可能为零；小配方按概率返还一份。",
            "Recover 0–30%, possibly nothing. Small recipes may yield one unit.",
        ),
        vec2(750., 632.),
        17,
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

#[test]
fn salvage_requires_confirmation_for_armor_and_charms() {
    for id in [40, 27, 238, 365] {
        let mut d = Island::default();
        d.bag[0] = Stack {
            id,
            n: 1,
            ..Default::default()
        };
        let mut status = 0;
        let click = |r: Rect| Controls {
            pressed: true,
            pointer: r.center(),
            ..Default::default()
        };
        for r in [OPEN, cell(0), SALVAGE] {
            assert!(update(&mut d, &click(r), &mut status));
        }
        assert_eq!(d.bag[0].id, id);
        assert_eq!(status & 255, 3);
        update(&mut d, &click(SALVAGE), &mut status);
        assert!(status & 255 >= 10);
        assert_eq!(items::count(&d.bag, id), 0);
    }
}
