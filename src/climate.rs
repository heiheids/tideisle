//! 气候和小动物仅依赖游戏时钟，无全局随机数、无持久状态。暂停时传入相同秒数即可。

use macroquad::prelude::*;
use std::f32::consts::TAU;

/// 08:00 开局，每季五天。时间索引从 0 开始，显示时加一。
/// 和日历共用 08:00 开局偏移，下一次跨日即长草。
pub fn midnight(t: f32) -> f32 {
    ((t + 80.) / 240.).floor().mul_add(240., 160.)
}
pub fn season(t: f32) -> usize {
    ((t + 80.) / 1200.) as usize % 4
}
/// 每 240 秒一天，半日潮。0 为低潮、1 为高潮，潮位在两端自然减速。
pub fn tide(seconds: f32) -> f32 {
    0.5 - 0.5 * (seconds.rem_euclid(120.) * (TAU / 120.)).cos()
}

fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

struct Sky {
    hour: f32,
    day: u32,
    clouds: f32,
    rain: f32,
}

impl Sky {
    fn at(seconds: f32) -> Self {
        let s = seconds.max(0.);
        // 两组不同长度的云带，雨幕比阴影窄；首场阵雨在午后。
        let band = |period: f32, peak: f32| {
            ((s - peak + period * 0.5).rem_euclid(period) - period * 0.5).abs()
        };
        let front = band(157., 61.);
        Self {
            hour: (s + 80.).rem_euclid(240.) * 0.1,
            day: ((s + 80.) / 240.).floor() as u32,
            clouds: smooth((33. - front) / 15.).max(smooth((19. - band(109., 92.)) / 14.) * 0.5),
            rain: smooth((15. - front) / 7.),
        }
    }
}

/// 英文状态限定为一行。昼夜和天气读数与画面取自同一时刻。
pub fn status(seconds: f32, en: bool) -> String {
    let sky = Sky::at(seconds);
    let weather = if sky.rain > 0.05 {
        ["阵雨", "Rain"]
    } else if sky.clouds > 0.32 {
        ["多云", "Cloudy"]
    } else {
        ["晴朗", "Clear"]
    };
    let level = tide(seconds);
    let phase = if level < 0.16 {
        ["低潮", "Low"]
    } else if level > 0.84 {
        ["高潮", "High"]
    } else if seconds.rem_euclid(120.) < 60. {
        ["涨潮", "Rising"]
    } else {
        ["退潮", "Falling"]
    };
    let day = sky.day.saturating_add(1);
    let minutes = ((seconds.max(0.) + 80.).rem_euclid(240.) * 6.) as u32;
    let hour = minutes / 60;
    let min = minutes % 60;
    if en {
        // 超长存档压缩日数，留出天气及潮位的显示空间。
        let d = if day > 99999 {
            "99k+".to_owned()
        } else {
            day.to_string()
        };
        let season = ["Spring", "Summer", "Fall", "Winter"][season(seconds)];
        format!(
            "{season} D{d} {hour:02}:{min:02} {} {}",
            weather[1], phase[1]
        )
    } else {
        let season = ["春", "夏", "秋", "冬"][season(seconds)];
        format!(
            "{season} · 第{day}天 {hour:02}:{min:02} {} {}",
            weather[0], phase[0]
        )
    }
}

fn tint(rgb: u32, alpha: f32) {
    if alpha > 0.001 {
        crate::viewport::veil(Color {
            a: alpha,
            ..Color::from_hex(rgb)
        });
    }
}

/// 世界渲染后、HUD 前调用，避免夜间文字也变暗。火焰只需传入世界坐标。
pub fn overlay(seconds: f32, origin: Vec2, lights: &[(Vec2, f32)]) {
    let b = crate::viewport::bounds();
    let sky = Sky::at(seconds);
    let sun = ((sky.hour - 6.) * TAU / 24.).sin();
    let dark = smooth((0.17 - sun) / 0.76);
    let twilight = 1. - smooth(sun.abs() / 0.48);
    tint(0xffad68, twilight * 0.24);
    tint(0x582c62, twilight * dark * 0.35);
    // 分块减弱灯火周围的夜幕，保留角色、火苗和木屋本身的颜色。
    if lights.is_empty() {
        tint(0x0a1848, dark * 0.48)
    } else if dark > 0.001 {
        // 每行只保留光圈与采样线相交的灯，避免每个像素块遍历整座聚落。
        let mut row = Vec::with_capacity(lights.len());
        for y in (b.y.floor() as i32..(b.y + b.h).ceil() as i32).step_by(12) {
            row.clear();
            let sample_y = y as f32 + 6. - origin.y;
            row.extend(
                lights
                    .iter()
                    .copied()
                    .filter(|(p, r)| (p.y - sample_y).abs() < *r),
            );
            if row.is_empty() {
                draw_rectangle(
                    b.x,
                    y as f32,
                    b.w,
                    12.,
                    Color::new(0.04, 0.095, 0.28, dark * 0.48),
                );
                continue;
            }
            for x in (b.x.floor() as i32..(b.x + b.w).ceil() as i32).step_by(12) {
                let p = vec2(x as f32 + 6., y as f32 + 6.) - origin;
                let distance = row
                    .iter()
                    .map(|(l, r)| l.distance_squared(p) * 25600. / (r * r))
                    .fold(160. * 160., f32::min)
                    .sqrt();
                let alpha = dark * (0.08 + 0.40 * smooth((distance - 22.) / 138.));
                draw_rectangle(
                    x as f32,
                    y as f32,
                    12.,
                    12.,
                    Color::new(0.04, 0.095, 0.28, alpha),
                );
            }
        }
    }
    tint(0x314661, sky.clouds * 0.22);
    if sky.rain > 0.001 {
        for i in 0..(320. * b.w * b.h / (1280. * 720.)) as usize {
            let n = i as f32;
            let speed = 385. + (n * 71.).rem_euclid(234.);
            let y = (seconds * speed + n * 137.).rem_euclid(b.h + 38.) + b.y - 24.;
            let x = (n * 543.37 - seconds * speed * 0.24).rem_euclid(b.w + 20.) + b.x - 6.;
            let alpha = sky.rain * (0.19 + 0.15 * (n * 2.6).sin());
            draw_line(
                x,
                y,
                x - 3.,
                y + speed * 0.023,
                1.45,
                Color::new(0.8, 0.96, 1., alpha),
            );
            let splash = (seconds * 2.2 + n * 0.137).fract();
            if splash < 0.12 {
                let a = (n * 73.41 + origin.x).rem_euclid(b.w) + b.x;
                let b = (n * 237.4 + origin.y).rem_euclid(b.h) + b.y;
                draw_ellipse_lines(
                    a,
                    b,
                    2. + splash * 44.,
                    1. + splash * 14.,
                    0.,
                    1.,
                    Color::new(0.86, 0.98, 1., alpha * 1.5),
                );
            }
        }
    }
    // 无雨的夜晚，低空有少量萤火。
    let glow = dark * (1. - sky.rain);
    if glow > 0.05 {
        for i in 0..34 {
            let n = i as f32;
            let t = n * 17.3 + seconds;
            let p = origin
                + vec2(
                    284. * (n * 2.42).sin() + 22. * t.sin(),
                    129. * (n * 1.27).cos() + 16. * (t * 0.73).cos(),
                );
            let alpha = glow * (t * 1.6).sin().max(0.);
            draw_circle(p.x, p.y, 7., Color::new(0.74, 1., 0.32, 0.13 * alpha));
            draw_rectangle(p.x - 1., p.y - 1., 3., 3., Color::new(1., 1., 0.56, alpha));
        }
    }
    for &(light, r) in lights {
        let p = origin + light;
        if !crate::viewport::expanded(Rect::new(-360., -360., 2000., 1440.)).contains(p) {
            continue;
        }
        let t = seconds * 8. + light.x;
        let radius = r * (0.58 + 0.22 * dark) + 6. * t.sin() + 3. * (t * 2.4).sin();
        for i in (1..=18).rev() {
            let f = i as f32 / 18.;
            let a = (0.01 + dark * 0.019) * (1. - f * 0.84);
            draw_circle(
                p.x,
                p.y,
                radius * f,
                Color::new(1., 0.81 - 0.45 * f, 0.22, a),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_and_tides() {
        assert_eq!(status(0., false), "春 · 第1天 08:00 晴朗 低潮");
        assert_eq!(status(60., true), "Spring D1 14:00 Rain High");
        assert!(status(160., true).starts_with("Spring D2 00:00"));
        assert_eq!(tide(0.), 0.);
        assert_eq!(tide(60.), 1.);
        for i in 0..720 {
            let t = i as f32;
            assert!(status(t, true).len() <= 30);
            assert!((0.0..=1.0).contains(&tide(t)));
            assert_eq!(tide(t), tide(t + 120.));
        }
    }
}
