//! 共享海槽距离场：先融合相邻缺口，再把水下距离放大以保留退潮航道。
use super::{INLET, Vec2};

pub fn excavate(natural: f32, p: Vec2, cuts: &[Vec2]) -> f32 {
    let limit = (INLET + 80.).powi(2);
    let (mut a, mut b) = (limit, limit);
    let (mut u, mut v) = (Vec2::ZERO, Vec2::ZERO);
    for &c in cuts {
        let r = c.distance_squared(p);
        if r < a {
            b = a;
            v = u;
            a = r;
            u = c;
        } else if r < b {
            b = r;
            v = c;
        }
    }
    if a == limit {
        return natural;
    }
    let r = a.sqrt();
    let mut edge = INLET - r;
    // 只有连续施工的相邻圆才磨平交界；不跨越两条平行水道之间的窄堤。
    if b < limit && u.distance_squared(v) <= 36. * 36. {
        let k = (16. - (b.sqrt() - r)).max(0.);
        edge += k * k / 64.;
    }
    natural.max(edge + 5. * edge.max(0.))
}

/// 新海槽与填海共用 80/40 两种格宽，水下多挖 7 单位：两格交界深度 42，
/// 大于最大退潮宽度 38，避免连挖后在格缝出现可步行的细堤。
pub fn excavate_grid(natural: f32, p: Vec2, digs: &[Vec2]) -> f32 {
    let mut edge = f32::NEG_INFINITY;
    for &center in digs {
        let delta = (center - p).abs();
        if delta.max_element() < super::BLOCK * 0.5 + 87. {
            let radius = super::grid_half(center) + 7.;
            edge = edge.max(-super::patch_distance(delta, radius, true));
        }
    }
    // 深度只需压过潮线；内陆小坑不应触发远洋（>150）宝岛生成。
    natural.max((edge + 5. * edge.max(0.)).min(120.))
}

#[test]
fn channel_profile() {
    let cuts: Vec<_> = (0..6).map(|i| Vec2::new(32. * i as f32, 0.)).collect();
    let old = |p: Vec2| {
        cuts.iter()
            .map(|&c| excavate(-120., p, &[c]))
            .fold(-120., f32::max)
    };
    let new = |p: Vec2| excavate(-120., p, &cuts);
    let width = |f: &dyn Fn(Vec2) -> f32, x| {
        (0..400)
            .filter(|&i| f(Vec2::new(x, i as f32 / 10.)) >= 0.)
            .count()
    };
    let spread = |f: &dyn Fn(Vec2) -> f32| {
        let w: Vec<_> = (0..=32).map(|x| width(f, x as f32)).collect();
        w.iter().max().unwrap() - w.iter().min().unwrap()
    };
    println!(
        "shore deviation (tenths): {} -> {}",
        spread(&old),
        spread(&new)
    );
    assert!(spread(&new) * 2 < spread(&old));
    assert!(excavate(-100., Vec2::ZERO, &[Vec2::X * 33., -Vec2::X * 33.]) < 0.);
    if let Ok(path) = std::env::var("INLET_SAMPLE") {
        let img = image::RgbImage::from_fn(780, 600, |x, y| {
            let p = Vec2::new(x as f32 / 3. - 50., (y % 300) as f32 / 3. - 50.);
            let d = if y < 300 { old(p) } else { new(p) };
            image::Rgb(if y.abs_diff(300) < 3 {
                [16, 44, 61]
            } else if d < -10. {
                [108, 178, 97]
            } else if d < 0. {
                [255, 219, 140]
            } else if d < 9. {
                [211, 252, 237]
            } else if d < 38. {
                [63, 186, 174]
            } else {
                [33, 123, 156]
            })
        });
        img.save(path).unwrap();
    }
}
