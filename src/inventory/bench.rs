//! 按正在使用的工作台计算范围；只读本次已加载的箱子，固定背包优先、近箱优先。
use super::*;
const RADIUS: f32 = crate::settlement::CELL * 32.;

pub(super) struct Stock {
    chests: Vec<usize>,
    totals: [u32; items::LIMIT],
}
impl Stock {
    pub(super) fn new(d: &Island, station: Option<Vec2>) -> Self {
        let mut stock = Self {
            chests: vec![],
            totals: [0; items::LIMIT],
        };
        let Some(center) = station.filter(|&p| {
            p.distance(d.player) <= 148. && d.world.built.iter().any(|s| s.id == 0 && s.p == p)
        }) else {
            return stock;
        };
        for (i, site) in d.world.built.iter().enumerate() {
            if site.id != 8 || site.p.distance_squared(center) > RADIUS * RADIUS {
                continue;
            }
            stock.chests.push(i);
            for s in &site.chest {
                stock.totals[s.id] = stock.totals[s.id].saturating_add(s.n);
                if (102..222).contains(&s.id) {
                    stock.totals[3] = stock.totals[3].saturating_add(s.n);
                }
            }
        }
        stock.chests.sort_by(|&a, &b| {
            d.world.built[a]
                .p
                .distance_squared(center)
                .total_cmp(&d.world.built[b].p.distance_squared(center))
        });
        stock
    }
    pub(super) fn count(&self, d: &Island, id: usize) -> u32 {
        items::count(&d.bag, id).saturating_add(self.totals[id])
    }
    // 只模拟背包中实际要扣除的部分，腾出的格子可以容纳成品。
    pub(super) fn can(&self, d: &Island, r: &Recipe) -> bool {
        let mut bag = d.bag.clone();
        for &(id, n) in &r.cost {
            let take = items::count(&bag, id).min(n);
            if n - take > self.totals[id] || !items::take(&mut bag, id, take) {
                return false;
            }
        }
        items::fits(&bag, r.out, r.n)
    }
    pub(super) fn craft(&self, d: &mut Island, r: &Recipe) -> bool {
        let mut bag = d.bag.clone();
        let mut changed = std::collections::BTreeMap::new();
        for &(id, n) in &r.cost {
            let take = items::count(&bag, id).min(n);
            if !items::take(&mut bag, id, take) {
                return false;
            }
            let mut left = n - take;
            for &k in &self.chests {
                if left == 0 {
                    break;
                }
                let source = &d.world.built[k].chest;
                if items::count(source, id) == 0 {
                    continue;
                }
                let chest = changed.entry(k).or_insert_with(|| source.clone());
                let take = items::count(chest, id).min(left);
                if !items::take(chest, id, take) {
                    return false;
                }
                left -= take;
            }
            if left != 0 {
                return false;
            }
        }
        if !items::add(&mut bag, r.out, r.n) {
            return false;
        }
        d.bag = bag;
        for (k, chest) in changed {
            d.world.built[k].chest = chest;
        }
        true
    }
}

#[test]
fn bench_radius_is_station_centered_and_atomic() {
    let mut d = Island::default();
    let p = d.player + vec2(100., 0.);
    for (id, x) in [(0, 0.), (8, RADIUS), (8, -RADIUS - 40.), (8, 40.)] {
        d.world.built.push(crate::craft::Site {
            id,
            p: p + vec2(x, 0.),
            since: 0.,
            vertical: false,
            chest: vec![Stack::default(); if id == 8 { 100 } else { 0 }],
        });
    }
    for k in 1..=3 {
        items::add(&mut d.world.built[k].chest, 5, 1);
    }
    let r = Recipe {
        out: 25,
        n: 1,
        cost: vec![(5, 3)],
    };
    let stock = Stock::new(&d, Some(p));
    assert_eq!(stock.chests, [3, 1]);
    assert_eq!(stock.count(&d, 5), 2);
    assert!(!stock.craft(&mut d, &r));
    d.bag.fill(Stack {
        id: 0,
        n: 100,
        ..Default::default()
    });
    d.bag[0] = Stack {
        id: 5,
        n: 4,
        ..Default::default()
    };
    assert!(!stock.can(&d, &r));
    assert!(!stock.craft(&mut d, &r));
    assert_eq!(d.bag[0].n, 4);
    d.bag[0].n = 1;
    assert!(stock.can(&d, &r));
    assert!(stock.craft(&mut d, &r));
    assert_eq!(items::count(&d.bag, 25), 1);
    assert_eq!(items::count(&d.world.built[2].chest, 5), 1);
    assert_eq!(Stock::new(&d, Some(p)).count(&d, 5), 0);
}
