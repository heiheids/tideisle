//! 铁匠副页复用主机同步的交易状态。选中真实背包槽，不按物品 ID 合并同款。
use super::*;
use crate::{gear, items::Stack};

pub(super) const OPEN: Rect = Rect::new(891., 634., 210., 39.);
const BACK: Rect = Rect::new(190., 591., 184., 50.);
const MULTI: Rect = Rect::new(426., 137., 176., 42.);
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

fn toggle_batch(d: &mut Island, p: Vec2, status: &mut usize, selection: &mut Vec<(usize, Stack)>) {
    let base = EMPTY << PAGE_BITS;
    if let Some(i) = (0..56).find(|&i| cell(i).contains(p)) {
        if let Some(at) = selection.iter().position(|&(slot, _)| slot == i) {
            selection.remove(at);
        } else if eligible(d.bag[i]) {
            selection.push((i, d.bag[i]));
        }
        *status = base;
    } else if APPLY.contains(p) {
        selection.clear();
        *status = base;
    } else if SALVAGE.contains(p) && !selection.is_empty() {
        if *status & RESULT_MASK != 3 {
            *status = base | 3;
        } else if let Some(n) = gear::salvage_batch(&mut d.bag, selection) {
            *status = base | (10 + n as usize);
            selection.clear();
        } else {
            *status = base | 4;
            selection.clear();
        }
    }
}

pub(super) fn update(d: &mut Island, c: &Controls, status: &mut usize, batch: &mut Batch) -> bool {
    let page = *status >> PAGE_BITS;
    if page == 0 {
        if !c.pressed || !OPEN.contains(c.pointer) {
            return false;
        }
        let hand = 56 + d.selected;
        let selected = std::iter::once(hand)
            .chain(0..64)
            .find(|&i| eligible(d.bag[i]));
        *batch = None;
        *status = selected.map_or(EMPTY, |i| i + 1) << PAGE_BITS;
    } else if c.pressed {
        if BACK.contains(c.pointer) {
            *batch = None;
            *status = 0;
        } else if MULTI.contains(c.pointer) {
            *batch = batch.is_none().then(Vec::new);
            *status = EMPTY << PAGE_BITS;
        } else if let Some(selection) = batch {
            toggle_batch(d, c.pointer, status, selection);
        } else if let Some(i) = (0..64).find(|&i| cell(i).contains(c.pointer) && eligible(d.bag[i]))
        {
            *status = (i + 1) << PAGE_BITS;
        } else if page <= 64 && SALVAGE.contains(c.pointer) {
            if !eligible(d.bag[page - 1]) {
                return true;
            }
            if *status & RESULT_MASK != 3 {
                *status = (page << PAGE_BITS) | 3;
            } else if let Some(n) = gear::salvage(&mut d.bag, page - 1) {
                *status = (EMPTY << PAGE_BITS) | (10 + n as usize);
            } else {
                *status = (page << PAGE_BITS) | 4;
            }
        } else if page <= 64 && APPLY.contains(c.pointer) && gear::weapon(d.bag[page - 1].id) {
            *status = (page << PAGE_BITS)
                | if gear::reforge(&mut d.bag, page - 1, d.rules.creative()) {
                    1
                } else {
                    2
                };
        }
    }
    true // 副页内点击永不穿透到交易、赠礼。
}

pub(super) fn draw(
    d: &Island,
    u: &Ui,
    page: usize,
    result: usize,
    batch: Option<&[(usize, Stack)]>,
) {
    u.text(
        u.tr("背包 · 选择装备", "Bag · select gear"),
        vec2(301., 158.),
        21,
        MINT,
        217.,
    );
    u.button(
        MULTI,
        if batch.is_some() {
            u.tr("退出多选", "Exit batch")
        } else {
            u.tr("批量拆解", "Batch salvage")
        },
        batch.is_some(),
    );
    for (i, &s) in d.bag.iter().take(64).enumerate() {
        let r = cell(i);
        let active = eligible(s) && (batch.is_none() || i < 56);
        let selected = batch.map_or(i + 1 == page, |b| b.iter().any(|&(slot, _)| slot == i));
        let color = if selected {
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
        if eligible(s) {
            u.icon(s.id, r.center(), 41.);
            gear::badges(s, r);
            if !active {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0., 0., 0., 0.62));
            }
            if selected && batch.is_some() {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 5., Color::from_hex(GOLD));
            }
        }
    }
    u.button(BACK, u.tr("返回交易", "Back to trade"), false);
    u.boxy(Rect::new(651., 154., 458., 412.), 0x193f4c);
    let row = |text: &str, y, size, color| u.text(text, vec2(880., y), size, color, 413.);
    if let Some(selection) = batch {
        row(
            &format!(
                "{}  {}",
                u.tr("批量拆解 · 已选", "Batch salvage · Selected"),
                selection.len()
            ),
            198.,
            25,
            GOLD,
        );
        row(
            u.tr(
                "点选装备，再点一次取消。快捷栏与穿戴栏受保护。",
                "Tap to toggle. Hotbar and worn gear are protected.",
            ),
            238.,
            17,
            PAPER,
        );
        for (grade, names) in gear::GRADES.iter().enumerate() {
            let count = selection
                .iter()
                .filter(|(_, s)| s.roll.grade as usize == grade)
                .count();
            row(
                &format!("{}  × {count}", names[d.en as usize]),
                275. + grade as f32 * 29.,
                19,
                gear::COLORS[grade],
            );
        }
        row(
            u.tr(
                "随机回收 0%–30% 材料，符文不返还。",
                "Returns 0–30% of materials. Runes are lost.",
            ),
            436.,
            17,
            PAPER,
        );
        let note = match result {
            3 => u
                .tr(
                    "不可撤销 · 确认销毁全部选中装备？",
                    "Irreversible · Destroy all selected gear?",
                )
                .to_owned(),
            4 => u
                .tr(
                    "背包已变或空间不足，全部保留，请重新选择",
                    "Bag changed or full. Nothing lost. Reselect gear.",
                )
                .to_owned(),
            n if n >= 10 => format!(
                "{} {}",
                u.tr("拆解完成 · 回收原料数量", "Salvaged · materials recovered:"),
                n - 10
            ),
            _ => String::new(),
        };
        row(
            &note,
            474.,
            19,
            if matches!(result, 3 | 4) {
                0xff9776
            } else {
                MINT
            },
        );
        u.button(APPLY, u.tr("清空选择", "Clear selection"), false);
        u.button(
            SALVAGE,
            if result == 3 {
                u.tr("确认全部拆解", "Confirm salvage")
            } else {
                u.tr("拆解所选", "Salvage selected")
            },
            !selection.is_empty(),
        );
        return;
    }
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
        assert!(update(&mut d, &c, &mut status, &mut None));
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
            assert!(update(&mut d, &click(r), &mut status, &mut None));
        }
        assert_eq!(d.bag[0].id, id);
        assert_eq!(status & RESULT_MASK, 3);
        update(&mut d, &click(SALVAGE), &mut status, &mut None);
        assert!(status & RESULT_MASK >= 10);
        assert_eq!(items::count(&d.bag, id), 0);
    }
}

#[test]
fn batch_round_trip_preserves_selection_and_changes_cancel_confirmation() {
    use crate::inventory::{Inventory, Mode};
    let mut d = Island::default();
    let town = towns(&d.world).next().unwrap();
    d.player = resident(&d, town, 2);
    let mode = Mode::Trade(town, 2);
    let weapon = Stack {
        id: 360,
        n: 1,
        ..Default::default()
    };
    d.bag.fill(Stack::default());
    for i in [0, 2, 56] {
        d.bag[i] = weapon;
    }
    let mut inv = Inventory::default();
    let click = |inv: &mut Inventory, d: &mut Island, r: Rect| {
        let input = Controls {
            pressed: true,
            pointer: r.center(),
            ..Default::default()
        };
        assert!(!inv.update(d, mode, &input));
    };
    for r in [OPEN, MULTI, cell(0), cell(56), SALVAGE, cell(2), SALVAGE] {
        click(&mut inv, &mut d, r);
    }
    assert_eq!(items::count(&d.bag, weapon.id), 3);
    let mut inv: Inventory = serde_json::from_slice(&serde_json::to_vec(&inv).unwrap()).unwrap();
    click(&mut inv, &mut d, SALVAGE);
    assert_eq!(items::count(&d.bag, weapon.id), 1);
    assert_eq!(d.bag[56], weapon);
    let after = d.bag.clone();
    click(&mut inv, &mut d, SALVAGE);
    assert_eq!(d.bag, after);
}

#[test]
fn stack_purchase_does_not_open_a_hidden_smith_page() {
    let mut d = Island {
        rules: crate::rules::Mode::Creative,
        ..Default::default()
    };
    let town = towns(&d.world).next().unwrap();
    d.player = resident(&d, town, 2);
    let mut status = 0;
    let click = |r: Rect| Controls {
        pressed: true,
        shift: true,
        pointer: r.center(),
        ..Default::default()
    };
    let j = (0..3)
        .find(|&j| items::stack_limit(offer(&d, town, 2, j).unwrap().0) == items::STACK_LIMIT)
        .unwrap();
    assert!(!super::update(
        &mut d,
        &click(row(2, j)),
        town,
        2,
        &mut status,
        &mut None
    ));
    assert_eq!(status, MAX_TRADE);
    assert_eq!(status >> PAGE_BITS, 0);
    assert!(!super::update(
        &mut d,
        &click(OPEN),
        town,
        2,
        &mut status,
        &mut None
    ));
    assert_eq!(status >> PAGE_BITS, EMPTY);
}
