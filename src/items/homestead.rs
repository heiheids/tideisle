//! 大格与四分格互换。旧地板继续占一小格，旧物品编号不变。
use super::Recipe;

const NAMES: [[&str; 2]; 21] = [
    ["小堆泥土", "Soil pile"],
    ["沙土", "Sandy soil"],
    ["小堆沙土", "Sandy soil pile"],
    ["小堆沙砾", "Gravel pile"],
    ["木地板 · 大", "Wood floor"],
    ["石地板 · 大", "Stone floor"],
    ["铜地板 · 大", "Copper floor"],
    ["铁地板 · 大", "Iron floor"],
    ["青铜地板 · 大", "Bronze floor"],
    ["合金地板 · 大", "Alloy floor"],
    ["石英岩地板 · 大", "Large quartzite floor"],
    ["玄武岩地板 · 大", "Large basalt floor"],
    ["黑曜石地板 · 大", "Large obsidian floor"],
    ["红色大理石地板 · 大", "Large red marble floor"],
    ["白色大理石地板 · 大", "Large white marble floor"],
    ["黄色大理石地板 · 大", "Large yellow marble floor"],
    ["页岩地板 · 大", "Large shale floor"],
    ["石锄", "Stone hoe"],
    ["铜锄", "Copper hoe"],
    ["铁锄", "Iron hoe"],
    ["合金锄", "Alloy hoe"],
];
pub(super) fn name(id: usize, en: bool) -> &'static str {
    NAMES[id - 367][en as usize]
}

pub(super) fn append(list: &mut Vec<Recipe>, station: usize) {
    if station == 1 {
        // 工作台制作整块地板。用原数量的材料铺大格，四分格不再有独立低价配方。
        for r in list.iter_mut() {
            r.out = match r.out {
                250..=255 => r.out + 121,
                353..=359 => r.out + 24,
                other => other,
            };
        }
        for (id, material) in [1, 18, 19, 24].into_iter().enumerate() {
            list.push(Recipe {
                out: 384 + id,
                n: 1,
                cost: vec![(0, 2), (material, 2)],
            });
        }
    }
    if station > 1 {
        return;
    }
    list.push(Recipe {
        out: 368,
        n: 2,
        cost: vec![(285, 1), (2, 1)],
    });
    // 整块填海物可随身拆开；泥土小堆合回原料，避免重复加工产生额外物资。
    for (large, small) in [(63, 367), (368, 369), (286, 370)]
        .into_iter()
        .chain((371..=383).zip((250..=255).chain(353..=359)))
    {
        list.push(Recipe {
            out: small,
            n: 4,
            cost: vec![(large, 1)],
        });
        list.push(Recipe {
            out: if large == 63 { 285 } else { large },
            n: 1,
            cost: vec![(small, 4)],
        });
    }
}

#[test]
fn quarters_conserve_material_and_crops_need_no_recipe() {
    use super::*;
    let table = recipes(1);
    assert!(!table.iter().any(|r| matches!(r.out, 56 | 71..=74)));
    for large in 371..=383 {
        let mut b = [Stack::default(); 8];
        assert!(add(&mut b, large, 1));
        let cut = table
            .iter()
            .find(|r| r.cost == [(large, 1)] && r.n == 4)
            .unwrap();
        assert!(cut.make(&mut b));
        assert_eq!(count(&b, cut.out), 4);
        let join = table
            .iter()
            .find(|r| r.out == large && r.cost == [(cut.out, 4)])
            .unwrap();
        assert!(join.make(&mut b));
        assert_eq!(count(&b, large), 1);
    }
}
