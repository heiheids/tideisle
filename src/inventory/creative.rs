//! 创造目录只负责取物。展示用原配方，结算时才根据房主的世界规则免去成本。
use super::*;
use std::{borrow::Cow, sync::LazyLock};

// 限定在背包列的右上角，与右侧物品搜索及清除搜索按钮完全分离。
const CLEAR: Rect = Rect::new(617., 90., 39., 39.);
const CONFIRM: Rect = Rect::new(470., 90., 136., 39.);

/// 同一物品可同时出现在随身和工作台配方里；按站点顺序只保留第一份。
/// 不可制造的掉落物保留空白，避免每帧为整个目录重复构造所有配方。
pub(super) fn reference(id: usize) -> Option<&'static Recipe> {
    static INDEX: LazyLock<Vec<Option<Recipe>>> = LazyLock::new(|| {
        let mut index = vec![None; items::LIMIT];
        for r in (0..=4).flat_map(items::recipes) {
            index[r.out].get_or_insert(r);
        }
        index
    });
    INDEX.get(id)?.as_ref()
}

pub(super) fn transaction<'a>(d: &Island, r: &'a Recipe) -> Cow<'a, Recipe> {
    if d.rules.creative() && !r.cost.is_empty() {
        Cow::Owned(Recipe {
            out: r.out,
            n: r.n,
            cost: Vec::new(),
        })
    } else {
        Cow::Borrowed(r)
    }
}

impl Inventory {
    pub(super) fn clear_buttons(&self, u: &Ui) {
        if self.confirm_clear {
            u.button(CONFIRM, u.tr("确认清空", "Confirm"), true);
        } else if CLEAR.contains(u.cursor) {
            u.text(
                u.tr("清空背包", "Clear bag"),
                CONFIRM.center(),
                17,
                ERROR,
                CONFIRM.w,
            );
        }
        u.boxy(CLEAR, if CLEAR.contains(u.cursor) { PAPER } else { INK });
        let c = CLEAR.center().round();
        for dy in [-9., 9.] {
            draw_line(
                c.x - 9.,
                c.y - dy,
                c.x + 9.,
                c.y + dy,
                5.,
                Color::from_rgba(242, 72, 67, 255),
            );
        }
    }

    /// 确认与取消分处两地，连点同一坐标不会误删。只有房主操控当前席位的背包。
    pub(super) fn clear_input(&mut self, d: &mut Island, mode: Mode, c: &Controls) -> bool {
        if mode != Mode::Bag || !d.rules.creative() {
            self.confirm_clear = false;
            return false;
        }
        if !c.pressed && !c.right && c.wheel == 0. {
            return false;
        }
        let pending = std::mem::take(&mut self.confirm_clear);
        if c.pressed && CLEAR.contains(c.pointer) {
            self.clear();
            self.confirm_clear = !pending && d.bag.iter().any(|s| s.n > 0);
            return true;
        }
        if pending && c.pressed && CONFIRM.contains(c.pointer) {
            self.clear();
            d.bag.fill(Stack::default());
            self.note(tr(d.en, "背包已清空", "Bag cleared"), true);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn click(r: Rect) -> Controls {
        Controls {
            pressed: true,
            pointer: r.center(),
            ..Default::default()
        }
    }

    #[test]
    fn clearing_bag_requires_authoritative_confirmation_and_spares_worn_gear() {
        let mut d = Island::default();
        assert!(items::add(&mut d.bag, 52, 1));
        d.gear[0] = Stack {
            id: 40,
            n: 1,
            ..Default::default()
        };
        let before = d.bag.clone();
        let gear = d.gear.clone();
        let mut host = Inventory::default();
        for b in [CLEAR, CONFIRM] {
            host.update(&mut d, Mode::Bag, &click(b));
        }
        assert_eq!(before, d.bag);
        d.rules = crate::rules::Mode::Creative;
        for b in [CLEAR, CLEAR, CONFIRM] {
            host.update(&mut d, Mode::Bag, &click(b));
        }
        assert_eq!(before, d.bag);
        host.update(&mut d, Mode::Bag, &click(CLEAR));
        let mut guest: Inventory =
            serde_json::from_slice(&serde_json::to_vec(&host).unwrap()).unwrap();
        assert!(guest.confirm_clear);
        let mut c = click(CONFIRM);
        guest.guest_catalog(&d, &mut c);
        host.update(&mut d, Mode::Bag, &c);
        assert!(d.bag.iter().all(|s| s.n == 0));
        assert_eq!(gear, d.gear);
        assert!(!host.confirm_clear);
    }

    #[test]
    fn creative_crafting_keeps_costs_and_checks_capacity_without_consuming() {
        let mut d = Island {
            rules: crate::rules::Mode::Creative,
            ..Default::default()
        };
        let mut inv = Inventory::default();
        assert_eq!(reference(52).unwrap().cost, [(5, 4)]);
        for mode in [Mode::Bench, Mode::Furnace] {
            let r = inv.visible(&d, mode).remove(0);
            assert!(!r.cost.is_empty());
            assert_eq!(reference(r.out).unwrap().cost, r.cost);
            let (id, n) = r.cost[0];
            d.bag.fill(Stack::default());
            assert!(items::add(&mut d.bag, id, n));
            inv.update(&mut d, mode, &click(row(0)));
            assert_eq!(items::count(&d.bag, id), n);
            assert_eq!(items::count(&d.bag, r.out), r.n);
            d.bag.fill(Stack {
                id: 0,
                n: 100,
                ..Default::default()
            });
            let before = d.bag.clone();
            inv.update(&mut d, mode, &click(row(0)));
            assert_eq!(before, d.bag);
        }
    }
}
