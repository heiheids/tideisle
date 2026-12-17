//! 真实回环 TCP 快照。角色档位固定，网络席位会随离线和重连改变，二者不可混用。
use super::*;
use crate::loot;

pub(super) fn receive(c: &mut Wire) -> Snapshot {
    let deadline = Instant::now() + std::time::Duration::from_secs(2);
    loop {
        if let Some(s) = c.receive::<Snapshot>(crate::wire::MAX_FRAME).unwrap() {
            return s;
        }
        assert!(Instant::now() < deadline, "等待个人快照超时");
        std::thread::yield_now();
    }
}

#[test]
fn personal_rewards_survive_seat_change() {
    let (mut r, mut g) = host();
    let mut clients: Vec<_> = (1..8)
        .map(|i| connect(&mut r, &mut g, &format!("Guest{i}")))
        .collect();
    r.begin(&mut g);
    let d = &mut g.data;
    // 访客击杀：普通怪只奖本人，强敌、精英和首领按在线角色发放。
    d.swap_hero(4);
    loot::award(d, 5, 6, 0, SPAWN);
    assert!(d.others.iter().all(|h| h.loot.is_empty()));
    loot::award(d, 5, 7, 0, SPAWN);
    // 猛兽除通常掉落外，每个合资格角色还应收到一份皮毛。
    assert!(
        d.others
            .iter()
            .all(|h| h.loot.len() == 2 && h.loot[1].item.id == 288)
    );
    loot::award(d, 5, 6, 1, SPAWN);
    assert!(
        d.others
            .iter()
            .all(|h| h.loot.len() >= 4 && h.loot[3].item.id == 288)
    );
    loot::award(d, 10, 12, 2, SPAWN);
    d.swap_hero(4);
    // 每人放一个不同的标记，杜绝随机同物品掩盖串包。
    for (i, h) in d.others.iter_mut().enumerate() {
        h.loot.push(loot::Drop::new(
            SPAWN,
            items::Stack {
                id: 222 + i,
                n: 1,
                ..Default::default()
            },
            d.time,
        ));
    }
    let host_loot = d.loot.clone();
    let original: Vec<_> = d.others.iter().map(|h| h.loot.clone()).collect();
    r.step(&mut g, 0.05);
    for (i, c) in clients.iter_mut().enumerate() {
        let (v, _, members, seat) = receive(c);
        assert_eq!(members.len(), 8);
        assert_eq!(seat, i + 1);
        assert!(v.data.others.is_empty());
        assert_eq!(v.data.loot, original[i]);
        assert!(save::valid(&v.data));
    }
    // 同点拾取：只有第一个访客按键，其他人的掉落与房主均不应改变。
    clients[0]
        .send(&Input {
            keys: Controls {
                action: true,
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap();
    for _ in 0..10 {
        turn(&mut r, &mut g);
        if g.data.others[0].loot.len() != original[0].len() {
            break;
        }
    }
    assert_eq!(g.data.others[0].loot.len() + 1, original[0].len());
    assert!(g.data.others[0].bag.contains(&original[0][0].item));
    assert_eq!(g.data.loot, host_loot);
    for (h, old) in g.data.others.iter().zip(&original).skip(1) {
        assert_eq!(&h.loot, old);
    }
    // 第二位访客断开，模拟读档。离线期间不补发，已掉落的词条和时限原样保留。
    clients.remove(1);
    for _ in 0..25 {
        turn(&mut r, &mut g);
        if r.peers.len() == 6 {
            break;
        }
    }
    assert_eq!(r.peers.len(), 6);
    g.data = serde_json::from_slice(&serde_json::to_vec(&g.data).unwrap()).unwrap();
    assert!(save::valid(&g.data));
    r.begin(&mut g);
    loot::award(&mut g.data, 10, 12, 2, SPAWN);
    assert_eq!(g.data.others[1].loot, original[1]);
    assert_eq!(g.data.others[2].loot.len(), original[2].len() + 2);
    r.step(&mut g, 0.05);
    let mut back = connect(&mut r, &mut g, "Guest2");
    turn(&mut r, &mut g);
    let (v, _, _, seat) = receive(&mut back);
    assert_eq!(seat, 7);
    assert_eq!(v.data.name, "·Guest2");
    assert_eq!(v.data.loot, original[1]);
    assert!(v.data.others.is_empty());
    // 首批到期，后发的首领奖励不能提前消失。
    g.data.time = 599.95;
    g.data.residual = 0.;
    turn(&mut r, &mut g);
    assert_eq!(g.data.time, 600.);
    assert!(receive(&mut back).0.data.loot.is_empty());
    assert_eq!(g.data.loot.len(), 2);
    assert_eq!(g.data.others[2].loot.len(), 2);
}
