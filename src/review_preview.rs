//! --review-preview 在内存中布置对照场景。复用正式图集、设置、世界和 HUD，避免读写玩家存档。
use crate::{
    craft::Site,
    game::Game,
    hud, items,
    panels::{Page, Panels},
    render::Art,
    terrain::Sea,
    ui::{GOLD, PAPER, Ui},
    viewport::View,
};
use macroquad::prelude::*;

fn board(u: &Ui, plants: &Texture2D) {
    clear_background(Color::from_hex(0x102333));
    let names = [
        "小麦",
        "水稻",
        "土豆",
        "胡萝卜",
        "玉米",
        "番茄",
        "西瓜",
        "南瓜",
    ];
    for (i, name) in names.into_iter().enumerate() {
        let x = 110. + i as f32 * 151.;
        let c = if i < 5 { PAPER } else { GOLD };
        u.boxy(
            Rect::new(x - 68., 34., 136., 650.),
            if i < 5 { 0x193748 } else { 0x204849 },
        );
        u.text(name, vec2(x, 71.), 25, c, 129.);
        for j in 0..3 {
            draw_texture_ex(
                plants,
                x - 60.,
                100. + j as f32 * 126.,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(((i * 3 + j) * 96) as f32, 0., 96., 96.)),
                    dest_size: Some(Vec2::splat(120.)),
                    ..Default::default()
                },
            );
        }
        let item = [4, 67, 68, 69, 70, 425, 426, 427][i];
        u.icon(item, vec2(x, 521.), 75.);
        u.text(items::name(item, false), vec2(x, 573.), 17, c, 125.);
        if i >= 5 {
            u.icon(item - 3, vec2(x, 617.), 52.);
            u.text(items::name(item - 3, false), vec2(x, 659.), 16, PAPER, 126.);
        } else {
            u.text("收成可播种", vec2(x, 632.), 16, PAPER, 130.);
        }
    }
}

fn tools(u: &Ui) {
    clear_background(Color::from_hex(0x102333));
    for (line, ids) in [
        [0, 1, 2, 4, 5, 6, 7, 8],
        [30, 31, 32, 33, 34, 35, 36, 37],
        [362, 364, 384, 386, 392, 393, 398, 414],
        [52, 53, 54, 55, 410, 411, 414, 419],
    ]
    .into_iter()
    .enumerate()
    {
        for (col, id) in ids.into_iter().enumerate() {
            let p = vec2(108. + 152. * col as f32, 91. + 172. * line as f32);
            u.boxy(Rect::new(p.x - 71., p.y - 70., 142., 160.), 0x193748);
            u.icon(id, p, 108.);
            u.text(items::name(id, false), p + vec2(0., 67.), 18, PAPER, 130.);
        }
    }
}
pub async fn run() {
    let mut g = Game::default();
    let d = &mut g.data;
    d.time = 60.;
    d.player = vec2(0., 40.);
    d.name = "风穗".into();
    d.world.nodes.retain(|n| n.p.length() > 255.);
    for (i, id) in [4, 13, 14, 15, 16, 19, 20, 21].into_iter().enumerate() {
        for j in 0..3 {
            let p = vec2((i as f32 - 4.) * 40., -120. + 40. * j as f32);
            d.world.farmland.push(p);
            let mut s = Site {
                id,
                p,
                since: 0.,
                vertical: false,
                chest: vec![],
            };
            s.since = d.time - s.remaining(0.).unwrap() * j as f32 * 0.55;
            d.world.built.push(s);
        }
    }
    for (i, id) in [384, 422, 423, 424, 425, 426, 427, 4]
        .into_iter()
        .enumerate()
    {
        d.bag[56 + i] = items::Stack {
            id,
            n: 1,
            ..Default::default()
        };
    }
    let art = Art::new();
    let plants = Texture2D::from_file_with_format(include_bytes!("../assets/crops.png"), None);
    plants.set_filter(FilterMode::Nearest);
    let sea = Sea::bake(&g.data.world);
    let u = Ui {
        font: &art.font,
        icons: &art.icons,
        en: false,
        cursor: Vec2::splat(-500.),
    };
    if std::env::args().any(|arg| arg == "--ui-bench") {
        use crate::inventory::{Inventory, Mode};
        let mut panels = Panels::default();
        let inv = Inventory::default();
        let mut atlas = crate::maps::Maps::default();
        let mut log = String::new();
        next_frame().await;
        for name in [
            "bag", "bench", "forge", "combat", "items", "builds", "ruins", "loot", "routes",
            "market", "map", "overview", "mini",
        ] {
            let mut samples = Vec::new();
            for _ in 0..16 {
                View::new().interface(1).activate();
                clear_background(BLACK);
                let t = std::time::Instant::now();
                match name {
                    "map" => {
                        atlas.open(&g.data);
                        atlas.draw(&g.data, &u, &art)
                    }
                    "overview" => crate::maps::Maps::default().draw(&g.data, &u, &art),
                    "mini" => atlas.mini(&g.data, &u, &art),
                    "bag" => inv.draw(&g.data, Mode::Bag, &u),
                    "bench" => inv.draw(&g.data, Mode::Bench, &u),
                    "forge" => inv.draw(&g.data, Mode::Furnace(0), &u),
                    _ => {
                        panels.book.tab = match name {
                            "combat" => 5,
                            "items" => 7,
                            "builds" => 8,
                            "ruins" => 9,
                            "loot" => 10,
                            "routes" => 11,
                            _ => 12,
                        };
                        panels.draw(Page::Help, &g.data, &[], &u)
                    }
                }
                samples.push(t.elapsed().as_micros());
                next_frame().await;
            }
            let first = samples.remove(0);
            samples.sort();
            log.push_str(&format!("{name}: first {first} median {} us\n", samples[7]));
        }
        std::fs::write("ui-bench.txt", log).unwrap();
        return;
    }
    if std::env::args().any(|arg| arg == "--combat-guide") {
        let mut panels = Panels::default();
        panels.book.tab = 5;
        next_frame().await;
        for page in 0..=8 {
            let world = View::new();
            world.activate();
            let _ = art.paint(&g, &sea, false, 1., &u);
            world.interface(1).activate();
            if page > 0 {
                panels.update(
                    Page::Help,
                    &mut g.data,
                    &[],
                    &crate::input::Controls {
                        pressed: true,
                        pointer: if page == 1 {
                            vec2(450., 240.)
                        } else {
                            vec2(1010., 625.)
                        },
                        ..Default::default()
                    },
                );
            }
            // Warm the glyph atlas before capturing each chapter.
            panels.draw(Page::Help, &g.data, &[], &u);
            next_frame().await;
            world.activate();
            let _ = art.paint(&g, &sea, false, 1., &u);
            world.interface(1).activate();
            panels.draw(Page::Help, &g.data, &[], &u);
            get_screen_data().export_png(&format!("combat-guide-{page}.png"));
            next_frame().await;
        }
        return;
    }
    if let Some(which) = std::env::args()
        .skip_while(|a| a != "--sheet-detail")
        .nth(1)
    {
        use crate::inventory::{Inventory, Mode};
        let mut inv = Inventory::default();
        let stack = |id: usize, grade: u8, mods: [u8; 3]| items::Stack {
            id,
            n: 1,
            roll: crate::gear::Roll { grade, mods },
            ..Default::default()
        };
        g.data.bag[56] = stack(238, 4, [10, 61, 70]);
        g.data.gear = vec![
            stack(275, 4, [20, 61, 71]),
            stack(251, 4, [14, 31, 71]),
            stack(50, 4, [24, 72, 0]),
            stack(47, 3, [16, 41, 0]),
            stack(29, 4, [25, 58, 0]),
            stack(28, 4, [35, 60, 0]),
            stack(27, 4, [7, 73, 0]),
        ];
        g.data.name = "测试快照".into();
        g.data.en = which == "en";
        inv.open_details();
        for _ in 0..2 {
            View::new().interface(1).activate();
            next_frame().await;
        }
        let _ = art.paint(&g, &sea, false, 1., &u);
        View::new().interface(1).activate();
        inv.draw(
            &g.data,
            Mode::Bag,
            &Ui {
                cursor: vec2(310., 187.),
                ..u
            },
        );
        next_frame().await;
        View::new().interface(1).activate();
        inv.draw(
            &g.data,
            Mode::Bag,
            &Ui {
                cursor: vec2(310., 187.),
                ..u
            },
        );
        get_screen_data().export_png(&format!("sheet-details-{which}.png"));
        return;
    }
    for frame in 0..15 {
        let world = View::new();
        world.activate();
        if frame == 0 {
            next_frame().await;
            continue;
        }
        let path = if frame < 7 {
            let level = (frame - 1) % 3;
            g.data.settings.ui_scale = level;
            let _ = art.paint(&g, &sea, false, 1., &u);
            world.interface(level).activate();
            if frame <= 3 {
                hud::draw(&g, &u, u.cursor);
                format!("hud-{level}")
            } else {
                Panels::default().draw(Page::Settings, &g.data, &[], &u);
                format!("scale-{level}")
            }
        } else if frame == 7 {
            board(&u, &plants);
            "crops".into()
        } else if frame == 8 {
            tools(&u);
            "equipment".into()
        } else if frame == 12 {
            crate::season_preview::scene(&mut g, 228);
            let wide = world.world(2);
            let ui = wide.interface(1);
            wide.activate();
            let sea = Sea::bake(&g.data.world);
            let _ = art.paint(&g, &sea, false, 1., &u);
            ui.activate();
            hud::draw(&g, &u, u.cursor);
            "battle-wide".into()
        } else if frame >= 13 {
            // 固定参照组使用原版树、普通石与铁矿。采石样本只存在内存，不写入出生岛。
            g = Game::default();
            let d = &mut g.data;
            d.player = vec2(0., 0.);
            d.time = 22.;
            d.world.nodes.clear();
            let sample = [
                (1, -272., -42.),
                (1, -12., -45.),
                (3, -300., 74.),
                (12, -228., 80.),
                (339, -152., 79.),
                (340, -78., 85.),
                (341, 0., 75.),
                (342, 78., 84.),
                (343, 158., 80.),
                (344, 238., 78.),
                (345, 312., 74.),
            ];
            for (kind, x, y) in sample {
                d.world.nodes.push(crate::world::Node {
                    kind,
                    p: vec2(x, y),
                    cooldown: 0.,
                });
            }
            crate::industry::rubber_preview(&mut d.world, d.time);
            let sea = Sea::bake(&d.world);
            set_camera(&crate::viewport::camera(Rect::new(240., 116., 800., 450.)));
            let _ = art.paint(&g, &sea, false, 1., &u);
            world.activate();
            for (i, id) in [1, 12, 339, 340, 341, 342, 343, 344, 345]
                .into_iter()
                .enumerate()
            {
                let x = 96. + 136. * i as f32;
                u.boxy(Rect::new(x - 64., 561., 128., 132.), 0x173342);
                u.icon(id, vec2(x, 608.), 88.);
                u.text(items::name(id, false), vec2(x, 670.), 18, PAPER, 119.);
            }
            if frame == 13 {
                next_frame().await;
                continue;
            }
            "stone-grove".into()
        } else {
            let level = frame - 9;
            g.data.settings.view_range = level;
            g.data.settings.ui_scale = 1;
            let wide = world.world(level);
            wide.activate();
            let _ = art.paint(&g, &sea, false, 1., &u);
            wide.interface(1).activate();
            hud::draw(&g, &u, u.cursor);
            format!("view-{level}")
        };
        get_screen_data().export_png(&format!("{path}.png"));
        next_frame().await;
    }
    // 同一段东岸：上方栈桥连到宽码头，下方为连续木桥，角色在两者之间乘筏。
    let mut harbor = Game::default();
    let d = &mut harbor.data;
    d.world = crate::world::World::seeded(73);
    d.time = 52.;
    d.player = vec2(600., 0.);
    d.rules = crate::rules::Mode::Survival;
    items::add(&mut d.bag, crate::game::placement::RAFT, 1);
    let mut tile = |id, x, y| {
        d.world.built.push(Site {
            p: vec2(x, y),
            id,
            since: 0.,
            vertical: false,
            chest: vec![],
        })
    };
    for x in [420., 500., 580.] {
        tile(3, x, -100.);
    }
    for x in [660., 740., 820.] {
        tile(2, x, -100.);
        tile(2, x, -180.);
    }
    for x in [340., 420., 500., 580., 660., 740., 820., 900.] {
        tile(3, x, 100.);
    }
    let water = Sea::bake(&d.world);
    for frame in 0..2 {
        View::new().activate();
        set_camera(&crate::viewport::camera(Rect::new(208., 82., 864., 486.)));
        let _ = art.paint(&harbor, &water, false, 1., &u);
        if frame == 1 {
            get_screen_data().export_png("harbor.png");
        }
        next_frame().await;
    }
    // 围栏、墙与门按实机尺寸混排，检查纵向遮挡和开门缺口。
    let mut yard = Game::default();
    let d = &mut yard.data;
    d.world = crate::world::World::seeded(73);
    d.world.nodes.clear();
    d.time = 52.;
    d.player = Vec2::ZERO;
    let mut add = |id, x, y, vertical, open| {
        d.world.built.push(Site {
            p: vec2(x, y),
            id,
            vertical,
            since: if open { -1. } else { 0. },
            chest: vec![],
        })
    };
    // 左侧由横段拐弯，右侧由纵段拐弯，覆盖四种朝向与两种建造顺序。
    for j in -5i32..=4 {
        let x = j as f32 * 40.;
        add(if j == 0 { 261 } else { 5 }, x, 120., false, false);
        add(if j == 0 { 262 } else { 259 }, x, -120., false, j == 0);
    }
    for j in -2i32..=2 {
        let y = j as f32 * 40.;
        add(if j == 0 { 261 } else { 5 }, -200., y, true, false);
        add(if j == 0 { 263 } else { 259 }, 200., y, true, j == 0);
    }
    for y in [-120., 120.] {
        add(259, 200., y, true, false);
    }
    let sea = Sea::bake(&d.world);
    for frame in 0..2 {
        View::new().activate();
        set_camera(&crate::viewport::camera(Rect::new(320., 160., 640., 360.)));
        let _ = art.paint(&yard, &sea, false, 1., &u);
        if frame == 1 {
            get_screen_data().export_png("barriers.png");
        }
        next_frame().await;
    }
    // 同一世界中定位真实资源点，逐个验证地表、鼠标命中和悬停物品。
    let mut g = Game::default();
    g.data.world = crate::world::World::seeded(73);
    g.data.time = 22.;
    let sea = Sea::bake(&g.data.world);
    for (kind, name) in [(3, "cedar-rock"), (331, "ice-deposit")] {
        let w = &g.data.world;
        let p = w
            .nodes
            .iter()
            .find(|n| {
                n.kind == kind
                    && w.region(n.p).is_some_and(|s| match kind {
                        3 => s.biome == crate::biome::Biome::Cedar,
                        _ => s.special() == 3,
                    })
            })
            .unwrap()
            .p;
        let center = w.region(p).unwrap().p;
        g.data.player = p + (center - p).normalize_or_zero() * 94.;
        let cursor = g.origin() + p - vec2(0., 28.);
        let probe = Ui { cursor, ..u };
        assert_eq!(
            g.data.world.nodes[g.target(p - vec2(0., 28.)).unwrap()].kind,
            kind
        );
        for frame in 0..2 {
            let world = View::new();
            world.activate();
            set_camera(&crate::viewport::camera(Rect::new(320., 172., 640., 360.)));
            let _ = art.paint(&g, &sea, false, 1., &probe);
            if frame == 1 {
                get_screen_data().export_png(&format!("{name}.png"));
            }
            next_frame().await;
        }
    }

    // 使用临时角色和模拟岛屿，预览不触碰真实角色册及房间密码。
    let mut f = crate::profiles::Front::demo();
    let title = crate::title::Title::default();
    let entries: Vec<_> = (1..=5)
        .map(|i| crate::save::Entry {
            id: i,
            name: ["新的世界", "日落湾", "风铃群岛", "松林港", "珊瑚海"][i as usize - 1].into(),
            rules: g.data.rules,
            seed: 73 + i,
            spirit: false,
            character: i as usize % 4,
            time: 320.,
        })
        .collect();
    let inv = crate::inventory::Inventory::default();
    let mut panels = Panels::default();
    panels.selected = Some(1);
    g.data.bag[56] = items::Stack {
        id: items::CANTEEN,
        n: 1,
        reforges: 3,
        ..Default::default()
    };
    let mut inv = inv;
    for (i, id) in [(0, 12), (1, 11), (2, 10)] {
        g.data.bag[i] = items::Stack {
            id,
            n: 8,
            ..Default::default()
        };
        inv.update(
            &mut g.data,
            crate::inventory::Mode::Furnace(0),
            &crate::input::Controls {
                pointer: vec2(224. + i as f32 * 58., 161.),
                right: true,
                shift: true,
                ..Default::default()
            },
        );
        assert_eq!(g.data.bag[i].n, 0);
    }
    crate::inventory::smelt::tick(&mut g.data);
    g.data.time += 11.;
    crate::inventory::smelt::tick(&mut g.data);
    for name in [
        "front",
        "world-setup",
        "world-setup-en",
        "saves-en",
        "game-menu",
        "open-lan",
        "profiles",
        "save-character",
        "multiplayer",
        "furnace",
        "canteen",
    ] {
        for frame in 0..2 {
            View::new().activate();
            clear_background(Color::from_hex(0x103745));
            if matches!(name, "game-menu" | "open-lan" | "furnace" | "canteen") {
                let _ = art.paint(&g, &sea, false, 1., &u);
            } else {
                title.paint(&u, 1., true, name != "front");
            }
            match name {
                "world-setup-en" => {
                    let en = Ui { en: true, ..u };
                    let mut hub = crate::pause::Pause::default();
                    hub.setup(true);
                    g.data.en = true;
                    hub.draw(&g.data, &en, false);
                    g.data.en = false;
                }
                "saves-en" => {
                    let en = Ui { en: true, ..u };
                    let mut list = entries.clone();
                    list[0].name = "New World".into();
                    panels.draw(Page::Saves, &g.data, &list, &en);
                    f.strip(&en, &art.people);
                }
                "world-setup" => {
                    let mut hub = crate::pause::Pause::default();
                    hub.setup(false);
                    hub.seed = "2380007".into();
                    hub.draw(&g.data, &u, false);
                }
                "game-menu" => {
                    g.data.title = "日落湾".into();
                    g.data.name = "小满".into();
                    g.data.character = 2;
                    g.data.profile = 3;
                    let mut hub = crate::pause::Pause::default();
                    hub.screen = crate::pause::Screen::Menu;
                    hub.draw(&g.data, &u, false);
                }
                "open-lan" => {
                    f.online_here(&g.data);
                    f.draw_network(&entries, &u, &art.people);
                }
                "profiles" => {
                    f.show(crate::profiles::Page::Manage);
                    f.draw(&u, &art.people, &g.data);
                }
                "save-character" => {
                    panels.draw(Page::Saves, &g.data, &entries, &u);
                    f.strip(&u, &art.people);
                }
                "multiplayer" => {
                    f.online(&entries);
                    f.draw_network(&entries, &u, &art.people);
                }
                "furnace" => inv.draw(&g.data, crate::inventory::Mode::Furnace(0), &u),
                "canteen" => {
                    hud::draw(&g, &u, u.cursor);
                }
                _ => (),
            }
            if frame == 1 {
                get_screen_data().export_png(&format!("{name}.png"));
            }
            next_frame().await;
        }
    }
}
