//! 熔炉的物品和进度属于建筑。输入 0..6，煤 6，输出 7..13。
//! 旧档只有 out/start，反序列化后接着加工，避免重复扣料。
use super::*;
const SECONDS: f32 = 3.;
pub(super) const TAKE: Rect = Rect::new(980., 529., 210., 46.);
const FUEL: usize = 6;
const OUTPUT: usize = 7;
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct Batch {
    out: usize,
    start: f32,
    pub(super) slots: [Stack; 13],
}
fn recipes() -> &'static [Recipe] {
    static TABLE: std::sync::OnceLock<Vec<Recipe>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| items::recipes(2))
}
pub(super) fn accepts(i: usize, id: usize) -> bool {
    match i {
        0..6 => {
            id != 10
                && recipes()
                    .iter()
                    .any(|r| r.cost.iter().any(|&(k, _)| id == k))
        }
        FUEL => id == 10,
        _ => false,
    }
}
pub(super) fn slot(i: usize) -> Rect {
    match i {
        6 => rect(1100., 178., 75., 75.),
        0..6 => grid(740., 165., 88., 3, i),
        _ => grid(733., 398., 79., 6, i - OUTPUT),
    }
}
impl Batch {
    pub(crate) fn valid(&self, time: f32) -> bool {
        self.start >= 0.
            && self.start <= time
            && (self.out == 0 || recipes().iter().any(|r| r.out == self.out))
            && self.slots.iter().enumerate().all(|(i, s)| {
                s.n == 0
                    || (s.id < items::LIMIT
                        && s.n <= items::stack_limit(s.id)
                        && crate::gear::valid(*s)
                        && if i >= OUTPUT {
                            recipes().iter().any(|r| r.out == s.id)
                        } else {
                            accepts(i, s.id)
                        })
            })
    }
    pub(super) fn empty(&self) -> bool {
        self.out == 0 && self.slots.iter().all(|s| s.n == 0)
    }
    fn run(&mut self, time: f32) {
        // 每次开始前预留成品空间。离线跳时只结算已有材料能支持的炉次。
        let mut at = time;
        loop {
            if self.out != 0 {
                if time - self.start < SECONDS {
                    return;
                }
                let Some(r) = recipes().iter().find(|r| r.out == self.out) else {
                    return;
                };
                if !items::add(&mut self.slots[OUTPUT..], self.out, r.n) {
                    return;
                }
                at = self.start + SECONDS;
                self.out = 0;
            }
            if self.slots[FUEL].n == 0 {
                return;
            }
            let Some(r) = recipes().iter().find(|r| {
                r.cost
                    .iter()
                    .all(|&(id, n)| items::count(&self.slots[..OUTPUT], id) >= n)
                    && items::fits(&self.slots[OUTPUT..], r.out, r.n)
            }) else {
                return;
            };
            for &(id, n) in &r.cost {
                items::take(&mut self.slots[..OUTPUT], id, n);
            }
            self.start = at;
            self.out = r.out;
        }
    }
}
pub(crate) fn tick(d: &mut Island) {
    d.world.smelts.retain(|_, b| {
        b.run(d.time);
        !b.empty()
    });
}
pub(super) fn collect(d: &mut Island, k: usize) {
    if let Some(b) = d.world.smelts.get_mut(&k) {
        for s in &mut b.slots[OUTPUT..] {
            if s.n > 0 && items::put(&mut d.bag, *s) {
                *s = Stack::default();
            }
        }
        if b.empty() {
            d.world.smelts.remove(&k);
        }
    }
}
pub(super) fn draw(inv: &Inventory, d: &Island, k: usize, u: &Ui) {
    let b = d.world.smelts.get(&k);
    u.boxy(rect(706., 97., 520., 510.), 0x123745);
    for (x, y, name) in [
        (862., 119., u.tr("原料", "Inputs")),
        (1136., 119., u.tr("燃料 · 煤炭", "Fuel · Coal")),
        (968., 372., u.tr("熔炼成品", "Output")),
    ] {
        u.text(name, vec2(x, y), 21, GOLD, 168.);
    }
    // 常驻在对应投料格上方，触控时无需悬停，也不占用底部的操作反馈。
    u.text(
        u.tr("锡矿要和铜锭一起放", "Add tin ore with a copper bar"),
        vec2(862., 145.),
        16,
        MINT,
        276.,
    );
    u.text(
        u.tr("不能用木炭", "No charcoal"),
        vec2(1136., 145.),
        16,
        MINT,
        162.,
    );
    for i in 0..13 {
        inv.cell(d, Cell::Furnace(k, i), u);
    }
    if let Some(b) = b.filter(|b| b.out != 0) {
        u.icon(b.out, vec2(1136., 291.), 44.);
        let ratio = ((d.time - b.start) / SECONDS).clamp(0., 1.);
        u.boxy(rect(1052., 321., 155., 11.), INK);
        if ratio > 0.01 {
            u.boxy(rect(1052., 321., 155. * ratio, 11.), GOLD);
        }
        u.text(
            &format!(
                "{}  {:.1}s",
                items::name(b.out, d.en),
                SECONDS * (1. - ratio)
            ),
            vec2(852., 554.),
            18,
            PAPER,
            225.,
        );
    } else {
        u.text(
            u.tr("等待投料或腾出成品格", "Waiting for input or space"),
            vec2(850., 554.),
            17,
            MINT,
            232.,
        );
    }
    u.text(
        u.tr(
            "每件耗煤 ×1 · 3 秒 · 离开后继续熔炼",
            "1 coal per item / 3s · Continues while away",
        ),
        vec2(965., 500.),
        17,
        PAPER,
        480.,
    );
    u.text(
        u.tr(
            "青铜 = 铜锭 + 锡矿     合金 = 铁锭 + 青铜锭",
            "Bronze = copper bar + tin ore     Alloy = iron + bronze bars",
        ),
        vec2(965., 590.),
        15,
        MINT,
        483.,
    );
    u.button(
        TAKE,
        u.tr("领取全部", "Collect all"),
        b.is_some_and(|b| b.slots[OUTPUT..].iter().any(|s| s.n > 0)),
    );
}
#[test]
fn furnace_pause_resume_and_legacy_batch() {
    let mut b: Batch = serde_json::from_str(r#"{"out":18,"start":0}"#).unwrap();
    b.run(8.);
    assert_eq!(b.slots[7].id, 18);
    b.slots[7..].fill(Stack {
        id: 18,
        n: 100,
        ..Default::default()
    });
    b.slots[0] = Stack {
        id: 12,
        n: 3,
        ..Default::default()
    };
    b.slots[6] = Stack {
        id: 10,
        n: 3,
        ..Default::default()
    };
    b.run(9.);
    assert_eq!(b.slots[6].n, 3);
    b.slots[9] = Stack::default();
    b.run(10.);
    assert_eq!(b.slots[6].n, 2);
    assert!(b.valid(11.));
    let mut b: Batch = serde_json::from_slice(&serde_json::to_vec(&b).unwrap()).unwrap();
    b.run(34.);
    assert_eq!((b.slots[9].id, b.slots[9].n), (19, 3));
    assert_eq!(b.slots[6].n, 0);
}

#[test]
fn furnace_quick_transfer_never_swaps_other_ore_or_inserts_into_output() {
    let mut d = Island {
        id: 61,
        name: "测试".into(),
        ..Default::default()
    };
    d.world.nodes.clear();
    d.world.orchard.clear();
    assert!(d.world.place(7, crate::world::SPAWN, 0.));
    let mut inv = Inventory::default();
    for (i, id) in [12, 11, 10].into_iter().enumerate() {
        d.bag[i] = Stack {
            id,
            n: 1,
            ..Default::default()
        };
        inv.quick(&mut d, Mode::Furnace(0), Cell::Bag(i));
        assert_eq!(d.bag[i].n, 0);
    }
    let slot = |i| Cell::Furnace(0, i);
    assert_eq!(
        (slot(0).get(&d).id, slot(1).get(&d).id, slot(6).get(&d).id),
        (12, 11, 10)
    );
    assert_eq!(transfer(&mut d, slot(0), slot(6), 1), 0);
    assert_eq!(transfer(&mut d, slot(0), slot(7), 1), 0);
    tick(&mut d);
    assert!(crate::save::valid(&d));
    let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    d.time += SECONDS;
    tick(&mut d);
    assert_eq!(slot(7).get(&d).id, 18);
    collect(&mut d, 0);
    assert_eq!(items::count(&d.bag, 18), 1);
    inv.quick(&mut d, Mode::Furnace(0), slot(0));
    assert_eq!(items::count(&d.bag, 12), 1);
    assert!(d.world.smelts.is_empty());
}
