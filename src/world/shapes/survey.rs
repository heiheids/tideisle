//! 从真实生成的世界等比例采样，不在制图脚本中复制世界生成器。
use super::*;
#[test]
fn villages_and_nodes_clear() {
    for seed in 0..128 {
        let w = World::seeded(seed);
        let towns: Vec<_> = crate::village::towns(&w).collect();
        // 按 x 扫描窄带，等价检查全部近邻，不随岛数平方增长。
        let mut by_x: Vec<_> = w.nodes.iter().collect();
        by_x.sort_unstable_by(|a, b| a.p.x.total_cmp(&b.p.x));
        for (j, n) in by_x.iter().enumerate().filter(|(_, n)| n.p.length() > 850.) {
            let s = w.region(n.p).unwrap();
            assert!(
                s.distance(n.p) <= -22. && n.p.distance(s.p) >= 60.,
                "seed={seed} {:?}",
                n.p
            );
            assert!(
                !towns
                    .iter()
                    .any(|&i| crate::village::reserved_on(&w, i, n.p))
            );
            assert!(
                by_x[..j]
                    .iter()
                    .rev()
                    .take_while(|o| n.p.x - o.p.x < 60.)
                    .all(|o| o.p.distance_squared(n.p) >= 3600.)
            );
        }
    }
}
#[test]
fn saved_shapes_keep_coasts() {
    let mut w = World::seeded(741);
    for (i, s) in w.isles.iter_mut().take(6).enumerate() {
        s.shape = [0, 1, 2, 3, 4, 255][i];
    }
    let copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    assert_eq!(copy.isles, w.isles);
    for (s, t) in w.isles.iter().zip(&copy.isles) {
        for k in 0..128 {
            let q = s.p + Vec2::from_angle(k as f32) * s.r * 0.75;
            assert_eq!(s.distance(q), t.distance(q));
        }
    }
}
#[test]
#[ignore = "导出群岛等比例图供 tools/coast_survey.py 排版"]
fn export_survey() {
    let w = World::seeded(73);
    let mut data = Vec::new();
    for (i, s) in w.isles.iter().enumerate() {
        let mut area = 0;
        let img = image::RgbImage::from_fn(400, 400, |x, y| {
            let q = s.p + (vec2(x as f32, y as f32) - Vec2::splat(199.5)) * 4.;
            let d = s.distance(q);
            if d < 0. {
                area += 16;
            }
            let c = match d {
                v if v >= 80. => 0x0f3046,
                v if v >= 35. => 0x164c65,
                v if v >= 0. => 0x227c88,
                v if v >= -20. => 0xffdb8c,
                v if v >= -s.r * 0.34 => s.biome.palette()[0],
                _ => s.biome.palette()[1],
            };
            image::Rgb([(c >> 16) as u8, (c >> 8) as u8, c as u8])
        });
        img.save(format!("target/survey-{i}.png")).unwrap();
        data.push((i, s.biome.name(false), area));
    }
    std::fs::write("target/survey.json", serde_json::to_string(&data).unwrap()).unwrap();
}
