//! `--industry-preview`：独立内存岛，复用正式世界、设备调度和面板，不触碰存档。
use crate::{
    craft::Site,
    game::Game,
    hud,
    industry::{self, Unit, catalog::*},
    inventory::{Inventory, Mode},
    items::Stack,
    render::Art,
    terrain::Sea,
    ui::Ui,
    viewport,
    world::Node,
};
use macroquad::prelude::*;

// 选在主岛与第一圈外岛之间，避开泉眼。基点取 80 的倍数，保持大小格心不变。
const BASE: Vec2 = vec2(0., -800.);
fn stack(id: usize, n: u32) -> Stack {
    Stack {
        id,
        n,
        ..Default::default()
    }
}
fn unit(id: usize, x: i32, y: i32) -> Unit {
    let mut m = Unit::new(id, BASE + vec2(x as f32, y as f32));
    if id != FARM {
        m.oil = 378.;
    }
    if matches!(id,MINER..=SMELTER|STORAGE..=PROCESSOR) {
        m.lube = stack(LUBE, 100);
    }
    m
}

fn island() -> Game {
    let mut g = Game::default();
    let d = &mut g.data;
    d.name = "潮港工坊".into();
    d.time = 62.;
    d.player = BASE + vec2(20., 0.);
    d.world.blocks_from = Some(d.world.patches.len());
    for y in -3..=2 {
        for x in -6..=6 {
            if (x == -6 || x == 6) && (y == -3 || y == 2) {
                continue;
            }
            d.world
                .patches
                .push(BASE + vec2((20 + 80 * x) as f32, (20 + 80 * y) as f32));
        }
    }
    for (i, id) in [
        18, 19, ALLOY, BEARING, SHAFT, GEAR, DRILL, BLADE, BARREL, OIL, FUEL, LUBE, ASPHALT, LATEX,
        CHARCOAL, RUBBER, MINER, PUMP, SMELTER, STILL, ASSEMBLER, LOGGER, FARM, PROCESSOR,
    ]
    .into_iter()
    .enumerate()
    {
        d.bag[i] = stack(id, if i < 16 { 12 + i as u32 } else { 2 });
    }
    for (i, id) in [LUBE, ROAD, BELT, CABLE, PIPE, GENERATOR, CONTAINER, STORAGE]
        .into_iter()
        .enumerate()
    {
        d.bag[56 + i] = stack(id, if i < 5 { 24 } else { 3 });
    }
    g
}

/// 上下两条母线分别给两排设备和西侧发电机接线，指示灯由实际调度点亮。
fn backbone(v: &mut Vec<Unit>) {
    let mut generator = unit(GENERATOR, -380, 20);
    generator.input[0] = stack(FUEL, 32);
    v.push(generator);
    for x in (-320..=320).step_by(40) {
        v.push(unit(CABLE, x, -80));
        v.push(unit(CABLE, x, 40));
        if x != -320 {
            v.push(unit(ROAD, x, 0));
        }
    }
    for y in [-40, 0] {
        v.push(unit(CABLE, -320, y));
    }
    for y in [-120, 80] {
        let mut port = unit(STORAGE, 320, y);
        port.direction = 2;
        port.amount = 12;
        port.interval = 25;
        port.progress = 2.4;
        v.push(port);
        let mut cargo = unit(CONTAINER, 380, if y < 0 { -140 } else { 100 });
        // 隔行留空，检查末列与末行的裁切及三位数堆叠标记。
        let stock = [
            10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, BEARING, GEAR, DRILL,
            BLADE, BARREL, OIL, FUEL, LUBE, ASPHALT, LATEX, CHARCOAL, RUBBER,
        ];
        for (i, slot) in cargo.input.iter_mut().enumerate() {
            if i < 60 || i % 20 < 11 || i == 199 {
                *slot = stack(stock[i % stock.len()], 100 - (i % 11) as u32 * 7);
            }
        }
        v.push(cargo);
    }
}

fn lane(v: &mut Vec<Unit>, kind: usize, y: i32, start: i32, end: i32, item: usize) {
    for (i, x) in (start..=end).step_by(40).enumerate() {
        let mut m = unit(kind, x, y);
        if i % 3 != 1 {
            m.output[0] = stack(item, 1);
        }
        v.push(m);
    }
}

fn workshop(g: &mut Game) {
    let w = &mut g.data.world;
    for (x, y) in [(-400., -120.), (-420., -170.), (-340., -210.)] {
        w.nodes.push(Node {
            p: BASE + vec2(x, y),
            kind: 12,
            cooldown: 0.,
        });
    }
    let v = &mut w.factory.units;
    backbone(v);
    let mut miner = unit(MINER, -300, -140);
    miner.progress = 6.;
    miner.output[0] = stack(12, 3);
    v.push(miner);
    lane(v, BELT, -120, -240, -120, 12);
    let mut smelter = unit(SMELTER, -60, -140);
    smelter.recipe = 1;
    smelter.progress = 3.;
    smelter.input[0] = stack(12, 5);
    smelter.output[0] = stack(19, 4);
    v.push(smelter);
    lane(v, BELT, -120, 0, 280, 19);
    let mut pump = unit(PUMP, -300, 100);
    pump.input[0] = stack(BARREL, 5);
    pump.output[0] = stack(OIL, 2);
    v.push(pump);
    lane(v, PIPE, 80, -240, -120, OIL);
    let mut still = unit(STILL, -60, 100);
    still.progress = 7.;
    still.input[0] = stack(OIL, 4);
    still.output[..4].copy_from_slice(&[
        stack(FUEL, 16),
        stack(LUBE, 8),
        stack(ASPHALT, 6),
        stack(BARREL, 2),
    ]);
    v.push(still);
    lane(v, PIPE, 80, 0, 280, FUEL);
    v.push(unit(LATHE, 420, 20));
    // 配方按产物查找，新增机床配方后仍能展示发电机。
    v.last_mut().unwrap().recipe = crate::items::recipes(4)
        .iter()
        .position(|r| r.out == GENERATOR)
        .unwrap_or(0);
    industry::tick(&mut g.data, 0.2);
}

fn farm(g: &mut Game) {
    let w = &mut g.data.world;
    w.nodes.retain(|n| n.p.distance(BASE) > 600.);
    let v = &mut w.factory.units;
    v.clear();
    backbone(v);
    for x in [-400., -320., -240., -160.] {
        for y in [-200., -120.] {
            if x == -400. && y == -200. {
                continue;
            }
            w.nodes.push(Node {
                p: BASE + vec2(x, y),
                kind: 1,
                cooldown: 0.,
            });
        }
    }
    let mut logger = unit(LOGGER, -60, -140);
    logger.input[0] = stack(8, 12);
    logger.progress = 1.8;
    logger.output[0] = stack(0, 14);
    v.push(logger);
    lane(v, BELT, -120, 0, 280, 0);
    for (recipe, x) in [-300, -220, -140, -60].into_iter().enumerate() {
        let mut m = unit(FARM, x, 100);
        for k in 0..4 {
            let crop = [4, 13, 14, 15, 16][(recipe + k) % 5];
            m.plants[k].crop = crop;
            m.output[k] = stack(if crop == 4 { 4 } else { crop + 54 }, 2);
        }
        v.push(m);
    }
    // 盘上方接电，下方贴一条向右的收成带。
    for x in (-320..=-40).step_by(40) {
        v.push(unit(BELT, x, 160));
    }
    lane(v, BELT, 80, 0, 280, 69);
    for (i, x) in (0..=320).step_by(40).enumerate() {
        for y in [120., 160.] {
            let p = BASE + vec2(x as f32, y);
            w.farmland.push(p);
            w.built.push(Site {
                id: [4, 13, 14, 15, 16][i % 5],
                p,
                since: 0.,
                vertical: false,
                chest: vec![],
            });
        }
    }
    industry::tick(&mut g.data, 0.2);
}

/// 每个镜头预热一帧，使用固定游戏时间。
pub async fn run() {
    let mut g = island();
    workshop(&mut g);
    let art = Art::new();
    let sea = Sea::bake(&g.data.world);
    let inv = Inventory::default();
    let mut chart = crate::maps::Maps::default();
    g.data.world.lights.extend([
        crate::lighting::Light {
            p: BASE + vec2(-160., -40.),
            id: 420,
        },
        crate::lighting::Light {
            p: BASE + vec2(205., 130.),
            id: 421,
        },
    ]);

    for (path, target, time) in [
        ("industry-line.png", None, 62.),
        ("industry-lights.png", None, 133.),
        ("industry-miner.png", Some(MINER), 62.),
        ("industry-gen.png", Some(GENERATOR), 62.),
        ("industry-container.png", Some(CONTAINER), 62.),
        ("industry-storage.png", Some(STORAGE), 62.),
        ("industry-lathe.png", Some(LATHE), 62.),
        ("industry-smelter.png", Some(SMELTER), 62.),
        ("industry-still.png", Some(STILL), 62.),
        ("industry-farm.png", None, 62.),
        ("industry-farm-night.png", None, 132.),
        ("industry-grow.png", None, 62.),
        ("bag15.png", None, 62.),
        ("chart15.png", None, 62.),
        ("editor15.png", None, 62.),
    ] {
        if path == "industry-farm.png" {
            farm(&mut g);
        }
        if path == "industry-grow.png" {
            for (n, m) in g
                .data
                .world
                .factory
                .units
                .iter_mut()
                .filter(|m| m.id == FARM)
                .enumerate()
            {
                for k in n..4 {
                    m.output[k] = Stack::default();
                    if n == 0 || k == 3 {
                        m.plants[k] = Default::default();
                    }
                }
            }
        }
        g.data.time = time;
        if path == "chart15.png" {
            g.data.rules = crate::rules::Mode::Creative;
            chart.open(&g.data);
            for (x, y, right) in [
                (1040., 280., false),
                (900., 70., false),
                (585., 204., true),
                (755., 420., false),
                (995., 70., false),
                (388., 493., true),
                (755., 420., false),
                (1039., 70., false),
                (340., 245., true),
                (755., 420., false),
                (950., 70., false),
                (510., 460., true),
                (755., 420., false),
            ] {
                chart.update(
                    &mut g.data,
                    &crate::input::Controls {
                        pointer: vec2(x, y),
                        pressed: !right,
                        right,
                        ..Default::default()
                    },
                    true,
                );
            }
            assert_eq!(g.data.pin_labels.len(), 4);
            g.data.pin_labels[3].rename("南岸 · 小屋");
        } else if path == "editor15.png" {
            chart.update(
                &mut g.data,
                &crate::input::Controls {
                    pointer: vec2(510., 460.),
                    pressed: true,
                    ..Default::default()
                },
                true,
            );
        }
        g.mode = target.map(|id| {
            let units = &g.data.world.factory.units;
            let i = units
                .iter()
                .position(|m| m.id == id)
                .expect("预览设施未布置");
            g.data.player = units[i].p + vec2(0., if units[i].p.y < BASE.y { 80. } else { -80. });
            Mode::Machine(i)
        });
        if g.mode.is_none() {
            g.data.player = BASE + vec2(20., 0.);
        }
        for frame in 0..2 {
            set_camera(&viewport::camera(viewport::bounds()));
            let u = Ui {
                font: &art.font,
                icons: &art.icons,
                cursor: vec2(-100., -100.),
                en: false,
            };
            let _ = art.paint(&g, &sea, false, 3.25, &u);
            if path == "bag15.png" {
                inv.draw(&g.data, Mode::Bag, &u);
            } else if matches!(path, "chart15.png" | "editor15.png") {
                chart.draw(&g.data, &u, &art);
            } else if let Some(mode) = g.mode {
                inv.draw(&g.data, mode, &u);
            } else {
                hud::draw(&g, &u, u.cursor);
            }
            if frame == 1 {
                get_screen_data().export_png(path);
            }
            next_frame().await;
        }
    }
    tools(&art, &g).await;
    caves(&art, &sea).await;
    // 固定近景检查 11 台设备及小型中转箱的相邻占地、指示灯和接地阴影。
    let mut g = island();
    g.data.time = 22.;
    g.data.player.y += 36.;
    for (i, id) in [
        LATHE, STILL, KILN, MINER, PUMP, LOGGER, GENERATOR, SMELTER, CONTAINER, ASSEMBLER,
        PROCESSOR, STORAGE,
    ]
    .into_iter()
    .enumerate()
    {
        let mut m = unit(id, (i % 6) as i32 * 80 - 180, if i < 6 { -60 } else { 100 });
        m.powered = true;
        m.fuel = 100.;
        g.data.world.factory.units.push(m);
    }
    let sea = Sea::bake(&g.data.world);
    for frame in 0..2 {
        set_camera(&viewport::camera(Rect::new(340., 199., 600., 337.5)));
        let u = Ui {
            font: &art.font,
            icons: &art.icons,
            cursor: Vec2::splat(-100.),
            en: false,
        };
        let _ = art.paint(&g, &sea, false, 3.25, &u);
        if frame == 1 {
            get_screen_data().export_png("machines.png");
        }
        next_frame().await;
    }
}
async fn caves(art: &Art, sea: &Sea) {
    use crate::{
        dungeon::{Cave, site},
        ruins,
    };
    for (kind, name) in [
        (Cave::Rock, "rock"),
        (Cave::Clay, "clay"),
        (Cave::Lava, "lava"),
    ] {
        let mut g = Game::default();
        let w = &g.data.world;
        let isle = w
            .isles
            .iter()
            .find(|i| site(&w.isles, i) && ruins::plan(w, i).cave == Some(kind))
            .unwrap();
        g.data.player = ruins::enter(w, isle.p, isle.p).unwrap();
        let r = ruins::at(w, g.data.player).unwrap();
        crate::wild::visit(&mut g.data);
        g.data.player = r.spring() + vec2(0., 60.);
        for frame in 0..2 {
            set_camera(&viewport::camera(viewport::bounds()));
            let u = Ui {
                font: &art.font,
                icons: &art.icons,
                cursor: vec2(-100., -100.),
                en: false,
            };
            let _ = art.paint(&g, sea, false, 3.25, &u);
            hud::draw(&g, &u, u.cursor);
            if frame == 1 {
                get_screen_data().export_png(&format!("cave-{name}.png"));
                r.map(&g.data, &u, true);
                get_screen_data().export_png(&format!("cave-{name}-map.png"));
            }
            next_frame().await;
        }
    }
}

async fn tools(art: &Art, g: &Game) {
    for frame in 0..2 {
        set_camera(&viewport::camera(viewport::bounds()));
        clear_background(Color::from_hex(0x0e2434));
        let u = Ui {
            font: &art.font,
            icons: &art.icons,
            cursor: vec2(-100., -100.),
            en: false,
        };
        for (col, id) in [362, 364, 384, 385, 386, 387].into_iter().enumerate() {
            let x = 135. + col as f32 * 202.;
            u.boxy(Rect::new(x - 95., 45., 190., 630.), 0x224957);
            u.icon(id, vec2(x, 157.), 153.);
            u.text(
                crate::items::name(id, false),
                vec2(x, 264.),
                20,
                0xffdb87,
                180.,
            );
            for face in 0..4 {
                let p = vec2(x, 362. + face as f32 * 93.);
                crate::render::pose::Pose {
                    character: 0,
                    face,
                    moving: false,
                    weapon: Some(id),
                }
                .draw(&art.walk, &art.icons, p, 0., WHITE, (&g.data, 0));
            }
        }
        if frame == 1 {
            get_screen_data().export_png("tools16.png");
        }
        next_frame().await;
    }
}

