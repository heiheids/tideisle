//! 屏幕、相机和鼠标共用同一变换。菜单仍以 1280×720 安全区居中，
//! 多出来的区域用于绘制真实的世界，而不是拉伸像素或给窗体补黑边。
use macroquad::prelude::*;
use std::cell::Cell;

pub const DESIGN: Vec2 = vec2(1280., 720.);
const LIMIT: Vec2 = vec2(3840., 2160.);
const RANGE: [f32; 3] = [1., 1.25, 1.5];
thread_local! { static FRAME: Cell<Rect> = const { Cell::new(Rect::new(0.,0.,1280.,720.)) }; }

// 名牌锚点跟随世界，文字尺寸跟随当前界面。离线预览默认沿用原相机。
thread_local! { static LABELS: Cell<Option<Rect>> = const { Cell::new(None) }; }
pub fn annotations(draw: impl FnOnce(f32)) {
    let world = bounds();
    let Some(ui) = LABELS.get().filter(|v| *v != world) else {
        draw(1.);
        return;
    };
    FRAME.set(ui);
    set_camera(&camera(ui));
    draw(ui.w / world.w);
    FRAME.set(world);
    set_camera(&camera(world));
}

pub fn bounds() -> Rect {
    FRAME.get()
}
/// 直接绘到窗口时 Macroquad 已在矩阵中翻转 Y，不能再用纹理相机负缩放。
pub fn camera(rect: Rect) -> Camera2D {
    let mut cam = Camera2D::from_display_rect(rect);
    cam.zoom.y = cam.zoom.y.abs();
    cam
}
pub fn corner() -> Vec2 {
    let b = bounds();
    vec2(b.x, b.y)
}
/// 局部 HUD 仍可使用自己的原点，命中测试用相反的平移量。
pub fn at_corner(draw: impl FnOnce()) {
    let b = bounds();
    if b.x == 0. && b.y == 0. {
        draw();
        return;
    }
    set_camera(&camera(Rect::new(0., 0., b.w, b.h)));
    draw();
    set_camera(&camera(b));
}
pub fn centered(size: Vec2) -> Rect {
    let size = if size.is_finite() {
        size.clamp(DESIGN, LIMIT * RANGE[2])
    } else {
        DESIGN
    };
    let start = (DESIGN - size) * 0.5;
    Rect::new(start.x, start.y, size.x, size.y)
}
/// 把旧的可见性粗裁剪框随视野同步扩展，保留精灵越界余量。
pub fn expanded(mut r: Rect) -> Rect {
    let b = bounds();
    r.x += b.x;
    r.y += b.y;
    r.w += b.w - DESIGN.x;
    r.h += b.h - DESIGN.y;
    r
}
pub fn veil(color: Color) {
    let r = bounds();
    draw_rectangle(r.x, r.y, r.w, r.h, color);
}

pub struct View {
    pub size: Vec2,
    actual: Vec2,
}
impl View {
    fn for_size(actual: Vec2) -> Self {
        let actual = actual.max(Vec2::ONE);
        let fit = (actual / DESIGN).min_element();
        // 高分屏适度扩大视距，同时保证 4K 下文字不至于过小。
        // 手机像素密度不代表物理尺寸，保留按钮与屏高之比。
        let zoom = if cfg!(target_os = "android") {
            1.
        } else {
            fit.sqrt().clamp(1., 1.25)
        };
        let size = (actual * (zoom / fit)).clamp(DESIGN, LIMIT);
        Self { size, actual }
    }
    pub fn new() -> Self {
        let view = Self::for_size(vec2(screen_width(), screen_height()));
        FRAME.set(centered(view.size));
        LABELS.set(None);
        view
    }
    /// 放大的是可见矩形，输入、地形分块、绘制共用同一范围，勿改变实体和攻击半径。
    pub fn world(mut self, level: u8) -> Self {
        self.size *= RANGE[usize::from(level.min(2))];
        self
    }
    /// UI 以完整容纳 1280×720 面板为最大档，不跟随世界缩放。
    pub fn interface(&self, level: u8) -> Self {
        let fit = (self.actual / DESIGN).min_element();
        let factor = [0.76, 0.88, 1.][usize::from(level.min(2))];
        let ui = Self {
            actual: self.actual,
            size: (self.actual / (fit * factor)).clamp(DESIGN, LIMIT),
        };
        FRAME.set(centered(ui.size));
        LABELS.set(Some(bounds()));
        ui
    }
    pub fn activate(&self) {
        FRAME.set(centered(self.size));
        set_camera(&camera(bounds()));
    }
    /// 以屏幕中心为不动点，把触控或鼠标指向的 UI 像素还原为世界相机坐标。
    pub fn convert(&self, p: Vec2, target: &View) -> Vec2 {
        DESIGN * 0.5 + (p - DESIGN * 0.5) * target.size / self.size
    }
    pub fn project(&self, p: Vec2) -> Vec2 {
        (p / self.actual - Vec2::splat(0.5)) * self.size + DESIGN * 0.5
    }
}
#[test]
fn all_resolutions_fill_and_point_at_same_world() {
    for &(w, h) in crate::input::SIZES {
        let a = vec2(w as f32, h as f32);
        let v = View::for_size(a);
        let b = centered(v.size);
        assert!((v.size.x / v.size.y - a.x / a.y).abs() < 0.001);
        assert!(v.project(a * 0.5).distance(DESIGN * 0.5) < 0.001);
        assert!(v.project(Vec2::ZERO).distance(vec2(b.x, b.y)) < 0.001);
        assert!(v.project(a).distance(vec2(b.x + b.w, b.y + b.h)) < 0.001);
        assert!(v.size.cmpge(DESIGN).all());
        use macroquad::camera::Camera;
        let matrix = camera(b).matrix();
        for p in [Vec2::ZERO, a, a * vec2(0.2, 0.7)] {
            let ndc = matrix.transform_point3(v.project(p).extend(0.)).truncate();
            let pixel = (ndc * vec2(0.5, -0.5) + Vec2::splat(0.5)) * a;
            assert!(pixel.distance(p) < 0.002);
        }
        if w > 1280 || h > 720 {
            assert!(v.size != DESIGN);
        }
    }
    assert!(View::for_size(Vec2::ZERO).size.is_finite());
}

#[test]
fn three_ui_sizes_preserve_world_target_and_screen_edges() {
    for &(w, h) in crate::input::SIZES {
        let a = vec2(w as f32, h as f32);
        let world = View::for_size(a);
        let mut height = 0.;
        for level in 0..3 {
            let ui = world.interface(level);
            let pixels = crate::hud::cell(0).h * a.y / ui.size.y;
            assert!(pixels > height);
            height = pixels;
            for p in [Vec2::ZERO, a * 0.25, a * 0.73, a] {
                assert!(ui.convert(ui.project(p), &world).distance(world.project(p)) < 0.001);
            }
            for i in 0..8 {
                let c = crate::hud::cell(i).center();
                assert!(bounds().contains(c));
                assert!(crate::hud::cell(i).contains(world.convert(ui.convert(c, &world), &ui)));
            }
        }
    }
    FRAME.set(centered(DESIGN));
}

#[test]
fn world_zoom_preserves_ui_and_clicks_at_all_resolutions() {
    for &(w, h) in crate::input::SIZES {
        let pixels = vec2(w as f32, h as f32);
        let base = View::for_size(pixels);
        for (level, factor) in [1., 1.25, 1.5].into_iter().enumerate() {
            let world = View::for_size(pixels).world(level as u8);
            assert_eq!(world.size, base.size * factor);
            assert_eq!(centered(world.size).size(), world.size);
            for ui_level in 0..3 {
                let ui = world.interface(ui_level);
                assert_eq!(ui.size, base.interface(ui_level).size);
                for point in [Vec2::ZERO, pixels, pixels * vec2(0.14, 0.87), pixels * 0.5] {
                    assert!(
                        ui.convert(ui.project(point), &world)
                            .distance(world.project(point))
                            < 0.002
                    );
                }
            }
        }
    }
    FRAME.set(centered(DESIGN));
    LABELS.set(None);
}
