//! 极品上钩时仅在本机演出。画面在 HUD 合成前取样，PNG 不进入联机快照。
use crate::{
    Game,
    fishing::{self, Trophy},
    ocean_zone,
    ui::{GOLD, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
use std::{f32::consts::TAU, path::Path};

#[cfg(windows)]
fn stamp() -> String {
    let mut t = windows_sys::Win32::Foundation::SYSTEMTIME::default();
    // SAFETY: 指针在同步调用期间有效，函数不保留指针。
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    format!(
        "{:04}.{:02}.{:02}   {:02}:{:02}:{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}
#[cfg(target_os = "macos")]
fn stamp() -> String {
    // macOS 使用当前系统时区和夏令时。只在上钩时取一次，不在绘制时重新计时。
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as libc::time_t;
    local_stamp(now).unwrap_or_else(|| format!("UTC +{now}s"))
}

#[cfg(target_os = "macos")]
fn local_stamp(seconds: libc::time_t) -> Option<String> {
    let mut calendar = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: localtime_r 在成功时完整初始化调用方提供的 tm，不保留指针。
    let t = unsafe {
        if libc::localtime_r(&seconds, calendar.as_mut_ptr()).is_null() {
            return None;
        }
        calendar.assume_init()
    };
    Some(format!(
        "{:04}.{:02}.{:02}   {:02}:{:02}:{:02}",
        t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec
    ))
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn trophy_time_matches_mac_local_calendar() {
    for seconds in [0, 1_709_164_800, 1_720_000_000, 1_798_275_982] {
        let date = std::process::Command::new("/bin/date")
            .args(["-r", &seconds.to_string(), "+%Y.%m.%d   %H:%M:%S"])
            .output()
            .unwrap();
        assert!(date.status.success());
        assert_eq!(local_stamp(seconds).unwrap(), String::from_utf8(date.stdout).unwrap().trim());
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn stamp() -> String {
    format!(
        "UTC +{}s",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    )
}

// Macroquad 在 Windows 读回的帧缓冲自下向上，透明通道并非屏幕亮度的一部分。
fn encode(frame: Image) -> ::image::ImageResult<Vec<u8>> {
    use ::image::{ColorType, ImageEncoder, codecs::png::PngEncoder};
    let (w, h) = (frame.width as u32, frame.height as u32);
    if w == 0 || h == 0 {
        return Err(std::io::Error::other("No drawable for photo").into());
    }
    let mut rgb = Vec::with_capacity(w as usize * h as usize * 3);
    for row in frame.bytes.chunks_exact(w as usize * 4).rev() {
        for pixel in row.as_chunks::<4>().0 {
            rgb.extend_from_slice(&pixel[..3]);
        }
    }
    let mut bytes = vec![];
    PngEncoder::new(&mut bytes).write_image(&rgb, w, h, ColorType::Rgb8)?;
    Ok(bytes)
}

#[derive(Default)]
pub struct Celebration {
    seen: Option<u32>,
    date: String,
    taken: bool,
}

pub fn raising(g: &Game) -> bool {
    g.trophy
        .is_some_and(|(start, _)| (0.0..3.6).contains(&(g.data.time - start)))
        && !g.data.spirit
        && g.work.is_none()
        && !g.line.active()
}

impl Celebration {
    pub fn start(&mut self, g: &Game) -> bool {
        let Some((start, _)) = g.trophy else {
            return false;
        };
        if self.seen == Some(start.to_bits()) || !raising(g) {
            return false;
        }
        self.seen = Some(start.to_bits());
        self.date = stamp();
        self.taken = false;
        true
    }
    /// 拍照前即使玩家切换菜单也至少合成一帧完整举鱼画面。后续播放不锁操作。
    pub fn draw(&mut self, g: &Game, u: &Ui, dir: &Path, preview: bool) -> bool {
        let Some((start, fish)) = g.trophy else {
            return false;
        };
        if self.seen != Some(start.to_bits()) || !raising(g) {
            return false;
        }
        // 首帧即举至头顶，避免快速再次抛竿或切换存档时漏拍。
        let age = g.data.time - start + 0.4;
        let center = g.origin() + g.data.player;
        draw_fish(u, fish, center, age);
        self.caption(g, u, fish, start);
        if self.taken || screen_width() < 1. || screen_height() < 1. {
            return false;
        }
        self.taken = true;
        let Ok(bytes) = encode(get_screen_data()) else {
            return true;
        };
        if preview {
            std::fs::write("legendary.png", bytes).is_err()
        } else {
            crate::save::album::store(dir, g.data.id, &bytes).is_err()
        }
    }
    fn caption(&self, g: &Game, u: &Ui, f: Trophy, t: f32) {
        let zone = if f.id < 126 {
            u.tr("淡水", "Freshwater")
        } else {
            ocean_zone::name(ocean_zone::at(&g.data.world, f.p), u.en)
        };
        let name = fishing::name(f.id, u.en);
        let label = if f.best {
            u.tr("极品  /  个人新纪录", "LEGENDARY  /  PERSONAL BEST")
        } else {
            u.tr("极品钓获", "LEGENDARY CATCH")
        };
        let minutes = ((t + 80.) * 6.) as u64;
        let clock = format!(
            "{} {}  {:02}:{:02}",
            u.tr("岛历", "Day"),
            minutes / 1440 + 1,
            minutes / 60 % 24,
            minutes % 60
        );
        let y = 447.;
        u.boxy(Rect::new(362., y - 1., 556., 145.), 0x102c40);
        for side in [-1., 1.] {
            draw_rectangle(
                640. + side * 185. - 62.,
                y + 24.,
                124.,
                2.,
                Color::from_hex(0x966e40),
            );
            draw_poly(
                640. + side * 119.,
                y + 25.,
                4,
                4.,
                0.,
                Color::from_hex(GOLD),
            );
        }
        u.text(label, vec2(640., y + 25.), 17, GOLD, 220.);
        u.text(name, vec2(577., y + 60.), 32, PAPER, 350.);
        u.text(
            &format!("{:.1} cm", f.mm as f32 / 10.),
            vec2(825., y + 60.),
            28,
            GOLD,
            138.,
        );
        draw_rectangle(385., y + 83., 510., 1., Color::from_hex(0x426575));
        let who = format!("{}  {}", u.tr("钓手", "Angler"), g.data.name);
        u.text(&who, vec2(517., y + 101.), 18, MINT, 260.);
        u.text(zone, vec2(778., y + 101.), 18, MINT, 216.);
        u.text(&self.date, vec2(517., y + 126.), 16, 0xbbd6e2, 260.);
        u.text(&clock, vec2(778., y + 126.), 16, 0xbbd6e2, 220.);
    }
}

fn draw_fish(u: &Ui, fish: Trophy, feet: Vec2, t: f32) {
    let rise = 1. + 0.08 * (6. * t).sin();
    let p = feet - vec2(0., 166. + (t * 4.).sin() * 3.);
    let palette = [
        0xff757f, 0xffb650, 0xffec91, 0x8af7a3, 0x54f4fc, 0x77a8ff, 0xcd96ff, 0xff89d6,
    ];
    for i in 0..32 {
        let dir = Vec2::from_angle(i as f32 * TAU / 32. + t * 0.33);
        // 将向下的光束和星芒收在鱼与发梢之间，纪念照不遮脸。
        let limit = 83. / dir.y.max(0.1);
        let len = (if i % 2 == 0 { 134_f32 } else { 94. }).min(limit / rise);
        let mut color = Color::from_hex(palette[(i / 4 + (t * 3.) as usize) % 8]);
        color.a = 0.38;
        draw_triangle(
            p,
            p + (dir - dir.perp() * 0.055) * len * rise,
            p + (dir + dir.perp() * 0.055) * len * rise,
            color,
        );
        let phase = (i as f32 * 0.618 + t * 0.6).fract();
        let q = p + dir * (55. + phase * 104.).min(limit - 6.);
        let r = 6. * (phase * TAU * 0.5).sin();
        color.a = 0.94;
        draw_rectangle(q.x - r, q.y - 1., 2. * r, 2., color);
        draw_rectangle(q.x - 1., q.y - r * 1.45, 2., r * 2.9, WHITE);
    }
    // 鱼独立悬浮；手臂只在角色贴图中出现，不在特效层追加肢体。
    let size = 122. + rise * 68.;
    let q = p - Vec2::splat(size * 0.5);
    for i in 0..=8 {
        let (delta, tint) = if i == 8 {
            (Vec2::ZERO, WHITE)
        } else {
            (
                Vec2::from_angle(i as f32 * TAU / 8.) * 3.,
                Color::from_hex(palette[(i + (t * 7.) as usize) % 8]),
            )
        };
        draw_texture_ex(
            u.icons,
            q.x + delta.x,
            q.y + delta.y,
            tint,
            DrawTextureParams {
                source: Some(crate::ui::source(fish.id)),
                dest_size: Some(Vec2::splat(size)),
                rotation: 0.045 * (t * 5.).sin(),
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upright_opaque_png() {
        let frame = Image {
            width: 1,
            height: 2,
            bytes: vec![0, 0, 255, 0, 255, 0, 0, 128],
        };
        let png = encode(frame).unwrap();
        assert_eq!(
            ::image::load_from_memory(&png)
                .unwrap()
                .into_rgb8()
                .into_raw(),
            [255, 0, 0, 0, 0, 255]
        );
    }
    #[test]
    fn unavailable_drawable_does_not_panic() {
        let empty = Image { width: 0, height: 0, bytes: vec![] };
        let path = std::env::temp_dir().join(format!("no-drawable-{}.png", getrandom::u64().unwrap()));
        std::fs::write(&path, b"previous").unwrap();
        empty.export_png(path.to_str().unwrap());
        assert_eq!(std::fs::read(&path).unwrap(), b"previous");
        std::fs::remove_file(path).unwrap();
        assert!(encode(empty).is_err());
    }

    #[test]
    fn duplicate_network_snapshots_only_play_once() {
        let mut g = Game::default();
        let mut c = Celebration::default();
        let fish = Trophy {
            id: 124,
            mm: 2400,
            p: Vec2::ZERO,
            best: true,
        };
        g.trophy = Some((g.data.time, fish));
        assert!(c.start(&g));
        assert!(!c.start(&g));
        g.data.time += 8.;
        assert!(!raising(&g));
        g.trophy = Some((g.data.time, fish));
        assert!(c.start(&g));
    }
}
