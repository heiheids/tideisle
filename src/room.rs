//! 房主权威模拟。客户端只发操作，背包、掉落和物品交易在同一线程按序提交。
//! Room 不调用窗口 API。后续独立服务端可自行驱动 begin / step，并替换接入策略。
use crate::{
    game::Game,
    input::Controls,
    inventory::{Inventory, Mode},
    save::{Hero, Island},
    wire::{VERSION, Wire},
};
use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};
use std::{
    io::{self, ErrorKind},
    net::{Ipv4Addr, SocketAddr, TcpListener},
    time::Instant,
};
mod vicinity;
pub const CAPACITY: usize = 8;
pub const PORT: u16 = 38645;
pub fn local(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_loopback() || ip.is_link_local()
}
#[derive(Serialize, Deserialize)]
pub struct Hello {
    pub profile: u64,
    pub proof: [u8; 32],
    pub version: u16,
    pub name: String,
    pub character: usize,
}
#[derive(Serialize, Deserialize, Default)]
pub struct Input {
    pub keys: Controls,
    pub mode: Option<Mode>,
    pub paused: bool,
    pub chat: Option<String>,
    pub pin: Option<crate::feed::Pin>,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Member {
    pub limit: usize,
    pub name: String,
    pub character: usize,
    pub pos: Vec2,
    pub face: usize,
    pub moving: bool,
    // 旁观者只需外观编号，不传角色背包、词条或耐久。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weapon: Option<usize>,
    pub hp: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tide_phase: Option<f32>,
}
pub type Snapshot = (Game, Inventory, Vec<Member>, usize);
pub fn password_ok(s: &str) -> bool {
    (6..=32).contains(&s.len()) && s.bytes().all(|x| x.is_ascii_graphic())
}
// 每条连接单独发随机挑战，房间口令不写入游戏快照和存档。
impl Hello {
    fn mac(&self, key: &str, challenge: &[u8; 32]) -> hmac::Hmac<sha2::Sha256> {
        use hmac::Mac;
        let mut m = hmac::Hmac::<sha2::Sha256>::new_from_slice(key.as_bytes()).unwrap();
        m.update(challenge);
        m.update(&self.version.to_le_bytes());
        m.update(&self.profile.to_le_bytes());
        m.update(&(self.character as u64).to_le_bytes());
        m.update(self.name.as_bytes());
        m
    }
    pub fn sign(&mut self, key: &str, challenge: &[u8; 32]) {
        use hmac::Mac;
        self.proof = self.mac(key, challenge).finalize().into_bytes().into();
    }
    fn valid(&self, key: &str, challenge: &[u8; 32]) -> bool {
        use hmac::Mac;
        self.mac(key, challenge).verify_slice(&self.proof).is_ok()
    }
}
struct Pending {
    challenge: [u8; 32],
    wire: Wire,
    ip: Ipv4Addr,
    hello: Option<Hello>,
    since: Instant,
}
struct Peer {
    wire: Wire,
    index: usize,
    actor: Game,
    inv: Inventory,
    input: Input,
    spawn: f32,
    swing: f32,
}
pub struct Room {
    pub limit: usize,
    password: String,
    listener: TcpListener,
    waiting: Vec<Pending>,
    peers: Vec<Peer>,
    // 仅房主修改规则，下一次模拟前丢弃针对旧模式界面的点击。
    last_rules: Option<crate::rules::Mode>,
    cooldown: f32,
    pub members: Vec<Member>,
}
impl Room {
    pub fn bind(addr: SocketAddr, password: &str) -> io::Result<Self> {
        if !password_ok(password) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let listener = TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            listener,
            limit: CAPACITY,
            password: password.into(),
            waiting: vec![],
            peers: vec![],
            last_rules: None,
            cooldown: 0.,
            members: vec![],
        })
    }
    #[cfg(test)]
    pub fn address(&self) -> SocketAddr {
        self.listener.local_addr().unwrap()
    }
    pub fn guests(&self) -> usize {
        self.peers.len()
    }
    pub fn request(&self) -> Option<String> {
        let p = self.waiting.iter().find(|p| p.hello.is_some())?;
        let h = p.hello.as_ref()?;
        Some(format!("{} · {}", h.name, p.ip))
    }
    pub fn decide(&mut self, d: &mut Island, accept: bool) {
        if self.waiting.is_empty() {
            return;
        }
        let Some(index) = self.waiting.iter().position(|p| p.hello.is_some()) else {
            return;
        };
        let p = self.waiting.remove(index);
        let Some(h) = p.hello else {
            return;
        };
        if !accept || self.peers.len() + 1 >= self.limit {
            return;
        }
        // 访客使用独立档位，房主逐次核对昵称和来源后允许恢复该角色。
        let name = format!("·{}", h.name);
        if d.name == name {
            return;
        }
        let index = if let Some(i) = d.others.iter().position(|a| {
            a.name == name
                && (a.profile == h.profile || a.profile == 0 && a.character == h.character)
        }) {
            d.others[i].profile = h.profile;
            i + 1
        } else {
            d.others.push(Hero {
                name,
                profile: h.profile,
                character: h.character,
                ..Default::default()
            });
            d.others.len()
        };
        if self.peers.iter().any(|a| a.index == index) {
            return;
        }
        self.peers.push(Peer {
            wire: p.wire,
            index,
            actor: Game::default(),
            inv: Default::default(),
            input: Default::default(),
            spawn: 0.,
            swing: 0.,
        });
    }
    pub fn begin(&mut self, g: &mut Game) {
        self.last_rules.get_or_insert(g.data.rules);
        for _ in 0..8 {
            let Ok((stream, SocketAddr::V4(addr))) = self.listener.accept() else {
                break;
            };
            if local(*addr.ip())
                && self.peers.len() + self.waiting.len() + 1 < self.limit
                && let Ok(mut wire) = Wire::new(stream)
            {
                let mut challenge = [0; 32];
                if getrandom::fill(&mut challenge).is_err() || wire.send(&challenge).is_err() {
                    continue;
                }
                self.waiting.push(Pending {
                    challenge,
                    wire,
                    ip: *addr.ip(),
                    hello: None,
                    since: Instant::now(),
                });
            }
        }
        self.waiting.retain_mut(|p| {
            if p.since.elapsed().as_secs() > 25 {
                return false;
            }
            if p.hello.is_none() {
                match p.wire.receive::<Hello>(512) {
                    Ok(Some(h))
                        if h.version == VERSION
                            && h.valid(&self.password, &p.challenge)
                            && h.character < 4
                            && !h.name.is_empty()
                            && h.name.chars().count() <= 12
                            && !h.name.chars().any(char::is_control) =>
                    {
                        p.hello = Some(h)
                    }
                    Ok(None) => (),
                    _ => return false,
                }
            }
            true
        });
        self.refresh_online(&mut g.data);
    }
    fn refresh_online(&self, d: &mut Island) {
        d.online.clear();
        d.online.push(d.player);
        for peer in &self.peers {
            d.online.push(d.others[peer.index - 1].player);
            d.others[peer.index - 1].present = true;
        }
    }
    fn collect(&mut self, g: &Game) {
        self.members = std::iter::once((0, g))
            .chain(self.peers.iter().map(|p| (p.index, &p.actor)))
            .map(|(i, a)| {
                let h = g.data.heroes().nth(i).unwrap();
                Member {
                    limit: self.limit,
                    name: h.name.into(),
                    character: h.character,
                    pos: h.player,
                    face: a.facing,
                    moving: a.moving,
                    weapon: h
                        .bag
                        .get(56 + h.selected)
                        .and_then(|s| (s.n > 0 && s.id < crate::items::LIMIT).then_some(s.id)),
                    hp: h.stats.hp,
                    tide_phase: h.stats.tide_phase(),
                }
            })
            .collect();
    }
    pub fn broadcast(&mut self, g: &mut Game, name: &str, text: &str) {
        let text = crate::chat::clean(text);
        g.feed.push(Some(name), &text);
        for peer in &mut self.peers {
            peer.actor.feed.push(Some(name), &text);
        }
    }
    pub fn step(&mut self, g: &mut Game, dt: f32) {
        let changed = self
            .last_rules
            .replace(g.data.rules)
            .is_some_and(|old| old != g.data.rules);
        if changed {
            // 切回生存时无筏角色可能已被送回营地，立即更新全员位置与快照。
            self.refresh_online(&mut g.data);
            self.cooldown = 0.;
        }
        self.cooldown -= dt;
        let publish = self.cooldown <= 0.;
        if publish {
            self.cooldown = 0.05;
        }
        // 先结算所有席位，再统一采样。否则后排访客施法会落后一帧，前排看到的世界也不完整。
        let mut seat = 0;
        let mut messages = Vec::new();
        self.peers.retain_mut(|p| {
            seat += 1;
            if p.poll().is_err() {
                return false;
            }
            p.with_island(&mut g.data, seat, |p| {
                if let Some(text) = p.input.chat.take() {
                    messages.push((p.actor.data.name.clone(), text));
                }
                if !p.actor.data.spirit
                    && let Some(pin) = p.input.pin.take()
                {
                    pin.apply(&mut p.actor.data);
                }
                if changed {
                    // 旧配方页与创造目录的按钮位置不同，切换帧只接收聊天和标记。
                    let a = &mut p.actor;
                    a.stop();
                    a.mode = None;
                    p.inv = Default::default();
                    p.input = Default::default();
                    a.say(
                        a.data.rules.switch_notice(a.data.en),
                        crate::sound::Cue::Tap,
                    );
                }
                p.simulate(dt);
                if !p.actor.data.spirit {
                    p.actor.data.explored.reveal(p.actor.data.player);
                }
            });
            g.dirty |= p.actor.dirty;
            p.actor.dirty = false;
            true
        });
        for (name, text) in messages {
            self.broadcast(g, &name, &text);
        }
        if publish {
            self.collect(g);
            let mut seat = 0;
            self.peers.retain_mut(|p| {
                seat += 1;
                if !p.wire.idle() {
                    return true;
                }
                p.with_island(&mut g.data, seat, |p| {
                    let private = std::mem::take(&mut p.actor.data.others);
                    let sent = vicinity::with_view(&mut p.actor, |view| {
                        p.wire.send(&(view, &p.inv, &self.members, seat))
                    });
                    p.actor.data.others = private;
                    sent.is_ok()
                })
            });
        }
        g.data.online.clear();
        for h in &mut g.data.others {
            h.present = false;
        }
    }
}
impl Peer {
    /// 模拟与发包共享同一套交换逻辑，发送出错也要先还原房主及私人时钟。
    fn with_island<T>(
        &mut self,
        d: &mut Island,
        seat: usize,
        op: impl FnOnce(&mut Self) -> T,
    ) -> T {
        d.swap_hero(self.index);
        d.seat = seat;
        d.wild.swap_clock(&mut self.spawn, &mut self.swing);
        std::mem::swap(d, &mut self.actor.data);
        let result = op(self);
        std::mem::swap(d, &mut self.actor.data);
        d.wild.swap_clock(&mut self.spawn, &mut self.swing);
        d.seat = 0;
        d.swap_hero(self.index);
        result
    }
    fn poll(&mut self) -> io::Result<()> {
        if let Some(mut f) = self.wire.receive::<Input>(2048)? {
            let c = &mut f.keys;
            if c.hot.is_some_and(|i| i >= 8)
                || !c.axis.is_finite()
                || !c.pointer.is_finite()
                || c.pointer.abs().max_element() > 8192.
                || !c.wheel.is_finite()
            {
                return Err(ErrorKind::InvalidData.into());
            }
            c.axis = c.axis.clamp_length_max(1.);
            self.input = f;
        } else {
            let c = self.input.keys;
            self.input.keys = Controls {
                axis: c.axis,
                held: c.held,
                right_held: c.right_held,
                no_follow: c.no_follow,
                pointer: c.pointer,
                viewport: c.viewport,
                snap: c.snap,
                sweep: c.sweep,
                normal: c.normal,
                auto_aim: c.auto_aim,
                heavy: c.heavy,
                shift: c.shift,
                ..Default::default()
            };
        }
        Ok(())
    }
    fn simulate(&mut self, dt: f32) {
        let a = &mut self.actor;
        if a.data.spirit {
            a.stop();
            a.mode = None;
            return;
        }
        let c = self.input.keys;
        let mode = a.mode;
        if self.input.paused || mode != self.input.mode {
            a.stop();
            a.update(&Controls::default(), dt);
            return;
        }
        if let Some(m) = mode {
            a.update(&Controls::default(), dt);
            self.inv.bench_at = a.station_at.filter(|_| m == Mode::Bench);
            if !a.station_matches() || a.mode.is_none() || self.inv.update(&mut a.data, m, &c) {
                a.mode = None;
                self.inv = Default::default();
            }
        } else {
            a.update(&c, dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{items, save, world::SPAWN};
    use std::net::TcpStream;
    fn host() -> (Room, Game) {
        let r = Room::bind(([127, 0, 0, 1], 0).into(), "test-pass").unwrap();
        let mut g = Game::default();
        g.data.id = 123;
        g.data.name = "Host".into();
        g.data.world.nodes.clear();
        g.data.world.orchard.clear();
        assert!(g.data.world.place(8, SPAWN, 0.));
        (r, g)
    }
    fn connect(r: &mut Room, g: &mut Game, name: &str) -> Wire {
        connect_as(r, g, name, 0)
    }
    fn challenge_from(r: &mut Room, g: &mut Game, c: &mut Wire) -> [u8; 32] {
        // 回环连接也可能延迟到下一帧才能 accept，等待期间继续驱动房主。
        let deadline = Instant::now() + std::time::Duration::from_secs(2);
        loop {
            r.begin(g);
            if let Some(v) = c.receive(512).unwrap() {
                return v;
            }
            assert!(Instant::now() < deadline, "等待房间握手超时");
            std::thread::yield_now();
        }
    }
    fn connect_as(r: &mut Room, g: &mut Game, name: &str, profile: u64) -> Wire {
        let mut c =
            Wire::new(TcpStream::connect(r.listener.local_addr().unwrap()).unwrap()).unwrap();
        let challenge = challenge_from(r, g, &mut c);
        let mut hello = Hello {
            proof: [0; 32],
            profile,
            version: VERSION,
            name: name.into(),
            character: 2,
        };
        hello.sign("test-pass", &challenge);
        c.send(&hello).unwrap();
        for _ in 0..100 {
            r.begin(g);
            if r.request().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(r.request().is_some());
        r.decide(&mut g.data, true);
        c
    }

    #[test]
    fn same_name_guests_rejoin_only_their_own_character() {
        let (mut r, mut g) = host();
        g.data.profile = 902;
        let first = connect_as(&mut r, &mut g, "青禾", 902);
        g.data.others[0].coins = 17;
        let _other = connect_as(&mut r, &mut g, "青禾", 903);
        turn(&mut r, &mut g);
        assert_eq!(g.data.others.len(), 2);
        assert_ne!(g.data.others[1].coins, 17);
        drop(first);
        for _ in 0..100 {
            turn(&mut r, &mut g);
            if r.guests() == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let _back = connect_as(&mut r, &mut g, "青禾", 902);
        turn(&mut r, &mut g);
        assert_eq!(r.guests(), 2);
        assert_eq!(g.data.others.len(), 2);
        assert_eq!(
            (g.data.others[0].profile, g.data.others[0].coins),
            (902, 17)
        );
        assert_eq!((g.data.profile, g.data.name.as_str()), (902, "Host"));
    }
    fn turn(r: &mut Room, g: &mut Game) {
        r.begin(g);
        g.update(&Controls::default(), 0.05);
        r.step(g, 0.05);
    }
    #[test]
    fn chat_reaches_every_seat_once_but_pins_stay_private() {
        let (mut room, mut g) = host();
        let mut a = connect(&mut room, &mut g, "海月");
        let mut b = connect(&mut room, &mut g, "Bob");
        let pin = Vec2::new(120., -60.);
        room.broadcast(&mut g, "岛主", "出发");
        a.send(&Input {
            paused: true,
            chat: Some("风".repeat(50)),
            pin: Some(crate::feed::Pin::Add(pin)),
            ..Default::default()
        })
        .unwrap();
        for _ in 0..4 {
            turn(&mut room, &mut g);
            let (x, _, _, _) = rewards::receive(&mut a);
            let (y, _, _, _) = rewards::receive(&mut b);
            assert_eq!(x.feed.players(), g.feed.players());
            assert_eq!(y.feed.players(), g.feed.players());
            assert!(y.data.marks.is_empty() && g.data.marks.is_empty());
            if g.feed.players().len() == 2 {
                assert_eq!(x.data.marks, vec![pin]);
                assert!(x.data.explored.contains(x.data.player));
            }
        }
        assert_eq!(
            g.feed.players(),
            vec![("岛主", "出发"), ("·海月", "风".repeat(40).as_str())]
        );
        assert_eq!(g.data.others[0].marks, vec![pin]);
    }
    #[test]
    fn guest_right_follow_keeps_walking_between_packets_and_stops_on_release() {
        let (mut r, mut g) = host();
        g.data.world.built.clear();
        g.data.settings.follow = false;
        let mut c = connect(&mut r, &mut g, "Walk");
        let guest = &mut g.data.others[0];
        guest.selected = 0;
        guest.bag[56] = items::Stack {
            id: 222,
            n: 1,
            ..Default::default()
        };
        let mut old = guest.player;
        c.send(&Input {
            keys: Controls {
                right: true,
                right_held: true,
                normal: true,
                pointer: Vec2::new(880., 375.),
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap();
        r.peers[0].wire.wait_for_input_frame();
        for frame in 0..3 {
            turn(&mut r, &mut g);
            let (v, _, party, seat) = rewards::receive(&mut c);
            assert!(v.data.player.x > old.x && party[seat].moving);
            if frame == 0 {
                assert!(v.data.wild.swings.iter().any(|s| s.seat == seat));
            }
            old = v.data.player;
        }
        c.send(&Input::default()).unwrap();
        r.peers[0].wire.wait_for_input_frame();
        turn(&mut r, &mut g);
        let (v, _, party, seat) = rewards::receive(&mut c);
        assert_eq!(old, v.data.player);
        assert!(!party[seat].moving);
    }
    #[test]
    fn limit_and_guest_hardcore() {
        let (mut r, mut g) = host();
        r.limit = 2;
        g.data.rules = crate::rules::Mode::Hardcore;
        let mut c = connect(&mut r, &mut g, "Ivy");
        let _other = TcpStream::connect(r.address()).unwrap();
        r.begin(&mut g);
        assert!(r.waiting.is_empty());
        g.data.others[0].stats.hp = 0.;
        turn(&mut r, &mut g);
        assert!(g.data.spirit);
        let (snapshot, _, members, _) = rewards::receive(&mut c);
        assert!(snapshot.data.spirit);
        assert_eq!(members[0].limit, 2);
        let t = g.data.time;
        turn(&mut r, &mut g);
        assert_eq!(g.data.time, t);
    }
    #[test]
    fn password_gate() {
        assert!(Room::bind(([127, 0, 0, 1], 0).into(), "").is_err());
        let (mut room, mut g) = host();
        for key in ["", "bad-pass"] {
            let mut c = Wire::new(TcpStream::connect(room.listener.local_addr().unwrap()).unwrap())
                .unwrap();
            let nonce = challenge_from(&mut room, &mut g, &mut c);
            let mut h = Hello {
                profile: 0,
                version: VERSION,
                name: "Visitor".into(),
                character: 0,
                proof: [0; 32],
            };
            h.sign(key, &nonce);
            c.send(&h).unwrap();
            for _ in 0..100 {
                room.begin(&mut g);
                if room.waiting.is_empty() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert!(
                room.waiting.is_empty() && room.request().is_none() && g.data.others.is_empty()
            );
        }
        let _client = connect(&mut room, &mut g, "Visitor");
        assert_eq!(room.peers.len(), 1);
    }
    mod market;
    mod placement;
    mod rewards;
    mod spawn;
    mod switching;
    mod tide;
    #[test]
    fn eight_seats_share_one_clock_and_one_chest() {
        let (mut r, mut g) = host();
        let mut clients: Vec<_> = (1..8)
            .map(|i| connect(&mut r, &mut g, &format!("Guest{i}")))
            .collect();
        let _extra = TcpStream::connect(r.listener.local_addr().unwrap()).unwrap();
        items::add(&mut g.data.world.built[0].chest, 25, 3);
        for c in &mut clients {
            c.send(&Input {
                keys: Controls {
                    right: true,
                    pointer: Vec2::new(640., 365.),
                    ..Default::default()
                },
                ..Default::default()
            })
            .unwrap();
        }
        turn(&mut r, &mut g);
        assert_eq!(g.data.time, 0.05);
        assert_eq!(r.members.len(), 8);
        assert!(r.waiting.is_empty());
        for c in &mut clients {
            let mut frame = None;
            for _ in 0..100 {
                frame = c.receive::<Snapshot>(crate::wire::MAX_FRAME).unwrap();
                if frame.is_some() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            let (v, _, players, seat) = frame.unwrap();
            assert_eq!(v.mode, Some(Mode::Chest(0)));
            assert!(v.data.others.is_empty());
            assert_eq!(v.data.name, players[seat].name);
            assert!(save::valid(&v.data));
            c.send(&Input {
                mode: v.mode,
                keys: Controls {
                    right: true,
                    shift: true,
                    pointer: Vec2::new(734., 138.),
                    ..Default::default()
                },
                ..Default::default()
            })
            .unwrap();
        }
        turn(&mut r, &mut g);
        assert_eq!(g.data.world.built[0].chest[0].n, 0);
        assert_eq!(
            g.data
                .heroes()
                .map(|h| items::count(h.bag, 25))
                .sum::<u32>(),
            3
        );
        assert_eq!(items::count(&g.data.bag, 25), 0);
        assert!(save::valid(&g.data));
        let old = g.data.others[0].bag.clone();
        clients.remove(0);
        for _ in 0..25 {
            turn(&mut r, &mut g);
            if r.peers.len() == 6 {
                break;
            }
        }
        assert_eq!(r.guests(), 6);
        let _back = connect(&mut r, &mut g, "Guest1");
        turn(&mut r, &mut g);
        assert_eq!(g.data.others.len(), 7);
        assert_eq!(old, g.data.others[0].bag);
    }

    #[test]
    #[ignore = "完整地图和 7 个真实 TCP 客户端，使用 release 测量"]
    fn network_soak() {
        let (mut r, mut g) = host();
        g.data.world = crate::world::World::new();
        let mut clients: Vec<_> = (1..8)
            .map(|i| connect(&mut r, &mut g, &format!("Guest{i}")))
            .collect();
        let start = Instant::now();
        for turn_id in 0..300 {
            for c in &mut clients {
                c.send(&Input {
                    keys: Controls {
                        axis: Vec2::from_angle(turn_id as f32 * 0.1),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .unwrap();
            }
            turn(&mut r, &mut g);
            assert_eq!(r.peers.len(), 7);
            assert!(save::valid(&g.data));
            for (i, c) in clients.iter_mut().enumerate() {
                let deadline = Instant::now() + std::time::Duration::from_secs(2);
                loop {
                    if let Some(s) = c.receive::<Snapshot>(crate::wire::MAX_FRAME).unwrap() {
                        assert!(save::valid(&s.0.data));
                        assert_eq!(s.3, i + 1);
                        if turn_id == 299 && i == 0 {
                            let raw = serde_json::to_vec(&s).unwrap();
                            println!(
                                "snapshot {} -> {} bytes, 300 turns {:?}",
                                raw.len(),
                                miniz_oxide::deflate::compress_to_vec(&raw, 1).len(),
                                start.elapsed()
                            );
                        }
                        break;
                    }
                    assert!(Instant::now() < deadline);
                    std::thread::yield_now();
                }
            }
        }
    }
}
