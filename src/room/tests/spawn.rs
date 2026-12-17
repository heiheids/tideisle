//! 真实房间两席，访客位置要同时参与加载和禁刷判定。客户端不能额外刷新。
use super::*;
use crate::{wild::Wild, world::BLOCK};

fn monsters(w: &Wild) -> Vec<Vec2> {
    let v = serde_json::to_value(w).unwrap();
    v["animals"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| matches!(a["kind"].as_u64(), Some(8 | 10..=12)))
        .map(|a| serde_json::from_value(a["p"].clone()).unwrap())
        .collect()
}

#[test]
fn guest_loads_remote_island_without_duplicate_spawns() {
    let (mut r, mut g) = host();
    let mut c = connect(&mut r, &mut g, "Scout");
    g.data.rules = crate::rules::Mode::Creative;
    let s = *g
        .data
        .world
        .isles
        .iter()
        .find(|s| s.ore >= 16 && crate::dungeon::site(&g.data.world.isles, s))
        .unwrap();
    let guest = s.p + Vec2::Y * 1600.;
    g.data.others[0].player = guest;
    g.data.time = 110.;
    let mut first = None;
    for _ in 0..3 {
        turn(&mut r, &mut g);
        let (v, _, _, _) = rewards::receive(&mut c);
        let points = monsters(&v.data.wild);
        assert_eq!(points, monsters(&g.data.wild));
        for p in &points {
            assert!(p.distance(g.data.player) > 15. * BLOCK && p.distance(guest) > 15. * BLOCK);
        }
        let remote: Vec<_> = points.into_iter().filter(|p| s.distance(*p) < 0.).collect();
        assert_eq!(remote.len(), 1);
        assert!(remote[0].distance(g.data.player) > 25. * BLOCK);
        assert_eq!(first.get_or_insert(remote[0]), &remote[0]);
    }
    // 远岛有概率生成首领。离开时普通怪卸载，首领仍需原地休眠直至换代。
    let snapshot = serde_json::to_value(&g.data.wild).unwrap();
    let sleeping: Vec<Vec2> = snapshot["animals"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["rank"] == 2 && matches!(a["kind"].as_u64(), Some(8 | 10..=12)))
        .map(|a| serde_json::from_value(a["p"].clone()).unwrap())
        .filter(|p| s.distance(*p) < 0.)
        .collect();
    g.data.others[0].player = g.data.player;
    turn(&mut r, &mut g);
    let (v, _, _, _) = rewards::receive(&mut c);
    let remaining: Vec<_> = monsters(&v.data.wild)
        .into_iter()
        .filter(|p| s.distance(*p) < 0.)
        .collect();
    assert_eq!(remaining, sleeping);
}

#[test]
fn eight_seats_follow_separate_oceans_on_the_same_frame() {
    let (mut r, mut g) = host();
    g.data.world = crate::world::World::seeded(g.data.id);
    g.data.rules = crate::rules::Mode::Creative;
    let mut clients: Vec<_> = (1..CAPACITY)
        .map(|i| connect(&mut r, &mut g, &format!("Sailor{i}")))
        .collect();
    // 从东西两侧择点，不依赖随机岛序；任意两席的近景都不应相交。
    let mut ports = Vec::new();
    for i in 0..clients.len() {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let tree = g
            .data
            .world
            .orchard
            .iter_mut()
            .find(|t| t.p.x * side > 12000. && ports.iter().all(|&p| t.p.distance(p) > 6000.))
            .unwrap();
        ports.push(tree.p);
        tree.left = 600.;
    }
    assert_eq!(ports.len(), clients.len());
    let roots = g.data.world.orchard.len();
    let nodes = g.data.world.nodes.len();
    let minerals = |w: &crate::world::World| {
        w.nodes
            .iter()
            .filter(|n| matches!(n.kind, 10..=17 | 331 | 339..=345))
            .map(|n| (n.p, n.kind, n.cooldown))
            .collect::<Vec<_>>()
    };
    // 下一帧轮换位置，防止沿用上一帧或上一位玩家的裁剪结果。
    for frame in 1..=2 {
        for (hero, &p) in g.data.others.iter_mut().zip(&ports) {
            hero.player = p;
        }
        turn(&mut r, &mut g);
        let w = &g.data.world;
        assert_eq!((w.orchard.len(), w.nodes.len()), (roots, nodes));
        let ores = minerals(w);
        assert!(ores.iter().any(|n| n.1 == 331));
        for (i, client) in clients.iter_mut().enumerate() {
            let (view, _, party, seat) = rewards::receive(client);
            let p = ports[i];
            assert_eq!((seat, party.len()), (i + 1, CAPACITY));
            assert_eq!(party[seat].pos, p);
            assert_eq!(view.data.player, p);
            assert_eq!(view.data.time, g.data.time);
            assert!(view.data.others.is_empty());
            assert!(save::valid(&view.data));
            let local = &view.data.world;
            assert_eq!(local.isles, w.isles);
            // 海图不再显示全世界的矿点，近景矿石仍须完整并与房主同帧。
            let nearby: Vec<_> = ores
                .iter()
                .copied()
                .filter(|n| n.0.distance_squared(p) <= 2600. * 2600.)
                .collect();
            assert_eq!(minerals(local), nearby);
            assert!(view.data.explored.contains(p));
            let expected: Vec<_> = w
                .orchard
                .iter()
                .copied()
                .filter(|t| t.p.distance_squared(p) <= 2600. * 2600.)
                .collect();
            assert_eq!(local.orchard, expected);
            let left = local.fruit_tree(p).unwrap().left;
            assert!((left - (600. - frame as f32 * 0.05)).abs() < 0.001);
        }
        ports.rotate_left(1);
    }
}
