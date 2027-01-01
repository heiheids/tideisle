//! 围挡小图集：首次使用时烘焙，游戏中每格只提交一次绘制，预览与实景共用。
//! 画稿以脚底中心为原点，每像素对应世界 2 单位；共边为 [-10, 10)。
use macroquad::prelude::*;

const W: usize = 24;
const H: usize = 40;
const RANCH: usize = 12; // 0..9 为普通围挡，9..12 为打开的门。
const COLS: usize = RANCH + 1;
type Ramp = [u32; 6]; // 轮廓、暗面、背光、主色、亮面、反光
const WOOD: Ramp = [0x351e28, 0x69372b, 0x945032, 0xbc713e, 0xe4a45a, 0xffdb91];
const ROCK: Ramp = [0x282639, 0x48455b, 0x706676, 0x998d90, 0xc5b9ab, 0xf3e6c8];
const IRON: Ramp = [0x171c33, 0x2c3652, 0x495876, 0x637f9b, 0xa0b9cb, 0xe2f5f4];
const ALLOY: Ramp = [0x17253b, 0x25405b, 0x376677, 0x488d95, 0x87dcd2, 0xd8fff0];
const BRASS: Ramp = [0x41232a, 0x763d22, 0xb56b2b, 0xe6a133, 0xffd964, 0xfff4bf];

struct Tile<'a> {
    pixels: &'a mut [u8],
    col: usize,
    row: usize,
}
impl Tile<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        debug_assert!(x >= -12 && x + w <= 12 && y >= -28 && y + h <= 12);
        let [_, r, g, b] = rgb.to_be_bytes();
        for j in y..y + h {
            let start =
                ((self.row * H + (j + 28) as usize) * W * COLS + self.col * W + (x + 12) as usize)
                    * 4;
            for dst in self.pixels[start..start + w as usize * 4].chunks_exact_mut(4) {
                dst.copy_from_slice(&[r, g, b, 255]);
            }
        }
    }
    // 凸边构件：光从左上打下，右侧切暗面，给立柱、门扇与横梁统一厚度。
    fn block(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ramp) {
        self.rect(x, y, w, h, c[0]);
        self.rect(x + 1, y + 1, w - 2, h - 2, c[3]);
        self.rect(x + w - 2, y + 1, 1, h - 2, c[1]);
        self.rect(x + 1, y + 1, w - 2, 1, c[4]);
        self.rect(x + 1, y + 1, 1, 1, c[5]);
    }
    fn post(&mut self, x: i32, foot: i32, h: i32, c: Ramp, gate: bool) {
        let y = foot - h;
        self.block(x - 2, y, 4, h, c);
        self.rect(x - 1, foot - 3, 2, 2, c[2]);
        self.block(x - 2, y - 1, 4, 4, c);
        if gate {
            let trim = if c == ALLOY { ALLOY } else { BRASS };
            self.rect(x - 1, y - 2, 2, 1, trim[4]);
            self.rect(x - 1, y + 1, 2, 1, trim[3]);
            self.rect(x - 1, foot - 4, 2, 1, trim[3]);
        } else if c == ROCK {
            self.rect(x - 1, foot - 5, 2, 1, c[1]);
        }
    }
    fn fence(&mut self, c: Ramp) {
        if c == IRON {
            for x in [-6, -2, 2, 6] {
                self.rect(x - 1, -11, 2, 12, c[0]);
                self.rect(x - 1, -10, 1, 9, c[3]);
                self.rect(x - 2, -11, 3, 2, c[1]);
                self.rect(x - 1, -12, 1, 2, c[5]);
            }
        }
        for y in [-9, -4] {
            self.rect(-10, y, 20, 4, c[0]);
            self.rect(-10, y + 1, 20, 1, c[4]);
            self.rect(-10, y + 2, 20, 1, c[2]);
            for x in [-8, 1, 5] {
                self.rect(x, y + 1, 2, 1, c[3]);
            }
        }
        let posts: &[i32] = if c == ROCK { &[-7, 0, 7] } else { &[-6, 6] };
        for &x in posts {
            self.post(x, 2, 13, c, false);
            for y in [-8, -3] {
                self.rect(x - 1, y, 1, 1, if c == WOOD { IRON[4] } else { c[5] });
            }
        }
    }
    fn wall(&mut self, c: Ramp) {
        self.rect(-10, -14, 20, 16, c[0]);
        if c == WOOD {
            for x in [-10, -6, -2, 2, 6] {
                self.rect(x, -14, 3, 15, c[3]);
                self.rect(x, -13, 1, 12, c[4]);
                self.rect(x + 2, -11, 1, 12, c[2]);
                self.rect(x + 1, -15, 1, 1, c[5]);
                self.rect(x + 1, -9 + (x + 10) / 4 % 3, 1, 2, c[1]);
            }
            for y in [-12, -3] {
                self.rect(-10, y, 20, 3, c[1]);
                self.rect(-10, y, 20, 1, c[4]);
                for x in [-9, -5, -1, 3, 7] {
                    self.rect(x, y + 1, 1, 1, IRON[4]);
                }
            }
        } else if c == ROCK {
            // 错缝石砖；两端的半砖会与下一格合成完整砖块。
            for i in 0..3 {
                let y = -10 + i * 4;
                self.rect(-10, y, 20, 3, c[2]);
                self.rect(-10, y, 20, 1, c[4]);
                for x in [-10, -5, 0, 5] {
                    let x = x + (i % 2) * 2;
                    self.rect(x, y, 1, 3, c[1]);
                    self.rect(x + 1, y + 1, 2.min(9 - x), 1, c[3]);
                }
            }
            for x in [-10, 0] {
                self.block(x, -15, 10, 5, c);
            }
        } else {
            for x in [-10, 0] {
                self.block(x, -14, 10, 16, c);
                self.rect(x + 2, -11, 6, 10, c[1]);
                self.rect(x + 3, -10, 5, 9, c[2]);
                for dx in [2, 7] {
                    for y in [-12, -1] {
                        self.rect(x + dx, y, 1, 1, c[5]);
                    }
                }
                for y in [-8, -6, -4] {
                    self.rect(x + 4, y, 3, 1, c[0]);
                }
            }
            self.rect(-10, -15, 20, 2, c[1]);
            self.rect(-10, -15, 20, 1, c[4]);
        }
    }
    fn gate(&mut self, c: Ramp, open: bool) {
        if !open {
            for x in [-7, 0] {
                self.block(x, -13, 7, 14, c);
                self.rect(x + 3, -11, 1, 10, c[1]);
                if c == WOOD {
                    for i in 0..5 {
                        self.rect(x + 1 + i, if x < 0 { -10 + i } else { -6 - i }, 1, 2, c[4]);
                    }
                } else {
                    for dx in [1, 3, 5] {
                        self.rect(x + dx, -10, 1, 5, c[0]);
                    }
                }
            }
            for y in [-12, -3] {
                self.rect(-7, y, 14, 2, IRON[1]);
                for x in [-6, -2, 1, 5] {
                    self.rect(x, y, 1, 1, IRON[5]);
                }
            }
            self.block(-2, -8, 4, 5, if c == ALLOY { ALLOY } else { BRASS });
            self.rect(0, -6, 1, 2, c[0]);
        }
        for x in [-8, 8] {
            self.post(x, 2, 16, c, true);
        }
    }
    // 纵段是俯视的侧面：背光立面、右侧压边和顶面分别绘制，立柱始终向屏幕上方生长。
    fn side(&mut self, c: Ramp, fence: bool, gate: bool, open: bool) {
        if !open {
            let half = if fence { 2 } else { 4 };
            let top = if fence { -16 } else { -20 };
            self.rect(-half, top, 2 * half, 10 - top, c[0]);
            self.rect(1, top + 1, half - 1, 8 - top, c[1]);
            self.rect(-half + 1, top + 1, half, 8 - top, c[3]);
            self.rect(-half + 1, top + 1, 1, 7 - top, c[4]);
            if !fence {
                for i in 0..5 {
                    let y = top + i * 4;
                    self.rect(-3, y, 4, 1, c[0]);
                    self.rect(-3, y + 1, 4, 1, c[4]);
                    self.rect(-3, y + 1, 1, 1, c[5]);
                    self.rect(1, y + 1, 2, 1, c[2]);
                    if c == IRON || c == ALLOY {
                        self.rect(2, y + 2, 1, 1, c[4]);
                    }
                    if c == WOOD {
                        self.rect(-1, y + 2, 1, 1, c[2]);
                    }
                }
                for y in [0, 4, 8] {
                    self.rect(-3, y, 6, 1, c[1]);
                    if c == ROCK {
                        self.rect(y % 8 / 2 - 1, y + 1, 1, 3.min(9 - y), c[0]);
                    }
                }
                if gate {
                    self.block(-3, -9, 6, 5, if c == ALLOY { ALLOY } else { BRASS });
                    self.rect(-1, -7, 2, 1, c[0]);
                }
            }
        }
        if gate || fence {
            // 侧视开启的近柱压缩高度，保留两门柱之间的可见通道。
            for y in [-6, 10] {
                self.post(0, y, if open { 6 } else { 12 }, c, gate);
            }
        }
    }
}

const ROWS: usize = 2 + 16;
// 复用两张直段的原像素。纵向后臂在横梁背面，前臂在前，中心用同材质柱收口。
fn corner(pixels: &mut [u8], col: usize, mask: usize, c: Ramp) {
    use super::corners::*;
    let row = 2 + mask;
    let fence = col < 3 || col == RANCH;
    for y in 0..H {
        for x in 0..W {
            let offset = (y * W * COLS + col * W + x) * 4;
            let stride = H * W * COLS * 4;
            let horizontal = mask & (if x < 12 { LEFT } else { RIGHT }) != 0;
            let vertical = (mask & UP != 0 && y < 28) || (mask & DOWN != 0 && y >= 18);
            let front = mask & DOWN != 0 && y >= 18;
            let src = if vertical
                && pixels[offset + stride + 3] != 0
                && (front || !horizontal || pixels[offset + 3] == 0)
            {
                offset + stride
            } else if horizontal {
                offset
            } else {
                continue;
            };
            pixels.copy_within(src..src + 4, row * stride + offset);
        }
    }
    let mut tile = Tile { pixels, col, row };
    if fence {
        tile.post(0, 2, 14, c, false);
    } else {
        tile.block(-4, -15, 8, 17, c);
        for y in [-10, -6, -2] {
            tile.rect(-3, y, 6, 1, c[1]);
            tile.rect(-3, y + 1, 5, 1, c[4]);
        }
        tile.block(-4, -16, 8, 5, c);
        if mask & DOWN != 0 {
            for y in [-10, -6, -2] {
                tile.rect(-3, y, 4, 1, c[0]);
                tile.rect(1, y + 1, 2, 1, c[2]);
            }
        }
    }
}

fn raster() -> Vec<u8> {
    let mut pixels = vec![0; W * COLS * H * ROWS * 4];
    for col in 0..COLS {
        let c = match col {
            0 | 3 | 6 | 9 | RANCH => WOOD,
            2 | 4 => ROCK,
            8 | 11 => ALLOY,
            _ => IRON,
        };
        let mut tile = Tile {
            pixels: &mut pixels,
            col,
            row: 0,
        };
        match col {
            0..=2 | RANCH => tile.fence(c),
            3..=5 => tile.wall(c),
            _ => tile.gate(c, col >= 9),
        }
        tile.row = 1;
        tile.side(
            c,
            col < 3 || col == RANCH,
            (6..12).contains(&col),
            (9..12).contains(&col),
        );
        if col < 6 || col == RANCH {
            for mask in 1..16 {
                corner(&mut pixels, col, mask, c);
            }
        }
        if col == RANCH {
            // 和物品图标一致的青色牧场铭牌，横竖段、转角和放置预览共用。
            for row in 0..ROWS {
                let mut tile = Tile {
                    pixels: &mut pixels,
                    col,
                    row,
                };
                tile.block(-4, -11, 8, 8, ALLOY);
                tile.rect(-2, -9, 4, 4, 0x37bda3);
                tile.rect(-1, -8, 2, 2, 0xd6fff0);
            }
        }
    }
    pixels
}

pub fn draw_barrier(id: usize, p: Vec2, vertical: bool, open: bool, tint: Color) {
    draw_joined(id, p, vertical as usize, open, tint);
}

pub fn draw_joined(id: usize, p: Vec2, row: usize, open: bool, tint: Color) {
    let col = match id {
        5 => 0,
        256..=260 => id - 255,
        261..=263 => id - 255 + if open { 3 } else { 0 },
        crate::items::RANCH_FENCE => RANCH,
        _ => return,
    };
    thread_local! {
        static SHEET: Texture2D = {
            let tex=Texture2D::from_rgba8((W*COLS) as u16,(H*ROWS) as u16,&raster());
            tex.set_filter(FilterMode::Nearest);
            tex
        };
    }
    SHEET.with(|tex| {
        draw_texture_ex(
            tex,
            p.x - 24.,
            p.y - 56.,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(48., 80.)),
                source: Some(Rect::new(
                    (col * W) as f32,
                    (row * H) as f32,
                    W as f32,
                    H as f32,
                )),
                ..Default::default()
            },
        )
    });
}

#[test]
fn barriers_join_and_open_gates_leave_a_gap() {
    let pixels = raster();
    let visible = |col: usize, row: usize, x: usize, y: usize| {
        pixels[((row * H + y) * W * COLS + col * W + x) * 4 + 3] > 0
    };
    for col in (0..9).chain([RANCH]) {
        assert!((0..H).any(|y| visible(col, 0, 2, y) && visible(col, 0, 21, y)));
        assert!((0..W).any(|x| visible(col, 1, x, 18) && visible(col, 1, x, 37)));
    }
    // 每种墙/栅栏的四个 L 角都要接到两条边，另外两侧不能有残留墙头。
    for col in (0..6).chain([RANCH]) {
        for mask in [5, 6, 9, 10] {
            let row = 2 + mask;
            for (x, bit) in [(2, 1), (21, 2)] {
                assert_eq!((0..H).any(|y| visible(col, row, x, y)), mask & bit != 0);
            }
            assert_eq!(visible(col, row, 12, 9), mask & 4 != 0);
            assert_eq!(visible(col, row, 12, 37), mask & 8 != 0);
        }
    }
    for col in 9..12 {
        assert!((0..H).all(|y| !visible(col, 0, 12, y)));
        assert!((0..W).all(|x| !visible(col, 1, x, 28)));
    }
}
