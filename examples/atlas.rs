//! cargo run --offline --release --example atlas
//! 仅在打包资源时执行。用透明通道连通域消除画师原稿中的轻微网格漂移。
//! game id 决定目标单元，原稿和旧发行图集都保持只读。
use image::{
    Rgba, RgbaImage,
    imageops::{self, FilterType},
};
const TILE: u32 = 96;
fn pack(out: &mut RgbaImage, id: u32, mut icon: RgbaImage) {
    // 预乘 alpha 后再采样，避免 PNG 的全透明像素颜色渗进轮廓。
    for p in icon.pixels_mut() {
        let a = p[3] as u32;
        for c in &mut p.0[..3] {
            *c = (*c as u32 * a / 255) as u8;
        }
    }
    let scale = 92. / icon.width().max(icon.height()) as f32;
    let (w, h) = (
        (icon.width() as f32 * scale).round() as u32,
        (icon.height() as f32 * scale).round() as u32,
    );
    let mut scaled = imageops::resize(&icon, w, h, FilterType::Lanczos3);
    for p in scaled.pixels_mut() {
        let a = p[3] as u32;
        if a < 28 {
            *p = Rgba([0; 4]);
            continue;
        }
        for c in &mut p.0[..3] {
            *c = (*c as u32 * 255 / a).min(255) as u8;
        }
    }
    imageops::replace(
        out,
        &scaled,
        (id % 16 * TILE + (TILE - w) / 2).into(),
        (id / 16 * TILE + (TILE - h) / 2).into(),
    );
}
fn sheet(out: &mut RgbaImage, name: &str, cols: u32, ids: Vec<u32>) {
    let path = format!("art/originals/{name}.png");
    if !std::path::Path::new(&path).exists() {
        return;
    }
    let src = image::open(path).unwrap().into_rgba8();
    let (w, h) = src.dimensions();
    let rows = ids.len() as u32 / cols;
    let mut seen = vec![false; (w * h) as usize];
    let mut sprites = Vec::new();
    for (x, y, p) in src.enumerate_pixels() {
        if p[3] < 128 || seen[(x + y * w) as usize] {
            continue;
        }
        let mut bounds = [x, y, x, y];
        let mut todo = vec![(x, y)];
        let mut pts = vec![];
        while let Some((a, b)) = todo.pop() {
            if a >= w
                || b >= h
                || std::mem::replace(&mut seen[(a + b * w) as usize], true)
                || src.get_pixel(a, b)[3] < 128
            {
                continue;
            }
            pts.push((a, b));
            bounds = [
                bounds[0].min(a),
                bounds[1].min(b),
                bounds[2].max(a),
                bounds[3].max(b),
            ];
            for dx in -1..=1 {
                for dy in -1..=1 {
                    todo.push((a.wrapping_add_signed(dx), b.wrapping_add_signed(dy)));
                }
            }
        }
        if pts.len() > 800 {
            sprites.push((bounds, pts));
        }
    }
    sprites.sort_by_key(|([_, a, _, b], _)| a + b);
    println!("{name} {} / {} components", sprites.len(), ids.len());
    if sprites.len() != ids.len() {
        println!(
            "{:?}",
            sprites
                .iter()
                .map(|(b, p)| (*b, p.len()))
                .collect::<Vec<_>>()
        );
        return;
    }
    for (row, set) in sprites.chunks_mut(cols as usize).enumerate() {
        set.sort_by_key(|([a, _, b, _], _)| a + b);
        for (col, ([x, y, r, b], pts)) in set.iter().enumerate() {
            let id = ids[row * cols as usize + col];
            if id == 999 {
                continue;
            }
            let mut icon = RgbaImage::new(r - x + 1, b - y + 1);
            if (x + r).abs_diff((2 * col as u32 + 1) * w / cols) > w / cols / 2
                || (y + b).abs_diff((2 * row as u32 + 1) * h / rows) > h / rows / 2
            {
                println!("check {name} {id} {x} {y}");
            }
            for &(a, b) in pts {
                icon.put_pixel(a - x, b - y, *src.get_pixel(a, b));
            }
            pack(out, id, icon);
        }
    }
}
fn main() {
    if std::env::args().any(|a| a == "--village") {
        let mut sheet_img = RgbaImage::new(TILE * 16, TILE);
        sheet(&mut sheet_img, "village", 4, (0..16).collect());
        assert!((0..16).all(|i| {
            imageops::crop_imm(&sheet_img, i * TILE, 0, TILE, TILE)
                .to_image()
                .pixels()
                .any(|p| p[3] > 0)
        }));
        sheet_img.save("assets/village.png").unwrap();
        return;
    }

    let mut atlas = RgbaImage::new(16 * TILE, 22 * TILE);
    for (name, first, last) in [("items4", 0, 222), ("extra", 222, 279)] {
        let old = image::open(format!("assets/{name}.png"))
            .unwrap()
            .into_rgba8();
        for id in first..last {
            let i = id - first;
            let tile = imageops::crop_imm(&old, i % 8 * 32, i / 8 * 32, 32, 32).to_image();
            let resized = imageops::resize(&tile, TILE, TILE, FilterType::Nearest);
            imageops::replace(
                &mut atlas,
                &resized,
                (id % 16 * TILE).into(),
                (id / 16 * TILE).into(),
            );
        }
    }
    sheet(
        &mut atlas,
        "tools",
        4,
        vec![
            30, 31, 32, 33, 34, 35, 36, 64, 37, 38, 39, 65, 66, 67, 68, 69, 70, 75, 76, 77, 268,
            269, 270, 274,
        ],
    );
    sheet(&mut atlas, "build", 4, (52..64).chain(71..75).collect());
    sheet(
        &mut atlas,
        "travel",
        4,
        (250..268).chain([271, 272, 273, 279, 280, 281]).collect(),
    );
    sheet(&mut atlas, "food", 4, (78..102).collect());
    sheet(&mut atlas, "goods", 5, (0..30).collect());
    sheet(&mut atlas, "weapons", 4, (222..242).collect());
    sheet(
        &mut atlas,
        "armor",
        4,
        [40, 242, 44, 246, 48, 275]
            .into_iter()
            .flat_map(|i| i..i + 4)
            .collect(),
    );
    for (i, n) in ["fresh", "coast", "reef", "open", "deep"]
        .into_iter()
        .enumerate()
    {
        let start = 102 + i as u32 * 24;
        sheet(&mut atlas, n, 6, (start..start + 24).collect());
    }
    sheet(&mut atlas, "flora", 4, (320..336).collect());
    sheet(&mut atlas, "fauna", 4, (336..352).collect());
    atlas.save("assets/inventory.png").unwrap();
}
