//! 构造旧版磁盘快照，经实际目录扫描和回读验证迁移，不接触玩家存档。
use super::*;
use crate::{dungeon, loot::Drop, ruins};
use macroquad::prelude::vec2;

#[test]
fn v12_keeps_flags_and_separates_each_heroes_chart() {
    let tmp = std::env::temp_dir();
    let root = tmp.join(format!(
        "tide-chart-{}-{}",
        std::process::id(),
        new_id(&tmp)
    ));
    let old = root.join("v12");
    let dir = root.join("v16");
    fs::create_dir_all(&old).unwrap();
    let d = Island {
        version: 12,
        id: 412,
        name: "海月".into(),
        marks: vec![SPAWN],
        others: vec![Hero {
            name: "帆".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut v = serde_json::to_value(&d).unwrap();
    v.as_object_mut().unwrap().remove("explored");
    let hero = v["others"][0].as_object_mut().unwrap();
    hero.remove("marks");
    hero.remove("explored");
    fs::write(&legacy_paths(&old, d.id)[0], serde_json::to_vec(&v).unwrap()).unwrap();
    import_old(&dir, &old, 12).unwrap();
    let mut x = load(&dir, d.id).unwrap();
    assert!(x.world.digs.is_empty());
    assert_eq!(x.marks, d.marks);
    x.explored.reveal(SPAWN);
    x.swap_hero(1);
    assert!(x.marks.is_empty() && !x.explored.contains(SPAWN));
    let remote = vec2(24000., 4000.);
    x.marks.push(remote);
    x.explored.reveal(remote);
    // 和联机结算一样，再交换同一槽位以还原岛主。
    assert!(x.swap_hero(1));
    store(&dir, &x).unwrap();
    let y = load(&dir, d.id).unwrap();
    assert!(y.explored.contains(SPAWN) && !y.explored.contains(remote));
    assert!(y.others[0].explored.contains(remote));
    assert_eq!(y.others[0].marks, vec![remote]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn v11_preserves_old_islands_and_moves_only_dungeon_positions_once() {
    let tmp = std::env::temp_dir();
    let root = tmp.join(format!(
        "tide-v14-migration-{}-{}",
        std::process::id(),
        new_id(&tmp)
    ));
    fs::create_dir(&root).unwrap();
    let old = root.join("v11");
    let dir = root.join("v16");
    fs::create_dir(&old).unwrap();

    // 编号与种子故意不同；保留一处非生成器默认的海岸，防止重造整张地图也通过测试。
    let seed = 82731;
    let mut d = Island {
        id: 411,
        version: 11,
        name: "海月".into(),
        title: "旧日群岛".into(),
        seed: Some(seed),
        world: World::seeded(seed),
        time: 235.,
        ..Default::default()
    };
    // v11 不含远洋入口标记，构造真实的历史数据。
    for s in &mut d.world.isles {
        s.gate = None;
    }
    let outer = d.world.isles.split_off(24);
    d.world.isles[0].shape ^= 4;
    d.world
        .nodes
        .retain(|n| n.p.abs().max_element() < 7200. && n.kind <= 17);
    d.world.orchard.clear();
    d.world.runs[0] = 3;
    d.world.patches.push(vec2(350., 24.));
    d.marks.push(vec2(-1250., 740.));

    // 从实际蓝图取石门的局部坐标，独立按 v11 坐标协议构造两处遗迹入口。
    let mut gates = d
        .world
        .isles
        .iter()
        .enumerate()
        .filter(|(_, isle)| dungeon::site(&d.world.isles, isle))
        .map(|(i, isle)| vec2(12000. + 4096. * i as f32, 0.) + ruins::plan(&d.world, isle).start);
    let entry = gates.next().unwrap();
    let second = gates.next().unwrap();
    let surface = SPAWN + vec2(12., 0.);
    let stack = |id, n| Stack {
        id,
        n,
        ..Default::default()
    };
    d.player = entry;
    d.world.fires.push(entry);
    crate::kitchen::preview(&mut d, crate::inventory::Mode::Kitchen(0));
    assert!(crate::kitchen::busy(&d, entry));
    d.world.built.push(crate::craft::Site {
        p: second,
        id: 1,
        since: 22.,
        vertical: false,
        chest: vec![],
    });
    d.bag[12] = stack(10, 39);
    d.loot
        .push(Drop::new(entry + vec2(5., 1.), stack(11, 1), d.time));
    d.loot.push(Drop::new(surface, stack(12, 1), d.time));
    let mut offline = Hero {
        name: "星帆".into(),
        player: second,
        ..Default::default()
    };
    offline.bag[17] = stack(13, 20);
    offline
        .loot
        .push(Drop::new(second + vec2(-4., 3.), stack(14, 1), d.time));
    d.others.push(offline);
    d.others.push(Hero {
        name: "白沙".into(),
        player: surface,
        loot: vec![Drop::new(SPAWN, stack(15, 1), d.time)],
        ..Default::default()
    });
    let original = &legacy_paths(&old, d.id)[0];
    let bytes = serde_json::to_vec(&d).unwrap();
    fs::write(original, &bytes).unwrap();

    import_old(&dir, &old, 11).unwrap();
    let mut migrated = load(&dir, d.id).expect("应能从 v11 原档迁移并回读");
    assert_eq!(
        (migrated.version, migrated.id, migrated.seed),
        (VERSION, d.id, Some(seed))
    );
    assert_eq!(migrated.title, d.title);
    let mut geography = migrated.world.isles.clone();
    for s in &mut geography {
        s.gate = None;
    }
    assert_eq!(&geography[..24], d.world.isles.as_slice());
    assert!(!outer.is_empty());
    assert_eq!(&geography[24..], outer.as_slice());
    assert_eq!(migrated.world.runs, d.world.runs);
    assert_eq!(migrated.world.patches, d.world.patches);
    assert_eq!(migrated.marks, d.marks);
    assert_eq!(migrated.bag, d.bag);
    assert_eq!(migrated.others.len(), 2);
    assert_eq!(migrated.others[0].bag, d.others[0].bag);
    let delta = vec2(64000. - 12000., 0.);
    assert_eq!(migrated.player, entry + delta);
    assert_eq!(migrated.world.built.last().unwrap().p, second + delta);
    assert_eq!(migrated.world.fires[0], entry + delta);
    assert!(crate::kitchen::busy(&migrated, entry + delta));
    assert_eq!(migrated.others[0].player, second + delta);
    assert_eq!(migrated.others[1].player, surface);
    d.loot[0].p += delta;
    d.others[0].loot[0].p += delta;
    assert_eq!(migrated.loot, d.loot);
    for (actual, expected) in migrated.others.iter().zip(&d.others) {
        assert_eq!(actual.loot, expected.loot);
    }

    // v14 玩过并保存后再迁移，主档、临时档、备用档都不能被旧版回滚或重复平移。
    migrated.coins = 707;
    store(&dir, &migrated).unwrap();
    let snapshots = || paths(&dir, d.id).map(|p| fs::read(p).ok());
    let before = snapshots();
    import_old(&dir, &old, 11).unwrap();
    assert_eq!(snapshots(), before);
    assert_eq!(list(&dir).len(), 1);
    assert_eq!(fs::read(original).unwrap(), bytes);
    assert_eq!(fs::read_dir(&old).unwrap().count(), 1);
    fs::remove_dir_all(root).unwrap();
}
