//! 制作批次是工作站的状态。访客只发送原配方索引和按钮点击，房主按实时库存计算数量。
use super::*;
use std::cmp::Reverse;

pub(super) const READY: Rect = Rect::new(930., 31., 168., 42.);
pub(super) const BATCH: Rect = Rect::new(712., 89., 158., 39.);
pub(super) fn gear_sort(i: usize) -> Rect {
    rect(375. + 79. * i as f32, 91., 74., 37.)
}

impl Inventory {
    pub(super) fn toggle_ready(&mut self) {
        self.only_ready = !self.only_ready;
        self.page = 0;
        self.pinned_card = None;
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum Batch {
    #[default]
    One,
    Ten,
    Hundred,
    Max,
}
impl Batch {
    pub(super) fn next(self) -> Self {
        match self {
            Self::One => Self::Ten,
            Self::Ten => Self::Hundred,
            Self::Hundred => Self::Max,
            Self::Max => Self::One,
        }
    }
    pub(super) fn label(self, en: bool) -> &'static str {
        match self {
            Self::One => "×1",
            Self::Ten => "×10",
            Self::Hundred => "×100",
            Self::Max => tr(en, "最大", "Max"),
        }
    }
    pub(super) fn craft(
        self,
        d: &mut Island,
        r: &Recipe,
        stock: Option<&bench::Stock>,
        shift: bool,
    ) -> u32 {
        if d.rules.creative() {
            return if creative::transaction(d, r).make(&mut d.bag) {
                r.n
            } else {
                0
            };
        }
        let selected = if shift { Self::Ten } else { self };
        let Some(batch) = selected.plan(d, r, stock) else {
            return 0;
        };
        // 一次提交，制作失败不动背包和任何箱子。物品生成继续使用原有随机词条逻辑。
        let ok = match stock {
            Some(s) => s.craft(d, &batch),
            None => batch.make(&mut d.bag),
        };
        if ok { batch.n } else { 0 }
    }
    pub(super) fn plan(
        self,
        d: &Island,
        r: &Recipe,
        stock: Option<&bench::Stock>,
    ) -> Option<Recipe> {
        let mut times = match self {
            Self::One => 1,
            Self::Ten => 10,
            Self::Hundred => 100,
            Self::Max => (d.bag.len() as u32 * items::stack_limit(r.out)) / r.n,
        };
        for &(id, cost) in &r.cost {
            let have = stock.map_or_else(|| items::count(&d.bag, id), |s| s.count(d, id));
            times = times.min(have / cost);
        }
        // 背包满时，消耗最后一份材料才会腾格，不能用“单次可做”或二分代替。
        // 先算上界，扣料后实际能放的次数只会更小；每轮至少排除一个不可用容量。
        while times > 0 {
            let mut bag = d.bag.clone();
            for &(id, n) in &r.cost {
                let take = items::count(&bag, id).min(n * times);
                if !items::take(&mut bag, id, take) {
                    return None;
                }
            }
            let space: u32 = bag
                .iter()
                .filter(|s| s.n == 0 || s.id == r.out)
                .map(|s| items::stack_limit(r.out).saturating_sub(s.n))
                .sum();
            if space / r.n < times {
                times = space / r.n;
                continue;
            }
            return Some(Recipe {
                out: r.out,
                n: r.n * times,
                cost: r.cost.iter().map(|&(id, n)| (id, n * times)).collect(),
            });
        }
        None
    }
}

pub(super) fn sort_gear(slots: &mut [Stack], criterion: usize) {
    use crate::gear;
    let selected = |s: &Stack| s.n > 0 && gear::unique(s.id);
    let mut list: Vec<_> = slots.iter().copied().filter(selected).collect();
    list.sort_by_key(|s| {
        let group = if s.id == 274 {
            2
        } else if gear::weapon(s.id) {
            0
        } else {
            1
        };
        let level = if s.id == 274 {
            s.roll.grade as usize + 1
        } else {
            gear::level(s.id)
        };
        // 词条编号每五级一组，同类高级在前；只排序键，不修改装备镶嵌顺序。
        let mut mods = s.roll.mods.map(|m| {
            if m == 0 {
                u8::MAX
            } else {
                (m - 1) / 5 * 5 + 4 - (m - 1) % 5
            }
        });
        mods.sort_unstable();
        let first = match criterion {
            0 => Reverse(level),
            1 => Reverse(s.roll.grade as usize),
            _ => Reverse(0),
        };
        (
            group,
            first,
            mods,
            Reverse(s.roll.grade),
            Reverse(level),
            s.id,
        )
    });
    for (slot, value) in slots.iter_mut().filter(|s| selected(s)).zip(list) {
        *slot = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stack(id: usize, n: u32) -> Stack {
        Stack {
            id,
            n,
            ..Default::default()
        }
    }
    fn click(r: Rect) -> Controls {
        Controls {
            pointer: r.center(),
            pressed: true,
            ..Default::default()
        }
    }

    #[test]
    fn action_buttons_do_not_overlap_existing_targets() {
        for (mode, buttons) in [
            (
                Mode::Chest(0),
                vec![chest::STORE, chest::REFILL, chest::LOCK, CHEST_SORT],
            ),
            (Mode::Bench, vec![BATCH, SEARCH, READY, filter_rect(6)]),
            (Mode::Bag, vec![creative::CLEAR, BATCH, forge_tab()]),
        ] {
            let mut controls = buttons;
            controls.extend([
                TRASH,
                SORT,
                close(),
                gear_sort(0),
                gear_sort(1),
                gear_sort(2),
            ]);
            for (i, &r) in controls.iter().enumerate() {
                assert!(controls[..i].iter().all(|b| !b.overlaps(&r)));
                if r != TRASH {
                    assert_eq!(Cell::at(mode, r.center()), None);
                }
                assert!(!r.overlaps(&row(0)));
            }
        }
    }

    #[test]
    fn stock_buttons_respect_reservations_partial_capacity_and_hotbar() {
        let mut d = Island::default();
        assert!(d.world.construct(8, Vec2::ZERO, 0., true));
        d.world.chest_locks.entry(0).or_default().insert(99, 5);
        d.bag[0] = stack(5, 7);
        d.bag[1] = stack(0, 30);
        d.bag[2] = stack(7, 8);
        d.bag[56] = stack(5, 22);
        let mut inv = Inventory::default();
        let mode = Mode::Chest(0);
        let chest = &mut d.world.built[0].chest;
        chest[..98].fill(stack(1, items::STACK_LIMIT));
        chest[98] = stack(0, items::STACK_LIMIT - 3);
        inv.update(&mut d, mode, &click(chest::STORE));
        assert_eq!(d.bag[0].n, 0);
        assert_eq!(d.world.built[0].chest[99], stack(5, 7));
        assert_eq!(d.bag[1], stack(0, 27));
        assert_eq!(d.bag[2], stack(7, 8));
        inv.update(&mut d, mode, &click(chest::REFILL));
        assert_eq!(d.bag[1], stack(0, items::STACK_LIMIT));
        assert_eq!(d.world.built[0].chest[98], stack(0, 27));
        assert_eq!(d.bag[56], stack(5, 22));
        assert_eq!(d.world.built[0].chest[99], stack(5, 7));
        let source = Cell::Chest(0, 99);
        let right = Controls {
            pointer: source.rect().center(),
            right: true,
            ..Default::default()
        };
        inv.update(&mut d, mode, &right);
        assert_eq!(inv.source, Some((source, 4)));
        inv.update(&mut d, mode, &right);
        inv.update(&mut d, mode, &click(Cell::Bag(3).rect()));
        assert_eq!(d.bag[3], stack(5, 3));
        assert_eq!(source.get(&d), stack(5, 4));
    }

    #[test]
    fn max_craft_accounts_for_new_space_and_yield() {
        let mut d = Island::default();
        d.bag.fill(stack(7, items::STACK_LIMIT));
        d.bag[0] = stack(1, 12);
        let r = Mode::Bag
            .recipes()
            .into_iter()
            .find(|r| r.out == 6)
            .unwrap();
        let before = d.bag.clone();
        assert_eq!(Batch::Ten.craft(&mut d, &r, None, false), 0);
        assert_eq!(d.bag, before);
        assert_eq!(Batch::Max.craft(&mut d, &r, None, false), 36);
        assert_eq!(d.bag[0], stack(6, 36));
        d.bag[0] = stack(1, 17);
        d.bag[1] = stack(6, items::STACK_LIMIT - 11);
        assert_eq!(Batch::Max.craft(&mut d, &r, None, false), 51);
        d.bag[0] = stack(1, 17);
        d.bag[1] = stack(6, items::STACK_LIMIT - 11);
        assert_eq!(Batch::One.craft(&mut d, &r, None, true), 9);
        assert_eq!(d.bag[0], stack(1, 14));
    }

    #[test]
    fn guest_filter_and_batch_revalidate_shared_materials() {
        let mut d = Island::default();
        let p = d.player;
        assert!(d.world.construct(0, p, 0., true));
        assert!(d.world.construct(8, p + vec2(160., 0.), 0., true));
        let mut host = Inventory {
            bench_at: Some(p),
            ..Default::default()
        };
        host.update(&mut d, Mode::Bench, &click(BATCH));
        let mut guest: Inventory =
            serde_json::from_slice(&serde_json::to_vec(&host).unwrap()).unwrap();
        guest.guest_bench(&d, &mut click(READY));
        guest.search = Search::new("水壶");
        let mut snapshot: Inventory =
            serde_json::from_slice(&serde_json::to_vec(&host).unwrap()).unwrap();
        snapshot.keep_catalog(&mut guest);
        assert!(snapshot.only_ready && snapshot.batch == Batch::Ten);
        assert!(snapshot.visible(&d, Mode::Bench).is_empty());
        d.world.built[1].chest[0] = stack(18, 21);
        assert_eq!(snapshot.visible(&d, Mode::Bench).len(), 1);
        let mut c = click(row(0));
        snapshot.guest_bench(&d, &mut c);
        assert!(c.bench_recipe.is_some());
        d.world.built[1].chest[0].n = 3;
        host.update(&mut d, Mode::Bench, &c);
        assert_eq!(items::count(&d.bag, items::CANTEEN), 3);
        assert_eq!(d.world.built[1].chest[0].n, 0);
        assert!(snapshot.visible(&d, Mode::Bench).is_empty());
    }

    #[test]
    fn gear_sort_changes_only_gear_preserving_rolls_and_hotbar() {
        let mut d = Island::default();
        let mut inv = Inventory::default();
        let mut a = stack(222, 1);
        a.roll.grade = 4;
        a.roll.mods = [10, 1, 0];
        a.reforges = 1;
        let mut b = stack(241, 1);
        b.roll.mods = [15, 0, 0];
        let mut rune = stack(274, 1);
        rune.roll.mods = [2, 0, 0];
        rune.roll.grade = 1;
        let mut higher = rune;
        higher.roll.mods = [15, 0, 0];
        higher.roll.grade = 4;
        d.bag[0] = a;
        d.bag[1] = stack(1, 9);
        d.bag[3] = b;
        d.bag[4] = rune;
        d.bag[5] = higher;
        d.bag[56] = a;
        inv.update(&mut d, Mode::Bag, &click(gear_sort(0)));
        assert_eq!((d.bag[0], d.bag[3], d.bag[4]), (b, a, higher));
        inv.update(&mut d, Mode::Bag, &click(gear_sort(1)));
        assert_eq!((d.bag[0], d.bag[3]), (a, b));
        inv.update(&mut d, Mode::Bag, &click(gear_sort(2)));
        assert_eq!(
            (d.bag[0], d.bag[3], d.bag[4], d.bag[5]),
            (a, b, rune, higher)
        );
        assert_eq!(d.bag[1], stack(1, 9));
        assert_eq!(d.bag[56], a);
    }
}
