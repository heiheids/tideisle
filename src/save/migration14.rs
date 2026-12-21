//! v14 取消独立种子。磁盘快照和旧版整岛备份共用一次原位升级，绝不重新入包或合堆。
use super::{Island, Stack};
use crate::settlement;
use std::collections::HashSet;

fn seed(s: &mut Stack) {
    s.id = match s.id {
        56 => 4,
        71..=74 => s.id - 4,
        _ => return,
    };
}

pub(super) fn upgrade(d: &mut Island) {
    if matches!(d.version, 16 | 17) {
        d.version = super::VERSION;
        return;
    }
    if (3..16).contains(&d.version) {
        crate::ruins::preserve_rooms(d);
    }
    if matches!(d.version, 14 | 15) {
        if d.version == 14 {
            crate::industry::migrate14(&mut d.world);
        }
        crate::industry::tray::migrate(&mut d.world);
        d.version = super::VERSION;
        return;
    }
    if !(3..14).contains(&d.version) {
        return;
    }
    for s in d
        .bag
        .iter_mut()
        .chain(&mut d.gear)
        .chain(d.loot.iter_mut().map(|v| &mut v.item))
    {
        seed(s);
    }
    for h in &mut d.others {
        for s in h
            .bag
            .iter_mut()
            .chain(&mut h.gear)
            .chain(h.loot.iter_mut().map(|v| &mut v.item))
        {
            seed(s);
        }
    }
    let w = &mut d.world;
    let mut seen: HashSet<_> = w.farmland.iter().map(|p| p.as_ivec2()).collect();
    for site in &mut w.built {
        site.chest.iter_mut().for_each(seed);
        // 保留老作物的精确位置和播种时间。仅耕地吸附；浆果、空槽、遗迹内的作物不补田。
        if !settlement::crop(site.id) || site.id == settlement::BERRIES {
            continue;
        }
        let p = settlement::snap(4, site.p);
        if p.is_finite()
            && p.abs().max_element() <= crate::horizon::PASSAGE - 50.
            && seen.insert(p.as_ivec2())
        {
            w.farmland.push(p);
        }
    }
    d.version = super::VERSION;
}

/// 圆形旧海岸没有网格，不参与占格。每个大格分组内可有四个小格，但不能跨尺寸叠放。
pub(super) fn valid_blocks(w: &crate::world::World) -> bool {
    let Some(first) = w.blocks_from else {
        return true;
    };
    if first >= w.patches.len() {
        return false;
    }
    let mut sizes = std::collections::HashMap::new();
    let mut fills = HashSet::new();
    let mut same_size = |p| {
        let large = settlement::snap(11, p);
        *sizes.entry(large.as_ivec2()).or_insert(p == large) == (p == large)
    };
    w.digs.iter().copied().all(&mut same_size)
        && (first..w.patches.len()).all(|i| {
            let p = w.patches[i];
            let id = w.fill_item(i);
            p.is_finite()
                && p.abs().max_element() <= crate::world::LIMIT - crate::world::PATCH_RADIUS
                && settlement::snap(id, p) == p
                && same_size(p)
                && fills.insert(p.as_ivec2())
                && (!matches!(id, 368 | 369) || w.settling_at(i))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        craft::Site,
        loot::Drop,
        save::{self, Hero},
        world::SPAWN,
    };
    use macroquad::prelude::vec2;
    use std::fs;

    fn stack(id: usize, n: u32) -> Stack {
        Stack {
            id,
            n,
            ..Default::default()
        }
    }

    #[test]
    fn v14_rejects_invalid_grids_and_out_of_range_input() {
        let mut d = Island {
            id: 1001,
            name: "冬青".into(),
            ..Default::default()
        };
        let w = &mut d.world;
        let p = vec2(640., 0.);
        w.blocks_from = Some(usize::MAX);
        assert!(!super::valid_blocks(w));
        w.patches.push(p);
        w.blocks_from = Some(0);
        w.fill_materials.push((0, 369));
        assert!(!super::valid_blocks(w));
        w.settling.push((0, 240.));
        w.digs.push(p);
        assert!(super::valid_blocks(w));
        w.digs[0] = vec2(660., 20.);
        assert!(!super::valid_blocks(w));
        w.digs.clear();
        w.patches.push(p);
        w.fill_materials.push((1, 367));
        assert!(!super::valid_blocks(w));
        w.patches[1].x += 40.;
        assert!(save::valid(&d));
        d.selected = usize::MAX;
        assert!(!save::valid(&d));
        d.selected = 0;
        d.bag[0] = stack(usize::MAX, 1);
        assert!(!save::valid(&d));
    }

    #[test]
    fn v13_migrates_every_seed_and_does_not_move_crops() {
        let tmp = std::env::temp_dir();
        let id = save::new_id(&tmp);
        let root = tmp.join(format!("tide-crops-{id}"));
        let old = root.join("v13");
        let dir = root.join("v16");
        fs::create_dir_all(&old).unwrap();
        let mut d = Island {
            version: 13,
            id,
            name: "秋禾".into(),
            time: 16.,
            ..Default::default()
        };
        d.bag.fill(stack(56, 100));
        d.bag[63] = stack(71, 3);
        d.loot.push(Drop::new(SPAWN, stack(72, 1), d.time));
        let mut h = Hero {
            name: "海月".into(),
            ..Default::default()
        };
        h.bag[0] = stack(73, 11);
        h.loot.push(Drop::new(SPAWN, stack(74, 1), d.time));
        d.others.push(h);
        let crop = vec2(-82., -41.);
        for (id, p) in [
            (8, SPAWN),
            (4, crop),
            (13, crop + vec2(5., 1.)),
            (16, vec2(120., 0.)),
            (settlement::BERRIES, vec2(40., 0.)),
            (settlement::VACANT, vec2(0., 0.)),
        ] {
            d.world.built.push(Site {
                id,
                p,
                since: 12.,
                vertical: false,
                chest: if id == 8 {
                    vec![stack(74, 55); 100]
                } else {
                    vec![]
                },
            });
        }
        let mut json = serde_json::to_value(&d).unwrap();
        json["world"].as_object_mut().unwrap().remove("factory");
        json["drops"] = serde_json::json!([[SPAWN, stack(56, 1)]]);
        let bytes = serde_json::to_vec(&json).unwrap();
        let file = &save::legacy_paths(&old, id)[0];
        fs::write(file, &bytes).unwrap();
        save::import_old(&dir, &old, 13).unwrap();
        let x = save::load(&dir, id).unwrap();
        assert_eq!(x.version, save::VERSION);
        assert_eq!(x.bag[0], stack(4, 100));
        assert_eq!(x.bag[63], stack(67, 3));
        assert_eq!(x.loot[0].item, stack(68, 1));
        assert_eq!(x.loot[0].expires, d.loot[0].expires);
        assert_eq!(x.loot[1].item, stack(4, 1));
        assert_eq!(x.others[0].bag[0], stack(69, 11));
        assert_eq!(x.others[0].loot[0].item, stack(70, 1));
        assert_eq!(x.world.built[0].chest, vec![stack(70, 55); 100]);
        assert_eq!(x.world.built[1].p, crop);
        assert_eq!(x.world.built[1].since, 12.);
        assert_eq!(x.world.farmland, vec![vec2(-80., -40.), vec2(120., 0.)]);
        assert_eq!(fs::read(file).unwrap(), bytes);
        fs::remove_dir_all(root).unwrap();
    }
}
