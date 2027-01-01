//! 所有实体按脚底坐标排序，独立的图层类型避免矿物、作物与建筑编号冲突。
use crate::{
    climate,
    craft::*,
    game::Game,
    life,
    terrain::Sea,
    ui::{self, Ui},
};
use macroquad::prelude::*;

fn hearth_radius(oven: bool) -> f32 {
    if oven { 95. * crate::lighting::RANGE_GAIN } else { crate::settlement::radius(62) }
}

// 火焰贴图出屏后，仍需结算覆盖视野的光圈。
fn hearth_in_view(bounds: Rect, center: Vec2, oven: bool) -> bool {
    let nearest = center.clamp(vec2(bounds.x, bounds.y), vec2(bounds.right(), bounds.bottom()));
    nearest.distance_squared(center) <= hearth_radius(oven).powi(2)
}

#[test]
fn offscreen_hearth_still_lights_the_near_edge() {
    let b = Rect::new(0., 0., 1280., 720.);
    for oven in [true, false] {
        let r = hearth_radius(oven);
        assert!(hearth_in_view(b, vec2(500., -r + 1.), oven));
        assert!(!hearth_in_view(b, vec2(500., -r - 1.), oven));
        assert!(!hearth_in_view(b, vec2(-r, -r), oven));
    }
}

pub struct Art {
    paving: Texture2D,
    pub people: Texture2D,
    pub font: Font,
    pub icons: Texture2D,

    pub walk: Texture2D,
    celebration: Texture2D,
    props: Texture2D,
    ores: Texture2D,
    stones: Texture2D,
    rubber: Texture2D,
    berries: Texture2D,
    canopy: Texture2D,
    gates: Texture2D,
    regrowth: Texture2D,
    buildings: Texture2D,
    wharfs: Texture2D,
    furnace: Texture2D,
    farms: Texture2D,
}
enum Layer {
    Rubber(f32, bool),
    Node(usize, f32),
    Building(usize, usize),
    Barrier(usize, bool, bool),
    Hearth { oven: bool },
    Player,
}
fn tile(tex: &Texture2D, id: usize, cell: Vec2, p: Vec2, scale: f32, tint: Color) {
    draw_texture_ex(
        tex,
        p.x,
        p.y,
        tint,
        DrawTextureParams {
            dest_size: Some(cell * scale),
            source: Some(Rect::new(id as f32 * cell.x, 0., cell.x, cell.y)),
            ..Default::default()
        },
    )
}
pub(crate) fn visible_hand(hand: Option<usize>, sailing: bool) -> Option<usize> {
    hand.filter(|&id| !sailing || id != crate::game::placement::RAFT)
}

pub(crate) fn aboard(d: &crate::save::Island, p: Vec2, hand: Option<usize>) -> bool {
    (!d.rules.creative() || hand == Some(crate::game::placement::RAFT))
        && crate::ruins::region(p).is_none()
        && !crate::shore::land(&d.world, p, d.time)
        && !d.treasure.land(p)
}

pub(crate) fn raft(pos: Vec2, alpha: f32) {
    let color = |hex| Color {
        a: alpha,
        ..Color::from_hex(hex)
    };
    for j in 0..5 {
        let y = pos.y - 8. + j as f32 * 5.;
        draw_rectangle(pos.x - 36., y, 72., 6., color(0x713e29));
        draw_rectangle(pos.x - 34., y, 68., 3., color(0xe0a354));
    }
    for x in [-24., 21.] {
        draw_rectangle(pos.x + x, pos.y - 8., 4., 25., color(0x945434));
    }
}
// 防具按等级排版，物品 ID 沿用旧档的非连续编号。
pub(crate) const ARMOR_ROWS: [usize; 6] = [40, 242, 44, 246, 48, 275];
const ARMOR: &[u8] = include_bytes!("../assets/armor.png");
pub(crate) const RELIC_ROWS: [usize; 5] = [222, 226, 230, 234, 238];
const RELICS: &[u8] = include_bytes!("../assets/relics.png");
const EQUIPMENT_SHEETS: [(&[usize], &[u8]); 2] = [(&ARMOR_ROWS, ARMOR), (&RELIC_ROWS, RELICS)];
#[test]
fn equipment_rows_match_catalog() {
    let mut seen = std::collections::HashSet::new();
    for (rows, bytes) in EQUIPMENT_SHEETS {
        let img = ::image::load_from_memory(bytes).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (384, 96 * rows.len() as u32));
        for (row, &first) in rows.iter().enumerate() {
            for slot in 0..4 {
                let id = first + slot;
                assert_eq!(crate::gear::level(id), row + 1);
                if rows == RELIC_ROWS {
                    assert!(crate::gear::weapon(id));
                    assert!(
                        crate::items::name(id, false).ends_with(["剑", "长矛", "重锤", "弓"][slot])
                    );
                } else {
                    assert_eq!(crate::items::slot(id), Some(slot));
                }
                let tile =
                    ::image::imageops::crop_imm(&img, slot as u32 * 96, row as u32 * 96, 96, 96)
                        .to_image();
                assert!(tile.pixels().filter(|p| p[3] > 0).count() > 1000);
                assert!(
                    tile.enumerate_pixels().all(
                        |(x, y, p)| p[3] == 0 || ((2..94).contains(&x) && (2..94).contains(&y))
                    )
                );
                assert!(seen.insert(tile.into_raw()));
            }
        }
    }
    assert_eq!(seen.len(), 44);
}
mod berries;
mod building;
mod canopy;
mod chart;
mod gates;
mod gathering;
mod harvest;
mod outcrops;
pub(crate) mod pose;
mod regrowth;
mod wharfs;
const MINERALS: &[u8] = include_bytes!("../assets/minerals.png");
#[test]
fn mineral_tiles_match_inventory() {
    let img = ::image::load_from_memory(MINERALS).unwrap().to_rgba8();
    assert_eq!(img.dimensions(), (480, 288));
    let mut unique = std::collections::HashSet::new();
    for (i, name) in [
        "煤",
        "铜矿",
        "铁矿",
        "锡矿",
        "银矿",
        "金矿",
        "钛矿",
        "水晶",
        "铜锭",
        "铁锭",
        "青铜锭",
        "银锭",
        "金锭",
        "钛锭",
        "合金锭",
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(crate::items::name(10 + i, false), name);
        let tile = ::image::imageops::crop_imm(&img, i as u32 % 5 * 96, i as u32 / 5 * 96, 96, 96)
            .to_image();
        assert!(tile.pixels().filter(|p| p[3] > 0).count() > 2000);
        assert!(
            tile.enumerate_pixels()
                .all(|(x, y, p)| p[3] == 0 || ((2..94).contains(&x) && (2..94).contains(&y)))
        );
        assert!(unique.insert(tile.into_raw()));
    }
}
const FISH_SHEETS: [(usize, &[u8]); 5] = [
    (102, include_bytes!("../assets/freshwater.png")),
    (126, include_bytes!("../assets/coast.png")),
    (150, include_bytes!("../assets/reef.png")),
    (174, include_bytes!("../assets/offshore.png")),
    (198, include_bytes!("../assets/abyss.png")),
];
#[test]
fn fish_icons_are_unique_and_padded() {
    let mut icons = std::collections::HashSet::new();
    for (zone, (first, bytes)) in FISH_SHEETS.into_iter().enumerate() {
        assert_eq!(first, 102 + 24 * zone);
        let img = ::image::load_from_memory(bytes).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (576, 384));
        for i in 0..24 {
            let tile = ::image::imageops::crop_imm(&img, i % 6 * 96, i / 6 * 96, 96, 96).to_image();
            assert!(tile.pixels().filter(|p| p[3] > 0).count() > 500);
            assert!(
                tile.enumerate_pixels()
                    .all(|(x, y, p)| p[3] == 0 || ((2..94).contains(&x) && (2..94).contains(&y)))
            );
            assert_ne!(crate::fishing::name(first + i as usize, true), "Fish");
            assert!(icons.insert(tile.into_raw()));
        }
    }
    // 图鉴首尾不应再有遗漏的鱼种。
    assert_eq!(crate::fishing::name(FISH_SHEETS[0].0 - 1, true), "Fish");
    assert_eq!(
        crate::fishing::name(FISH_SHEETS[0].0 + icons.len(), true),
        "Fish"
    );
}
impl Art {
    pub fn new() -> Self {
        let sprite = |bytes: &[u8]| {
            let t = Texture2D::from_file_with_format(bytes, None);
            t.set_filter(FilterMode::Nearest);
            t
        };
        Self {
            paving: sprite(include_bytes!("../assets/ruin_paving.png")),
            people: sprite(include_bytes!("../assets/people.png")),
            walk: sprite(include_bytes!("../assets/directions.png")),
            celebration: sprite(include_bytes!("../assets/celebration.png")),
            props: sprite(include_bytes!("../assets/props.png")),
            ores: sprite(outcrops::SHEET),
            stones: sprite(outcrops::STONES),
            rubber: sprite(canopy::RUBBER),
            berries: sprite(berries::SHEET),
            canopy: sprite(canopy::SHEET),
            gates: sprite(gates::SHEET),
            regrowth: sprite(regrowth::SHEET),
            icons: {
                let t = building::inventory();
                // 三枚饰品连续占用 27–29 号格；只在载入时替换，背包、图鉴、掉落共享图标。
                let strip =
                    Image::from_file_with_format(include_bytes!("../assets/jewels.png"), None)
                        .expect("饰品图集");
                let pos = ui::source(27);
                t.update_part(&strip, pos.x as i32, pos.y as i32, 288, 96);
                // 四列装备跨越主图集行尾，按实际物品编号逐一上传。
                for (rows, bytes) in EQUIPMENT_SHEETS {
                    let sheet = Image::from_file_with_format(bytes, None).expect("装备图集");
                    for (row, &first) in rows.iter().enumerate() {
                        for slot in 0..4 {
                            let tile = sheet.sub_image(Rect::new(
                                (slot * 96) as f32,
                                (row * 96) as f32,
                                96.,
                                96.,
                            ));
                            let pos = ui::source(first + slot);
                            t.update_part(&tile, pos.x as i32, pos.y as i32, 96, 96);
                        }
                    }
                }
                // 连续编号的图集按自身列数切片；跨越主图集行尾时按物品 ID 定位。
                let upload = |first: usize, bytes: &[u8], cols: usize, count: usize| {
                    let sheet = Image::from_file_with_format(bytes, None).expect("物品图集");
                    for i in 0..count {
                        let tile = sheet.sub_image(Rect::new(
                            (i % cols * 96) as f32,
                            (i / cols * 96) as f32,
                            96.,
                            96.,
                        ));
                        let pos = ui::source(first + i);
                        t.update_part(&tile, pos.x as i32, pos.y as i32, 96, 96);
                    }
                };
                // 原 288–291 是村民头像，新增可交易物品后改用专门的逻辑编号。
                let village =
                    Image::from_file_with_format(include_bytes!("../assets/village.png"), None)
                        .expect("村庄图集");
                let start = ui::source(1400);
                t.update_part(&village, start.x as i32, start.y as i32, 16 * 96, 96);
                let fill =
                    Image::from_file_with_format(include_bytes!("../assets/reclamation.png"), None)
                        .expect("填海和集市图集");
                for (i, id) in [63, 285, 286, 287, 288, 289, 290, 291]
                    .into_iter()
                    .enumerate()
                {
                    let tile = fill.sub_image(Rect::new((i * 96) as f32, 0., 96., 96.));
                    let pos = ui::source(id);
                    t.update_part(&tile, pos.x as i32, pos.y as i32, 96, 96);
                }
                upload(10, MINERALS, 5, 15);
                gathering::upload(&t);
                building::upload_crops(&t);
                for (first, bytes) in FISH_SHEETS {
                    upload(first, bytes, 6, 24);
                }
                t.set_filter(FilterMode::Linear);
                t
            },
            buildings: sprite(include_bytes!("../assets/buildings.png")),
            wharfs: sprite(wharfs::SHEET),
            farms: sprite(building::CROPS),
            furnace: sprite(include_bytes!("../assets/furnace.png")),
            font: load_ttf_font_from_bytes(include_bytes!("../assets/chinese.ttf")).unwrap(),
        }
    }
    fn building(&self, id: usize, stage: usize, p: Vec2, c: Color) {
        if crate::settlement::crop(id) {
            let row = crate::farm::produce::row(id);
            return tile(
                &self.farms,
                row * 3 + stage,
                Vec2::splat(96.),
                p - vec2(24., 34.),
                0.5,
                c,
            );
        }
        let (tex, k) = if id == 7 {
            (&self.furnace, 0)
        } else {
            (&self.buildings, id)
        };
        tile(tex, k, Vec2::splat(96.), p - vec2(96., 186.), 2., c)
    }
    fn prop(&self, id: usize, p: Vec2, s: f32, c: Color) {
        tile(
            &self.props,
            id,
            vec2(64., 80.),
            p - vec2(32., 77.) * s,
            s,
            c,
        )
    }
    /// 在右键落点绘制轻量的脉冲环，使用世界坐标因此会随相机保持准确。
    pub fn pointer_ring(&self, p: Vec2, t: f32, pressed: bool, held: bool) {
        if !(pressed || held) || !p.is_finite() {
            return;
        }
        let pulse = (t * 7.0).sin() * 0.5 + 0.5;
        let radius = 11.0 + pulse * 3.0;
        let alpha = 0.58 + pulse * 0.25;
        let glow = Color { a: alpha * 0.22, ..Color::from_hex(0x8ce8df) };
        let edge = Color { a: alpha, ..Color::from_hex(0xb8fff0) };
        draw_circle(p.x, p.y, radius + 5.0, glow);
        draw_circle_lines(p.x, p.y, radius, 2.0, edge);
        draw_circle_lines(p.x, p.y, radius * 0.48, 1.0, Color { a: alpha * 0.72, ..edge });
        draw_line(p.x - radius - 4.0, p.y, p.x - radius + 1.0, p.y, 2.0, edge);
        draw_line(p.x + radius - 1.0, p.y, p.x + radius + 4.0, p.y, 2.0, edge);
        draw_line(p.x, p.y - radius - 4.0, p.x, p.y - radius + 1.0, 2.0, edge);
        draw_line(p.x, p.y + radius - 1.0, p.x, p.y + radius + 4.0, 2.0, edge);
    }

    fn grid_overlay(&self, o: Vec2, area: Rect) {
        let small = Color::new(0.16, 0.42, 0.45, 0.28);
        let big = Color::new(0.32, 0.72, 0.68, 0.42);
        // 小格中心在 40n，大格中心在 20 + 80n，二者的左上边界都从 -20 开始。
        let cell = crate::settlement::CELL;
        let origin = o - Vec2::splat(cell * 0.5);
        for (start, span, offset, vertical) in [
            (area.x, area.w, origin.x, true),
            (area.y, area.h, origin.y, false),
        ] {
            let first = ((start - offset) / cell).ceil() as i32;
            let last = ((start + span - offset) / cell).floor() as i32;
            for i in first..=last {
                let p = offset + i as f32 * cell;
                let (width, color) = if i % 2 == 0 { (1.5, big) } else { (0.8, small) };
                if vertical {
                    draw_line(p, area.y, p, area.y + area.h, width, color);
                } else {
                    draw_line(area.x, p, area.x + area.w, p, width, color);
                }
            }
        }
    }

    pub fn paint(
        &self,
        g: &Game,
        sea: &Sea,
        menu: bool,
        t: f32,
        u: &Ui,
    ) -> Option<(crate::items::Stack, Rect)> {
        self.paint_with_placement(g, sea, menu, t, u, false)
    }

    pub fn paint_with_placement(
        &self,
        g: &Game,
        sea: &Sea,
        menu: bool,
        t: f32,
        u: &Ui,
        placing: bool,
    ) -> Option<(crate::items::Stack, Rect)> {
        let d = &g.data;
        let w = &d.world;
        let o = if menu { vec2(640., 410.) } else { g.origin() };
        let a = o + d.player;
        let area = crate::viewport::expanded(Rect::new(-140., -40., 1560., 960.));
        let visible = |p| area.contains(o + p);
        let interior = crate::ruins::at(w, d.player).filter(|_| !menu);
        if let Some(r) = &interior {
            r.draw(o, t, &self.paving);
        } else {
            sea.draw(o, t, crate::shore::width(d.time));
            crate::shore::draw(d, o, u);
            life::shoals(w, o, t);
            crate::water::draw(d, o, u);
            crate::treasure::draw(d, o, u);
        }
        let mut lights = vec![];
        let mut list: Vec<_> = w
            .nodes
            .iter()
            .filter(|n| (n.cooldown <= 0. || matches!(n.kind, 2 | 9)) && visible(n.p))
            .map(|n| (n.p, Layer::Node(n.kind, n.cooldown)))
            .collect();
        list.extend(
            crate::industry::rubber_trees(w, d.time)
                .filter(|(p, _, _)| visible(*p))
                .map(|(p, growth, ready)| (p, Layer::Rubber(growth, ready))),
        );
        crate::farm::draw(w, o);
        for s in w.built.iter().filter(|s| crate::settlement::floor(s.id)) {
            if visible(s.p) {
                crate::settlement::draw(s, o + s.p, u);
            }
        }
        crate::industry::draw(d, o, u, t, &self.farms);
        let placement = if menu {
            None
        } else if placing {
            g.placing()
        } else if !ui::touch_hints() && interior.is_none() {
            g.direct_seed(u.cursor - o)
        } else {
            None
        };
        let preview = placement
            .filter(|_| g.mode.is_none() && !crate::rest::active(d) && g.meal_progress().is_none())
            .map(|id| (id, g.preview_site(id, u.cursor)));
        let mut corners = crate::settlement::Corners::default();
        // 有效的虚影同样参与邻接，落下前已建墙端就能显示最终转角。
        if let Some((id, (site, true))) = preview
            && crate::settlement::barrier(id)
        {
            corners.add(site, d.barrier_vertical);
        }
        let decks = wharfs::Decks::new(&w.built, area, o);
        decks.draw(&self.wharfs, o, area);
        if d.settings.show_grid && !menu {
            self.grid_overlay(o, area);
        }
        for s in &w.built {
            if s.id == crate::settlement::VACANT {
                continue;
            }
            let r = crate::settlement::radius(s.id);
            if r > 0. {
                lights.push((s.p, r));
            }
            if crate::settlement::floor(s.id) {
                continue;
            }
            if s.id == crate::settlement::OVEN {
                if visible(s.p) || hearth_in_view(crate::viewport::bounds(), o + s.p, true) {
                    list.push((s.p, Layer::Hearth { oven: true }));
                }
                continue;
            }
            if crate::settlement::barrier(s.id) {
                if visible(s.p) {
                    list.push((
                        s.p,
                        Layer::Barrier(s.id, s.vertical, !crate::settlement::solid(s)),
                    ));
                    corners.add(s.p, s.vertical);
                }
                continue;
            }
            if s.id >= 250 {
                if visible(s.p) {
                    crate::settlement::draw(s, o + s.p, u);
                }
                continue;
            }
            if !visible(s.p) {
                continue;
            }
            if !water(s.id) {
                list.push((s.p, Layer::Building(s.id, s.stage(d.time))));
            }
        }

        for &p in &w.fires {
            if visible(p) || hearth_in_view(crate::viewport::bounds(), o + p, false) {
                list.push((p, Layer::Hearth { oven: false }));
            }
        }
        if !menu {
            list.push((d.player, Layer::Player))
        }
        let mut portals = Vec::new();
        if let Some(r) = &interior {
            portals.push(gates::Gate {
                p: o + r.gate(),
                isle: r.isle,
                back: true,
            });
        } else if !menu {
            for i in &w.isles {
                if visible(i.p) && crate::dungeon::site(&w.isles, i) {
                    portals.push(gates::Gate {
                        p: o + i.p,
                        isle: *i,
                        back: false,
                    });
                    lights.push((i.p, 96. * crate::lighting::RANGE_GAIN));
                }
            }
        }
        for gate in &portals {
            gate.draw(&self.gates, t);
        }
        // 震潮属于地面层：不要把闪电、碎晶画在人物或首领血条上。
        crate::wild::pulse::floor(d, o);
        crate::wild::warnings(d, o);
        if interior.is_none() && !menu {
            crate::village::draw(d, o, u, &mut lights);
        }
        // 纵门开启后，近端门柱压在下一块墙顶上，不让墙顶盖住门柱。
        list.sort_by_key(|(p, layer)| {
            let near_post = matches!(layer, Layer::Barrier(_, true, true));
            (
                p.y as i32
                    + if near_post {
                        crate::settlement::CELL as i32
                    } else {
                        0
                    },
                near_post,
            )
        });
        for (p, layer) in list {
            let pos = o + p;
            let mut tint = WHITE;
            if !menu && (p.x - d.player.x).abs() < 52. && (0.0..132.).contains(&(p.y - d.player.y))
            {
                tint.a = 0.52
            }
            match layer {
                Layer::Barrier(id, vertical, open) => {
                    crate::settlement::draw_joined(
                        id,
                        pos,
                        corners.row(id, p, vertical),
                        open,
                        WHITE,
                    );
                }
                Layer::Building(crate::settlement::BERRIES, stage) => {
                    berries::plant(
                        &self.berries,
                        w.region(p).map(|i| i.biome).unwrap_or_default(),
                        pos,
                        stage,
                        tint,
                    );
                }
                Layer::Building(id, stage) => self.building(id, stage, pos, tint),
                Layer::Hearth { oven } => {
                    let (lit, ready) = crate::kitchen::display(d, p);
                    if lit {
                        lights.push((p, hearth_radius(oven)));
                    }
                    if visible(p) {
                        self.hearth(pos, tint, oven, lit, ready, t);
                    }
                }
                Layer::Rubber(growth, ready) => {
                    canopy::rubber(&self.rubber, p, pos, growth, ready, tint)
                }
                Layer::Node(k, cooldown) => {
                    draw_ellipse(
                        pos.x,
                        pos.y,
                        if k < 2 { 29. } else { 15. },
                        5.,
                        0.,
                        Color::new(0.1, 0.14, 0.08, 0.27),
                    );
                    if k == 9 {
                        regrowth::draw(
                            &self.regrowth,
                            w.region(p).map(|i| i.biome).unwrap_or_default(),
                            pos,
                            cooldown,
                            if p.y - d.player.y < 88. && (p.x - d.player.x).abs() < 43. {
                                tint
                            } else {
                                WHITE
                            },
                        );
                        continue;
                    }
                    if k == 2 {
                        berries::draw(
                            &self.berries,
                            w.region(p).map(|i| i.biome).unwrap_or_default(),
                            pos,
                            cooldown,
                            if menu {
                                WHITE
                            } else {
                                outcrops::tint(k, p, d.player)
                            },
                        );
                        continue;
                    }
                    if k < 2 {
                        canopy::draw(self, d, k, p, pos, tint);
                        continue;
                    }
                    match k {
                        4 | 7..=8 => {
                            let id = if k == 4 { 5 } else { k - 1 };
                            u.icon(id, pos - vec2(0., 14.), 36.);
                            if p.distance(d.player) < 70. && !menu {
                                draw_circle(
                                    pos.x + 10.,
                                    pos.y - 34. - (t * 5.).sin() * 3.,
                                    3.,
                                    GOLD,
                                )
                            }
                        }
                        10..=17 => outcrops::draw(
                            &self.ores,
                            w.region(p).map(|i| i.biome).unwrap_or_default(),
                            k,
                            p,
                            pos,
                            if menu {
                                WHITE
                            } else {
                                outcrops::tint(k, p, d.player)
                            },
                        ),
                        339..=345 => outcrops::draw(
                            &self.stones,
                            crate::biome::Biome::Meadow,
                            k,
                            p,
                            pos,
                            if menu {
                                WHITE
                            } else {
                                outcrops::tint(k, p, d.player)
                            },
                        ),
                        // 普通石点只掉石块，所有群系都使用出生岛的灰岩。
                        3 => self.prop(3, pos, 1.75, tint),
                        331 => outcrops::iceberg(u.icons, pos, tint),
                        crate::items::CLAY_ORE => outcrops::clay(u.icons, pos,
                            if menu { WHITE } else { outcrops::tint(k, p, d.player) }),
                        18.. => continue,
                        _ => self.prop(k, pos, 1.75, tint),
                    }
                }
                Layer::Player => {
                    let sailing = aboard(d, d.player, g.hand());
                    if sailing {
                        raft(pos, 1.);
                    }
                    draw_ellipse(pos.x, pos.y, 19., 6., 0., Color::new(0., 0., 0., 0.23));
                    crate::game::tide::draw(d.stats.tide_phase(), pos);
                    let tint = if d.spirit {
                        Color::new(0.55, 0.93, 1., 0.48)
                    } else {
                        WHITE
                    };
                    // 定格时使用正面原角色轻抬袖口的帧，移动后立刻恢复正常步态。
                    if crate::trophy::raising(g) && !g.moving {
                        draw_texture_ex(
                            &self.celebration,
                            pos.x - 32.,
                            pos.y - 76.,
                            tint,
                            DrawTextureParams {
                                source: Some(Rect::new(0., d.character as f32 * 40., 32., 40.)),
                                dest_size: Some(vec2(64., 80.)),
                                ..Default::default()
                            },
                        );
                        continue;
                    }
                    let mut pose = pose::Pose {
                        character: d.character,
                        face: g.facing,
                        // 登船后角色站在船上，腿部保持静止；只有下船后才恢复步行动画。
                        moving: g.moving && !sailing,
                        // 采集和抛竿有独立动作层，不能再画一份静态手持物。
                        weapon: visible_hand(g.hand(), sailing).filter(|_| {
                            g.work.is_none()
                                && !g.line.active()
                                && !crate::trophy::raising(g)
                        }),
                    };
                    if let Some(f) = g.meal_progress() {
                        let lift = (f * 4.).min(1.) * (0.93 + 0.07 * (f * 19.).sin());
                        pose.paint(&self.walk, u.icons, pos, t, tint, (0., lift));
                    } else if d.stats.meal_until - d.time > 2.5
                        && g.work.is_none() && !g.line.active() && !crate::trophy::raising(g)
                    {
                        // 快捷键吃掉最后一份时，仍画出刚刚消耗的食物。
                        pose.weapon = Some(d.stats.last_meal);
                        let phase = (d.stats.meal_until - d.time - 2.5) * std::f32::consts::TAU;
                        pose.paint(&self.walk, u.icons, pos, t, tint, (0., phase.sin().max(0.)));
                    } else {
                        pose.draw(&self.walk, u.icons, pos, t, tint, (d, d.seat));
                    }
                }
            }
        }
        life::butterflies(o, t);
        if menu {
            return None;
        }
        if let Some(c) = &g.chip {
            harvest::burst(c, o);
        }
        for loot in &g.drops {
            let f = 1. - loot.life / 0.82;
            let v = (f * std::f32::consts::PI).sin();
            let p = o + loot.from.lerp(d.player, f * f) - vec2(0., 26. + v * 56.);
            for j in 0..loot.count.min(3) {
                u.icon(
                    loot.item,
                    p + Vec2::from_angle(j as f32 * 2.4) * v * 20.,
                    26.,
                )
            }
        }
        if let Some(work) = &g.work {
            let side = if g.facing == 1 { -1. } else { 1. };
            let phase = work.progress.fract();
            let q = a + vec2(side * 20., -31.);
            draw_texture_ex(
                &self.icons,
                // 翻转贴图时也镜像柄尾锚点，避免左挥时镐头绕过角色脸部。
                q.x - if side < 0. { 46. } else { 10. },
                q.y - 45.,
                WHITE,
                DrawTextureParams {
                    source: Some(ui::source(work.tool)),
                    dest_size: Some(Vec2::splat(56.)),
                    pivot: Some(q),
                    rotation: side * (phase * phase * 1.9 - 0.62),
                    flip_x: side < 0.,
                    ..Default::default()
                },
            );
            for i in 0..3 {
                let x = a.x - 34. + i as f32 * 24.;
                draw_rectangle(x, a.y - 94., 22., 9., BLACK);
                draw_rectangle(
                    x + 1.,
                    a.y - 93.,
                    20. * (work.progress - i as f32).clamp(0., 1.),
                    7.,
                    GOLD,
                )
            }
        }

        crate::wild::draw(d, o, u);
        if !menu && interior.is_none() {
            crate::wild::draw_leads(d, o);
        }
        if let Some(r) = &interior {
            r.draw_spring(d, o, u, t);
            r.draw_vault(d, o, u, t);
        } else {
            crate::lighting::draw(d, o, u, &mut lights);
            climate::overlay(d.time, o, &lights);
        }
        crate::wild::feedback(d, o, u);
        if !menu {
            g.line.rig(d, o, u);
        }
        for gate in &portals {
            gate.hint(a, d, u);
        }
        if !menu && interior.is_none() {
            crate::industry::resource_hints(d, o, u);
        }
        let loot_tip = crate::loot::draw(d, o, u, t);
        let cursor = u.cursor;
        if interior.is_none() && placement.is_none() {
            g.draw_cut(o, u);
            crate::farm::preview(g, o, u);
        }
        if let Some((id, (site, ok))) = preview {
            let cursor = o + site;
            let c = if ok { LIME } else { Color::from_hex(0xff714d) };
            let light = match id {
                crate::settlement::OVEN => hearth_radius(true),
                10 => hearth_radius(false),
                _ => crate::settlement::radius(id),
            };
            if light > 0. {
                draw_circle_lines(
                    cursor.x,
                    cursor.y,
                    light,
                    2.,
                    Color::new(1., 0.85, 0.45, 0.74),
                );
            }
            building::guide(g, id, site, o, c);
            let tint = Color::new(1., 1., 1., 0.65);
            match id {
                2 | 3 => decks.tile(&self.wharfs, id, site, o, tint),
                n if crate::settlement::barrier(n) => {
                    crate::settlement::draw_joined(
                        id,
                        cursor,
                        corners.row(id, site, d.barrier_vertical),
                        false,
                        tint,
                    );
                    let q = cursor + vec2(0., 42.);
                    u.boxy(Rect::new(q.x - 87., q.y - 13., 174., 26.), 0x184353);
                    u.text(
                        &crate::ui::desktop_hint(u.gesture("Alt + 左键  旋转", "Alt + Left: Rotate", "松开放置", "Release to place")),
                        q,
                        16,
                        0xffea90,
                        162.,
                    );
                }
                0 | 1 | 4 | 6..=9 | 13..=16 | 19..=21 => self.building(id, 0, cursor, tint),
                crate::settlement::BERRIES => berries::plant(
                    &self.berries,
                    w.region(site).map(|i| i.biome).unwrap_or_default(),
                    cursor,
                    0,
                    tint,
                ),
                10 | crate::settlement::OVEN => {
                    self.hearth(cursor, tint, id == crate::settlement::OVEN, false, None, t);
                }
                n if crate::craft::fill(n) => u.icon(if n == 11 { 63 } else { n }, cursor, 44.),
                n if crate::settlement::floor(n) => {
                    crate::settlement::draw_floor(n, cursor, u, tint)
                }
                crate::lighting::TORCH => u.icon(id, cursor - vec2(0., 10.), 38.),
                crate::lighting::FLOAT => u.icon(id, cursor - vec2(0., 13.), 42.),
                crate::industry::catalog::ROAD..crate::industry::catalog::END => {
                    crate::industry::preview(d, id, cursor, u, t)
                }
                250.. => u.icon(id, cursor - vec2(0., 14.), 48.),
                crate::game::placement::RAFT => {
                    raft(cursor, tint.a);
                    draw_ellipse_lines(cursor.x, cursor.y + 4., 42., 20., 0., 2., c);
                }
                12 => u.icon(8, cursor - vec2(0., 14.), 44.),
                _ => (),
            }
            if !matches!(id, crate::lighting::FLOAT | crate::game::placement::RAFT)
                && !crate::settlement::aligned(id, false)
                && !crate::settlement::small(id)
            {
                draw_circle_lines(cursor.x, cursor.y, radius(id), 3., c)
            }
        } else if g.work.is_none()
            && g.mode.is_none()
            && let Some(i) = g.target(cursor - o)
        {
            harvest::hover(g, w.nodes[i], u);
        } else if g.work.is_none()
            && g.mode.is_none()
            && !menu
            && interior.is_none()
            && !regrowth::hover(g, u)
        {
            berries::hover(g, u);
        }
        if !menu
            && g.mode.is_none()
            && !crate::rest::active(d)
            && let Some(h) = crate::settlement::hit(w, cursor - o)
            && !crate::settlement::crop(h.id)
        {
            h.outline(o);
        }
        loot_tip
    }
}
