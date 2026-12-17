//! 岛屿的群系与海岸轮廓。旧存档使用原圆岛，避免改变既有建筑的地基。
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Debug)]
pub enum Biome {
    #[default]
    Meadow,
    Dune,
    Mangrove,
    Caldera,
    Cedar,
    Snow,
    Grove,
}
/// 生成与导航使用完整列表；旧四列图集仍按 TYPES 寻址。
pub const ALL: [Biome; 6] = [Dune, Mangrove, Caldera, Cedar, Snow, Grove];
use Biome::*;
pub const TYPES: [Biome; 4] = [Dune, Mangrove, Caldera, Cedar];
impl Biome {
    pub fn art(self) -> Option<usize> {
        let legacy = match self {
            Snow => Cedar,
            Grove => Mangrove,
            b => b,
        };
        TYPES.iter().position(|&b| b == legacy).map(|i| 320 + i * 4)
    }
    pub fn name(self, en: bool) -> &'static str {
        let names = match self {
            Meadow => ["常青海岸", "Green coast"],
            Dune => ["沙丘岛", "Dune isle"],
            Mangrove => ["红树林", "Mangroves"],
            Caldera => ["火山岛", "Volcanic isle"],
            Snow => ["霜雪群峰", "Frost peaks"],
            Grove => ["樱枫彩林", "Petal grove"],
            Cedar => ["雾杉林", "Mist cedar"],
        };
        names[en as usize]
    }
    pub fn palette(self) -> [u32; 2] {
        match self {
            Meadow => [0x47ad8b, 0x37a085],
            Dune => [0xffd485, 0xd98e4c],
            Mangrove => [0x50be8c, 0x186350],
            Caldera => [0x825063, 0xed6946],
            Snow => [0xeffbff, 0x8cb7eb],
            Grove => [0xffb7bb, 0xce5443],
            Cedar => [0x87c8c8, 0x34678b],
        }
    }
    pub fn code(self, ore: usize) -> usize {
        match self {
            Meadow => ore,
            Dune => 21,
            Mangrove => 22,
            Caldera => 23,
            Cedar => 24,
            Snow => 25,
            Grove => 26,
        }
    }
}
impl crate::world::Isle {
    pub fn title(&self, en: bool) -> &'static str {
        let names = match self.special() {
            1 => ["蛇岛", "Serpent isle"],
            2 => ["森林岛", "Wildwood"],
            3 => ["冰山岛", "Iceberg isle"],
            _ if self.variant() == 0 => return self.biome.name(en),
            _ => match self.biome {
                Dune => ["赤金沙丘", "Amber dunes"],
                Mangrove => ["碧潮红树林", "Tidal mangroves"],
                Caldera => ["紫晶火山", "Amethyst caldera"],
                Cedar => ["青苔杉林", "Moss cedar"],
                Snow => ["蓝冰雪峰", "Glacier peaks"],
                Grove => ["绯樱枫林", "Cherry grove"],
                Meadow => return self.biome.name(en),
            },
        };
        names[en as usize]
    }
    /// 仅用于烘焙，不改变矿石 ID、遗迹或旧档群系值。
    pub fn surface(&self) -> usize {
        let base = self.biome.code(self.ore);
        match self.special() {
            1..=3 => 40 + self.special() as usize,
            _ if self.biome != Meadow && self.variant() != 0 => base + 10,
            _ => base,
        }
    }
    pub fn colors(&self) -> [u32; 2] {
        match self.surface() {
            31 => [0xffbc67, 0xc86437],
            32 => [0x69cda9, 0x187474],
            33 => [0x9d79b5, 0xe87999],
            34 => [0x9bcc9b, 0x326761],
            35 => [0xd2f3ff, 0x5295cd],
            36 => [0xffc8d2, 0xcf718e],
            41 => [0xe2c0ff, 0x9836a6],
            42 => [0x90f578, 0x175936],
            43 => [0x9af8ff, 0x3bccec],
            _ => self.biome.palette(),
        }
    }
}
/// 半径上界 1.16r。低频控制岛形，高频控制岬角，三处地形采样共用。
pub fn coast(b: Biome, phase: f32, r: f32, delta: Vec2) -> f32 {
    let dist = delta.length();
    if b == Meadow {
        return dist - r;
    }
    let t = delta.y.atan2(delta.x) + phase;
    let wave = match b {
        Dune => 0.80 + 0.23 * (2. * t).cos() + 0.083 * (3. * t + phase).sin(),
        Mangrove => {
            0.77 + 0.17 * (5. * t).sin() + 0.12 * (3. * t + phase).cos() + 0.07 * (8. * t).sin()
        }
        Caldera => 0.92 + 0.10 * (3. * t).cos() + 0.054 * (7. * t + phase).sin(),
        Cedar => {
            0.79 + 0.15 * (2. * t).sin() + 0.12 * (4. * t + phase).sin() + 0.05 * (9. * t).cos()
        }
        Snow => {
            0.82 + 0.17 * (2. * t).cos() + 0.10 * (6. * t + phase).cos() + 0.05 * (11. * t).sin()
        }
        Grove => 0.86 + 0.16 * (3. * t + phase).sin() + 0.09 * (5. * t).cos(),
        Meadow => unreachable!(),
    };
    dist - r * wave.clamp(0.48, 1.13) - ((13. * t + phase).sin() + (19. * t).cos()) * r * 0.015
}
