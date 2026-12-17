//! 大设备使用独立的 56 像素图集，底座和接地阴影都限制在占地内。小型中转箱保留动态箭头。
use super::*;

fn face(h: f32) -> (Vec2, f32) {
    let lift = if h == 40. { 4. } else { 2. };
    (vec2(-1., -lift), h - lift - 2.)
}

pub(super) fn draw(s: &Unit, p: Vec2, u: &Ui) -> Vec2 {
    let p = p.round();
    if let Some(i) = tile(s.id) {
        // 独立的落地图集，图标、农田、线缆、传送带的外观不变。
        thread_local! {static MACHINES:Texture2D={
            let tex=Texture2D::from_file_with_format(SHEET,None);
            tex.set_filter(FilterMode::Nearest);
            tex
        };}
        MACHINES.with(|tex| {
            draw_texture_ex(
                tex,
                p.x - 40.,
                p.y - 40.,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(i as f32 * 56., 0., 56., 56.)),
                    dest_size: Some(Vec2::splat(80.)),
                    ..Default::default()
                },
            )
        });
        return p;
    }
    if s.id != STORAGE {
        u.icon(s.id, p, s.half() * 1.8);
        return p;
    }
    let (offset, r) = face(s.half());
    let q = p + offset;
    square(p, 19., 0x102432);
    square(p, 17., 0x23626a);
    square(q, r + 1., 0x172135);
    square(q - Vec2::ONE, r, 0x74cbb9);
    square(q, r - 1., 0x1b485b);
    for x in [-11., 11.] {
        square(p + vec2(x, 14.), 2., 0xd47938);
    }
    port(s, q);
    q
}
const SHEET: &[u8] = include_bytes!("../../../assets/factory.png");
const MODELS: [usize; 11] = [
    LATHE, STILL, KILN, MINER, PUMP, LOGGER, GENERATOR, SMELTER, CONTAINER, ASSEMBLER, PROCESSOR,
];
fn tile(id: usize) -> Option<usize> {
    MODELS.iter().position(|&m| m == id)
}

pub(super) fn flow(s: &Unit) -> Option<(Vec2, u32)> {
    match s.transfer {
        Transfer::Import => Some((-s.forward(), 0x70ecff)),
        Transfer::Export => Some((s.forward(), 0xffc35f)),
        Transfer::Off => None,
    }
}

fn port(s: &Unit, q: Vec2) {
    let p = q + vec2(1., 2.);
    // 箱侧用短横挡板标记，停机时也能看清哪面朝向集装箱。
    let back = p - s.forward() * 11.;
    let side = vec2(-s.forward().y, s.forward().x);
    line(back - side * 6., back + side * 6., 2., 0x9bb5c7);
    if let Some((dir, color)) = flow(s) {
        let tip = p + dir * 8.;
        for (w, ink) in [(6., 0x102137), (3., color)] {
            line(p - dir * 8., tip, w, ink);
            for sign in [-1., 1.] {
                line(p + side * 6. * sign, tip, w, ink);
            }
        }
    } else {
        for x in [-3., 3.] {
            line(p + vec2(x, -5.), p + vec2(x, 5.), 3., 0xb3bdc0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_matches_machine_ids() {
        let rgba = ::image::load_from_memory(SHEET).unwrap().to_rgba8();
        assert_eq!(rgba.dimensions(), (56 * MODELS.len() as u32, 56));
        for (i, id) in MODELS.into_iter().enumerate() {
            assert_eq!(tile(id), Some(i));
            assert_eq!(crate::industry::half(id), 40.);
            let x = i as u32 * 56;
            assert_eq!(rgba.get_pixel(x, 0)[3], 0);
            // 蒸馏器两罐之间有镂空，以实体覆盖率和底座检查缺图。
            let count = (0..56)
                .flat_map(|dx| (0..56).map(move |y| (x + dx, y)))
                .filter(|&(x, y)| rgba.get_pixel(x, y)[3] == 255)
                .count();
            assert!(count > 1200, "{id}: {count}");
            assert_eq!(rgba.get_pixel(x + 28, 45)[3], 255);
        }
    }

    #[test]
    fn storage_arrow_tracks_cargo_not_the_front_plate() {
        let mut m = Unit::new(STORAGE, Vec2::ZERO);
        for dir in 0..4 {
            m.direction = dir;
            m.transfer = Transfer::Import;
            assert_eq!(flow(&m).unwrap().0, -m.forward());
            m.transfer = Transfer::Export;
            assert_eq!(flow(&m).unwrap().0, m.forward());
            m.transfer = Transfer::Off;
            assert!(flow(&m).is_none());
        }
    }

    #[test]
    fn raised_face_and_shadow_fit_inside_the_footprint() {
        for h in [20., 40.] {
            let (offset, r) = face(h);
            assert!(offset.abs().max_element() + r + 1. < h);
            assert!((offset + vec2(2., 3.)).abs().max_element() + r < h);
        }
    }
}
