use super::*;

pub(super) const LOCK: Rect = Rect::new(885., 31., 176., 42.);

impl Cell {
    pub(super) fn reservation(self, d: &Island) -> Option<usize> {
        let Cell::Chest(k, i) = self else { return None };
        d.world.chest_locks.get(&k)?.get(&i).copied()
    }
}

impl Inventory {
    pub(super) fn sweep_chest(&mut self, d: &mut Island, mode: Mode, c: &Controls) -> bool {
        let Mode::Chest(k) = mode else {
            self.chest_sweep = None;
            return false;
        };
        if !c.shift || !(c.right || c.right_held) || self.source.is_some() || !c.pointer.is_finite()
        {
            self.chest_sweep = None;
            return false;
        }
        let p = c.pointer;
        let (start, bag) = match self.chest_sweep {
            Some((prev, q, bag)) if prev == k && !c.right => (q, bag),
            _ => match Cell::at(mode, p) {
                Some(Cell::Bag(_)) => (p, true),
                Some(Cell::Chest(..)) => (p, false),
                _ => {
                    self.chest_sweep = None;
                    return false;
                }
            },
        };
        if self.chest_sweep.is_some() && !c.right && p == start {
            return true;
        }
        self.chest_sweep = Some((k, p, bag));
        let steps = (start.distance(p) / 8.).ceil().clamp(1., 240.) as usize;
        let mut last = None;
        for j in 1..=steps {
            let Some(cell) = Cell::at(mode, start.lerp(p, j as f32 / steps as f32)) else {
                continue;
            };
            if last != Some(cell)
                && matches!((bag, cell), (true, Cell::Bag(_)) | (false, Cell::Chest(..)))
            {
                self.quick(d, mode, cell);
                last = Some(cell);
            }
        }
        true
    }
    pub(super) fn toggle_lock(&mut self, d: &mut Island, k: usize, i: usize) {
        let s = d.world.built[k].chest[i];
        self.clear();
        let locks = d.world.chest_locks.entry(k).or_default();
        if locks.remove(&i).is_none() {
            if s.n == 0 {
                self.note(
                    tr(d.en, "先放入要预留的物品", "Place an item here first"),
                    false,
                );
            } else {
                locks.insert(i, s.id);
            }
        }
        if locks.is_empty() {
            d.world.chest_locks.remove(&k);
        }
    }
}

// 先试放整组。锁定格（含已取空的格）优先，其次普通同类堆，最后普通空格。
pub(super) fn deposit(d: &mut Island, k: usize, s: Stack) -> bool {
    let mut slots = d.world.built[k].chest.clone();
    let mut left = s.n;
    let limit = items::stack_limit(s.id);
    for pass in 0..3 {
        for (i, slot) in slots.iter_mut().enumerate() {
            if slot.n > 0 && slot.id != s.id {
                continue;
            }
            let priority = match Cell::Chest(k, i).reservation(d) {
                Some(id) if id != s.id => continue,
                Some(_) => 0,
                None if slot.n > 0 => 1,
                None => 2,
            };
            if priority != pass {
                continue;
            }
            let n = left.min(limit.saturating_sub(slot.n));
            if n == 0 {
                continue;
            }
            *slot = Stack { n: slot.n + n, ..s };
            left -= n;
            if left == 0 {
                d.world.built[k].chest = slots;
                return true;
            }
        }
    }
    false
}

pub(super) fn sort(d: &mut Island, k: usize) {
    let free: Vec<_> = (0..100)
        .filter(|&i| Cell::Chest(k, i).reservation(d).is_none())
        .collect();
    let slots = &mut d.world.built[k].chest;
    let mut stacks: Vec<_> = free.iter().map(|&i| slots[i]).collect();
    stacks.sort_by_key(|s| (s.n == 0, creative_group(s.id), s.id, std::cmp::Reverse(s.n)));
    for (i, s) in free.into_iter().zip(stacks) {
        slots[i] = s;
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
    #[test]
    fn sweep_transfers_skipped_stacks_and_preserves_locks() {
        let mut d = Island::default();
        assert!(d.world.construct(8, Vec2::ZERO, 0., true));
        let mut inv = Inventory::default();
        let mode = Mode::Chest(0);
        d.world.chest_locks.entry(0).or_default().insert(99, 5);
        for i in 0..8 {
            d.bag[i] = stack(i, 12);
        }
        let mut c = Controls {
            shift: true,
            right: true,
            right_held: true,
            pointer: Cell::Bag(0).rect().center(),
            ..Default::default()
        };
        inv.update(&mut d, mode, &c);
        c.right = false;
        c.pointer = Cell::Bag(7).rect().center();
        inv.update(&mut d, mode, &c);
        assert!(d.bag.iter().all(|s| s.n == 0));
        assert_eq!(d.world.built[0].chest[99], stack(5, 12));
        c.pointer = Cell::Chest(0, 99).rect().center();
        inv.update(&mut d, mode, &c);
        assert!(d.bag.iter().all(|s| s.n == 0));
        c.right = true;
        inv.update(&mut d, mode, &c);
        assert_eq!(items::count(&d.bag, 5), 12);
        assert_eq!(Cell::Chest(0, 99).reservation(&d), Some(5));
    }
    #[test]
    fn trash_is_above_first_bag_cell_and_clear_of_sort() {
        let first = Cell::Bag(0).rect();
        assert_eq!(TRASH.x, first.x);
        assert!(TRASH.bottom() < first.y && TRASH.right() < SORT.x);
        for mode in [Mode::Bag, Mode::Chest(0), Mode::Bench] {
            assert_eq!(Cell::at(mode, TRASH.center()), Some(Cell::Trash));
            assert_eq!(Cell::at(mode, SORT.center()), None);
            assert_eq!(Cell::at(mode, vec2(153., 602.)), None);
        }
    }
    #[test]
    fn trash_replaces_only_on_next_drop_and_full_bag_cannot_lose_it() {
        let mut d = Island {
            id: 7,
            name: "岛主".into(),
            ..Default::default()
        };
        let mut inv = Inventory::default();
        let drag = |inv: &mut Inventory, d: &mut Island, src: Cell, dst: Cell| {
            inv.update(
                d,
                Mode::Bag,
                &Controls {
                    pointer: src.rect().center(),
                    pressed: true,
                    held: true,
                    ..Default::default()
                },
            );
            inv.update(
                d,
                Mode::Bag,
                &Controls {
                    pointer: dst.rect().center(),
                    ..Default::default()
                },
            );
        };
        d.bag[0] = stack(5, 18);
        drag(&mut inv, &mut d, Cell::Bag(0), Cell::Trash);
        assert_eq!(d.trash, Some(stack(5, 18)));
        let canteen = Stack {
            reforges: 2,
            ..stack(items::CANTEEN, 1)
        };
        d.bag[2] = canteen;
        drag(&mut inv, &mut d, Cell::Bag(2), Cell::Trash);
        assert_eq!(d.trash, Some(canteen));
        assert_eq!(items::count(&d.bag, 5), 0);
        assert!(crate::save::valid(&d));
        d = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        inv = Inventory::default();
        d.bag.fill(stack(1, 100));
        inv.quick(&mut d, Mode::Bag, Cell::Trash);
        assert_eq!(d.trash, Some(canteen));
        d.bag[4] = Stack::default();
        drag(&mut inv, &mut d, Cell::Trash, Cell::Bag(4));
        assert_eq!(d.bag[4], canteen);
        assert!(d.trash.is_none());
    }
    #[test]
    fn reserved_chest_priority_overflow_sort_and_reload() {
        let mut d = Island::default();
        assert!(d.world.construct(8, Vec2::ZERO, 0., true));
        let mut inv = Inventory::default();
        let mode = Mode::Chest(0);
        let locked = Cell::Chest(0, 86);
        locked.set(&mut d, stack(0, 8));
        let click = Controls {
            pressed: true,
            alt: true,
            pointer: locked.rect().center(),
            ..Default::default()
        };
        inv.update(&mut d, mode, &click);
        assert_eq!(locked.reservation(&d), Some(0));
        inv.quick(&mut d, mode, locked);
        assert_eq!(locked.get(&d).n, 0);
        d = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert_eq!(locked.reservation(&d), Some(0));
        d.bag[3] = stack(1, 20);
        assert_eq!(transfer(&mut d, Cell::Bag(3), locked, 20), 0);
        d.world.built[0].chest[35] = stack(0, 7);
        assert!(deposit(&mut d, 0, stack(0, 95)));
        assert_eq!(locked.get(&d).n, 95);
        assert!(deposit(&mut d, 0, stack(0, 20)));
        assert_eq!(locked.get(&d).n, 100);
        assert_eq!(d.world.built[0].chest[35].n, 22);
        assert_eq!(transfer(&mut d, locked, Cell::Bag(3), 100), 0);
        inv.update(
            &mut d,
            mode,
            &Controls {
                pressed: true,
                pointer: CHEST_SORT.center(),
                ..Default::default()
            },
        );
        assert_eq!(locked.get(&d).n, 100);
        assert_eq!(d.world.built[0].chest[0].n, 22);
        inv.update(&mut d, mode, &click);
        assert!(d.world.chest_locks.is_empty());
    }
}
