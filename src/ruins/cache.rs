//! 每个模拟线程最多保留十五张静态蓝图。怪物、掉落、访问时间始终从当前世界读取。
use super::{Isle, Plan, Rc, World, slot};
use std::cell::RefCell;
struct Entry {
    isle: Isle,
    run: u32,
    legacy: bool,
    plan: Rc<Plan>,
}
thread_local! {
    static ROOMS:RefCell<[Option<Entry>;15]>=const {RefCell::new([const {None};15])};
}
/// 同一槽可能切换到另一份存档；比较岛屿内容而非内存地址，兼容联机反序列化。
pub(super) fn get(w: &World, isle: &Isle) -> Rc<Plan> {
    let i = slot(isle);
    let run = w.runs[i];
    let legacy = !isle.outer() && w.legacy_rooms & (1 << i) != 0;
    ROOMS.with_borrow_mut(|rooms| {
        let cell = &mut rooms[i];
        if let Some(hit) = cell
            && hit.run == run
            && hit.legacy == legacy
            && hit.isle == *isle
        {
            return Rc::clone(&hit.plan);
        }
        let plan = Rc::new(if legacy {
            Plan::legacy(isle, run)
        } else {
            Plan::generate(isle, run)
        });
        *cell = Some(Entry {
            isle: *isle,
            run,
            legacy,
            plan: Rc::clone(&plan),
        });
        plan
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::site;
    #[test]
    fn all_rooms_share_until_world_or_run_changes() {
        let mut w = World::seeded(73);
        let rooms: Vec<_> = w
            .isles
            .iter()
            .filter(|i| site(&w.isles, i))
            .map(|i| (*i, get(&w, i)))
            .collect();
        assert_eq!(rooms.len(), w.runs.len());
        for _ in 0..1000 {
            for (i, p) in &rooms {
                assert!(Rc::ptr_eq(p, &get(&w, i)));
            }
        }
        let (first, original) = &rooms[0];
        w.runs[slot(first)] += 1;
        let next = get(&w, first);
        assert!(!Rc::ptr_eq(original, &next));
        assert_eq!(*next, Plan::generate(first, 1));
        let mut other = World::seeded(174);
        other.runs = w.runs;
        let island = other
            .isles
            .iter()
            .find(|i| site(&other.isles, i) && slot(i) == slot(first))
            .unwrap();
        assert_eq!(*get(&other, island), Plan::generate(island, 1));
        assert_eq!(*get(&w, first), *next);
        for (i, p) in &rooms[1..] {
            assert!(Rc::ptr_eq(p, &get(&w, i)));
        }
    }
}
