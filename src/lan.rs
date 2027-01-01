//! 局域网界面与访客连接。进入客机时暂存本机世界，退出、断线均原样恢复。
use crate::{
    game::Game,
    input::Controls,
    inventory::Inventory,
    room::{self, Hello, Input, Member, PORT, Room, Snapshot},
    sound::Cue,
    ui::{GOLD, INK, MINT, PAPER, Ui},
    wire::{self, Wire},
};
use macroquad::prelude::*;
use std::{
    io,
    net::{Ipv4Addr, TcpStream},
    time::{Duration, Instant},
};
struct Guest {
    limit: usize,
    handshake: Option<(Hello, String)>,
    wire: Wire,
    backup: Box<Game>,
    members: Vec<Member>,
    seat: usize,
    wait: Option<Instant>,
    send_in: f32,
    last: Controls,
    chat: Option<String>,
    pin: Option<crate::feed::Pin>,
}
#[derive(Default)]
pub struct Lan {
    room: Option<Room>,
    host_ip: Option<Ipv4Addr>,
    guest: Option<Guest>,
    pub open: bool,
}
// 只询问系统路由会选用的本机网卡，不发送数据包。多网卡环境仍可在网络设置中核对。
fn local_address() -> Option<Ipv4Addr> {
    let sock = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    sock.connect((Ipv4Addr::new(192, 168, 1, 1), PORT)).ok()?;
    match sock.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(ip) if room::local(ip) && !ip.is_loopback() => Some(ip),
        _ => None,
    }
}
pub fn tab() -> Rect {
    Rect::new(542., 16. + crate::viewport::bounds().y, 206., 42.)
}
const HOST: Rect = Rect::new(326., 404., 300., 56.);
const JOIN: Rect = Rect::new(653., 404., 300., 56.);
const EXIT: Rect = Rect::new(768., 510., 185., 44.);
const BACK: Rect = Rect::new(326., 510., 185., 44.);
impl Lan {
    pub fn guests(&self) -> usize {
        self.room.as_ref().map_or(0, Room::guests)
    }
    pub fn active(&self) -> bool {
        self.room.is_some() || self.guest.is_some()
    }
    pub fn visiting(&self) -> bool {
        self.guest.is_some()
    }
    pub fn say(&mut self, g: &mut Game, text: String) {
        if let Some(client) = &mut self.guest {
            client.chat = Some(text);
        } else if let Some(room) = &mut self.room {
            room.broadcast(g, &g.data.name.clone(), &text);
        } else {
            g.feed.push(Some(&g.data.name), &text);
        }
    }
    pub fn pin(&mut self, pin: crate::feed::Pin) {
        if let Some(client) = &mut self.guest {
            client.pin = Some(pin);
        }
    }
    pub fn begin(&mut self, g: &mut Game) {
        if let Some(r) = &mut self.room {
            r.begin(g);
        }
    }
    pub fn leave(&mut self, g: &mut Game, inv: &mut Inventory) {
        self.room = None;
        if let Some(guest) = self.guest.take() {
            *g = *guest.backup;
            g.dirty = true;
            *inv = Inventory::default();
        }
        g.data.online.clear();
        for h in &mut g.data.others {
            h.present = false;
        }
        self.open = false;
    }
    // 这里只处理已开放的房间、加入审批和断开。开房表单统一由 profiles 绘制。
    pub fn menu(&mut self, g: &mut Game, inv: &mut Inventory, c: &Controls) {
        let hit = |r: Rect| c.pressed && r.contains(c.pointer);
        if hit(EXIT) && self.active() {
            self.leave(g, inv);
            return;
        }
        if c.back || hit(BACK) || c.right {
            if self.guest.as_ref().is_some_and(|a| a.wait.is_some()) {
                self.leave(g, inv);
            }
            self.open = false;
            return;
        }
        if let Some(r) = &mut self.room {
            if r.request().is_some() && (hit(HOST) || hit(JOIN)) {
                r.decide(&mut g.data, hit(HOST));
            }
        }
    }
    // 首页和游戏内入口共用同一套握手与退出恢复流程。
    pub fn host(&mut self, password: &str, limit: usize) -> Result<(), String> {
        if !room::password_ok(password) {
            return Err("密码需 6–32 位 / Password: 6–32 characters".into());
        }
        let mut r = Room::bind(([0, 0, 0, 0], PORT).into(), password)
            .map_err(|_| "端口不可用 / Port busy")?;
        r.limit = limit.clamp(2, room::CAPACITY);
        self.host_ip = local_address();
        self.room = Some(r);
        Ok(())
    }
    pub fn copy_address(&self, g: &mut Game, cue: Cue) {
        use macroquad::miniquad::window::{clipboard_get, clipboard_set};
        let (zh, en) = match self.host_ip {
            Some(ip) => {
                let address = format!("{ip}:{PORT}");
                clipboard_set(&address);
                if clipboard_get().as_deref() == Some(address.as_str()) {
                    ("地址已复制到剪贴板", "Address copied to clipboard")
                } else {
                    ("复制失败，请查看房间地址", "Copy failed. Check the room address")
                }
            }
            None => ("未获取到本机局域网地址", "LAN address unavailable"),
        };
        g.say(if g.data.en { en } else { zh }, cue);
    }
    pub fn join(
        &mut self,
        g: &mut Game,
        addr: &str,
        password: String,
        profile: &crate::profiles::Profile,
    ) -> Result<(), String> {
        if !room::password_ok(&password) {
            return Err("密码需 6–32 位 / Password: 6–32 characters".into());
        }
        let ip = addr
            .trim()
            .strip_suffix(&format!(":{PORT}"))
            .unwrap_or(addr.trim())
            .parse::<Ipv4Addr>()
            .map_err(|_| "请输入房主局域网 IPv4 / Enter host IPv4")?;
        if !room::local(ip) {
            return Err("仅限局域网 / LAN only".into());
        }
        let connect = || -> io::Result<Wire> {
            let w = Wire::new(TcpStream::connect_timeout(
                &(ip, PORT).into(),
                Duration::from_millis(1200),
            )?)?;

            Ok(w)
        };
        let wire = connect().map_err(|_| "连接失败，请检查地址和房间 / Cannot connect")?;
        let mut backup = Box::new(Game::default());
        std::mem::swap(&mut *backup, g);
        let hello = Hello {
            proof: [0; 32],
            version: wire::VERSION,
            name: profile.name.clone(),
            character: profile.character,
            profile: profile.id,
        };
        self.guest = Some(Guest {
            limit: room::CAPACITY,
            handshake: Some((hello, password)),
            wire,
            backup,
            members: vec![],
            seat: 0,
            wait: Some(Instant::now()),
            send_in: 0.,
            last: Default::default(),
            chat: None,
            pin: None,
        });
        self.open = true;
        Ok(())
    }
    pub fn step(
        &mut self,
        g: &mut Game,
        inv: &mut Inventory,
        controls: Option<Controls>,
        dt: f32,
        host_played: bool,
    ) {
        if let Some(r) = &mut self.room {
            if !host_played {
                let open = g.mode.is_some();
                g.update(&Controls::default(), dt);
                if open && g.mode.is_none() {
                    *inv = Inventory::default();
                }
            }
            r.step(g, dt);
        }
        if let Some(client) = &mut self.guest {
            let waiting = client.wait.is_some();
            if !waiting {
                client.backup.data.settings = g.data.settings;
                client.backup.data.mute = g.data.mute;
                client.backup.data.en = g.data.en;
            }
            if client.step(g, inv, controls, dt).is_err() {
                self.leave(g, inv);
                g.say(
                    if g.data.en {
                        "Wrong password, disconnected or refused"
                    } else {
                        "密码错误、未获准加入或断线，已返回本岛"
                    },
                    Cue::Fail,
                );
            } else if waiting && client.wait.is_none() {
                self.open = false;
            }
        }
    }
    fn players(&self) -> (&[Member], usize) {
        if let Some(r) = &self.room {
            (&r.members, 0)
        } else if let Some(c) = &self.guest {
            (&c.members, c.seat)
        } else {
            (&[], 0)
        }
    }
    pub fn party(&self, g: &Game, u: &Ui, people: &Texture2D) {
        let (players, me) = self.players();
        for (i, a) in players.iter().enumerate() {
            if i == me {
                continue;
            }
            let q = g.origin() + a.pos;
            let sailing = crate::render::aboard(&g.data, a.pos, a.weapon);
            if sailing {
                crate::render::raft(q, 1.);
            }
            draw_ellipse(q.x, q.y, 20., 6., 0., Color::new(0., 0., 0., 0.22));
            crate::game::tide::draw(a.tide_phase, q);
            crate::render::pose::Pose {
                character: a.character,
                face: a.face,
                moving: a.moving && !sailing,
                weapon: crate::render::visible_hand(a.weapon, sailing),
            }
            .draw(people, u.icons, q, get_time() as f32, WHITE, (&g.data, i));
            u.boxy(Rect::new(q.x - 70., q.y - 108., 140., 26.), INK);
            u.text(&a.name, q - vec2(0., 95.), 16, MINT, 126.);
            draw_rectangle(q.x - 51., q.y - 82., a.hp, 4., GREEN);
        }
    }
    pub fn pending(&self) -> bool {
        self.room.as_ref().is_some_and(|r| r.request().is_some())
    }
    pub fn badge(&self, u: &Ui) {
        if self.room.as_ref().is_some_and(|r| r.request().is_some()) {
            u.button(
                tab(),
                u.tr("联机 · 有人申请加入", "LAN · Join request"),
                true,
            );
        }
    }
    pub fn draw(&self, u: &Ui, world_title: &str) {
        crate::viewport::veil(Color::new(0., 0., 0., 0.56));
        u.boxy(Rect::new(262., 112., 756., 485.), INK);
        let (players, _) = self.players();
        u.text(
            &format!(
                "{}    {} / {}",
                if world_title.is_empty() {
                    u.tr("局域网航行", "LAN co-op")
                } else {
                    world_title
                },
                players.len().max(1),
                self.room.as_ref().map_or_else(
                    || self.guest.as_ref().map_or(room::CAPACITY, |g| g.limit),
                    |r| r.limit
                )
            ),
            vec2(640., 163.),
            30,
            GOLD,
            680.,
        );
        u.button(BACK, u.tr("返回", "Back"), false);
        if self.active() {
            u.button(EXIT, u.tr("结束联机", "Disconnect"), false);
            let names = players.iter().map(|a| a.name.as_str()).collect::<Vec<_>>();
            for (i, row) in names.chunks(4).enumerate() {
                u.text(
                    &row.join("    ·    "),
                    vec2(640., 227. + i as f32 * 35.),
                    20,
                    MINT,
                    680.,
                );
            }
            if let Some(r) = &self.room {
                if let Some(s) = r.request() {
                    u.text(
                        &format!("{}   {}", u.tr("申请加入", "Join request"), s),
                        vec2(640., 342.),
                        20,
                        PAPER,
                        684.,
                    );
                    u.button(HOST, u.tr("允许加入", "Accept"), true);
                    u.button(JOIN, u.tr("拒绝", "Decline"), false);
                } else {
                    u.text(
                        u.tr(
                            "房间已开放 · 请把本机局域网 IPv4 告诉队友",
                            "Room open · Share your LAN IPv4 with your party",
                        ),
                        vec2(640., 346.),
                        21,
                        GOLD,
                        686.,
                    );
                    let address = self.host_ip.map_or_else(
                        || {
                            u.tr(
                                "请在本机网络设置中查看 IPv4 · TCP 38645",
                                "Check IPv4 in your network settings · TCP 38645",
                            )
                            .to_owned()
                        },
                        |ip| format!("{}  {ip}:{PORT}", u.tr("局域网地址", "LAN address")),
                    );
                    u.text(&address, vec2(640., 400.), 18, PAPER, 680.);
                }
            } else {
                u.text(
                    if self.guest.as_ref().is_some_and(|c| c.wait.is_some()) {
                        u.tr("等待房主确认…", "Waiting for approval…")
                    } else {
                        u.tr(
                            "已连接 · 角色进度保存在房主岛屿",
                            "Connected · progress saved on host",
                        )
                    },
                    vec2(640., 350.),
                    21,
                    GOLD,
                    680.,
                );
            }
        }
    }
}
impl Guest {
    fn step(
        &mut self,
        g: &mut Game,
        inv: &mut Inventory,
        controls: Option<Controls>,
        dt: f32,
    ) -> io::Result<()> {
        if self.wait.is_some_and(|t| t.elapsed().as_secs() > 28) {
            return Err(io::ErrorKind::TimedOut.into());
        }
        if let Some((h, key)) = &mut self.handshake {
            let Some(challenge) = self.wire.receive::<[u8; 32]>(512)? else {
                return Ok(());
            };
            h.sign(key, &challenge);
            self.wire.send(h)?;
            self.handshake = None;
            return Ok(());
        }
        if self.wait.is_none() {
            let c = controls.unwrap_or_default();
            self.send_in -= dt;
            if self.send_in <= 0.
                || self.chat.is_some()
                || self.pin.is_some()
                || c.teleport.is_some()
                || c.waystone_name.is_some()
                || c.pressed
                || c.right
                || c.back
                || c.hot.is_some()
                || c.bag
                || c.pack
                || c.action
                || c.eat
                || c.tide
                || c.pulse
                || c.wheel != 0.
                || c.held != self.last.held
                || c.right_held != self.last.right_held
                || c.axis != self.last.axis
                || c.normal != self.last.normal
                || c.auto_aim != self.last.auto_aim
                || c.heavy != self.last.heavy
                || c.shift != self.last.shift
            {
                self.wire.send(&Input {
                    keys: c,
                    mode: g.mode,
                    paused: controls.is_none(),
                    chat: self.chat.take(),
                    pin: self.pin.take(),
                })?;
                self.last = c;
                self.send_in = 0.04;
            }
        }
        for _ in 0..3 {
            let Some((mut next, mut bag, players, seat)) =
                self.wire.receive::<Snapshot>(wire::MAX_FRAME)?
            else {
                break;
            };
            if !crate::save::valid(&next.data)
                || players.len() > room::CAPACITY
                || seat >= players.len()
                || players.iter().any(|p| p.character >= 4 || p.face >= 4)
            {
                return Err(io::ErrorKind::InvalidData.into());
            }
            next.dirty = self.wait.is_some()
                || g.dirty
                || next.data.world.patches != g.data.world.patches
                || next.data.world.inlets != g.data.world.inlets
                || next.data.world.digs != g.data.world.digs
                || next.data.world.blocks_from != g.data.world.blocks_from
                || next.data.world.fill_materials != g.data.world.fill_materials
                || next.data.world.settling != g.data.world.settling;
            next.data.settings = self.backup.data.settings;
            next.data.en = self.backup.data.en;
            next.data.mute = self.backup.data.mute;

            self.wait = None;
            self.limit = players[0].limit;
            self.members = players;
            self.seat = seat;
            // seat 不写入存档，访客从快照外层恢复，以辨认本人的出手动画。
            next.data.seat = seat;
            if next.mode == g.mode
                && ((next.mode == Some(crate::inventory::Mode::Bag) && next.data.rules.creative())
                    || (next.mode == Some(crate::inventory::Mode::Bench)
                        && !next.data.rules.creative()))
            {
                bag.keep_catalog(inv);
            }
            if matches!(next.mode, Some(crate::inventory::Mode::Waystone(_))) && next.mode == g.mode
            {
                bag.stone_editor = std::mem::take(&mut inv.stone_editor);
            }
            *g = next;
            *inv = bag;
        }
        Ok(())
    }
}

#[test]
fn guest_handshake_precedes_approval() {
    let key = "harbor-27";
    let mut room = Room::bind(([127, 0, 0, 1], 0).into(), key).unwrap();
    let mut host = Game::default();
    host.data.name = "Host".into();
    host.data.id = 184;
    let mut game = Game::default();
    let mut inv = Inventory::default();
    let mut client = Guest {
        limit: room::CAPACITY,
        wire: Wire::new(TcpStream::connect(room.address()).unwrap()).unwrap(),
        backup: Box::default(),
        members: vec![],
        seat: 0,
        wait: Some(Instant::now()),
        send_in: 0.,
        last: Default::default(),
        chat: None,
        pin: None,
        handshake: Some((
            Hello {
                profile: 0,
                version: wire::VERSION,
                proof: [0; 32],
                name: "Rin".into(),
                character: 1,
            },
            key.into(),
        )),
    };
    for _ in 0..100 {
        room.begin(&mut host);
        client.step(&mut game, &mut inv, None, 0.05).unwrap();
        if room.request().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(client.wait.is_some() && room.request().is_some() && host.data.others.is_empty());
    room.decide(&mut host.data, true);
    for _ in 0..100 {
        room.begin(&mut host);
        room.step(&mut host, 0.05);
        client.step(&mut game, &mut inv, None, 0.05).unwrap();
        if client.wait.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(client.wait.is_none());
    assert_eq!(game.data.id, 184);
    assert_eq!(client.seat, 1);
    assert_eq!(game.data.seat, client.seat);
}
