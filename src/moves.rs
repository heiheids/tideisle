//! 敌人的行动表。三种常规招式与第四段可打断的绝招，范围预警和结算使用同一半径。
use crate::biome::Biome;
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Action {
    Bite,
    Rush,
    Venom,
    Quake,
    Drain,
    Scorch,
    Rend,
    Frost,
    Spit,
    Leap,
}
use Action::*;
pub struct Pattern {
    pub actions: [Action; 4],
    pub ultimate: [&'static str; 2],
    pub radius: f32,
    pub cast: f32,
    pub power: f32,
    raid: bool,
}
impl Pattern {
    /// 战斗和战前情报共用前摇规则，避免外圈仍显示基础读条。
    pub fn windup(&self, rank: u8, level: u8) -> f32 {
        if rank == 2 && level == 12 && !self.raid {
            0.1
        } else {
            self.cast
        }
    }
}
pub fn centered(kind: usize) -> bool {
    matches!(kind, 10 | 23)
}
pub fn pattern(kind: usize, b: Biome) -> Pattern {
    use Biome::*;
    let (actions, ultimate, radius, cast, power) = match (kind, b) {
        (22, _) => (
            [Rush, Venom, Rend, Venom],
            ["孵巢毒雨", "Brood rain"],
            112.,
            0.88,
            43.,
        ),
        (23, _) => (
            [Leap, Drain, Rend, Quake],
            ["万骨丧钟", "Bone toll"],
            163.,
            1.16,
            51.,
        ),
        (24, _) => (
            [Spit, Frost, Leap, Frost],
            ["潮汐极光", "Tide aurora"],
            129.,
            0.98,
            46.,
        ),
        (5, Dune) => (
            [Rend, Venom, Rush, Venom],
            ["金蝎尾针", "Stinger"],
            61.,
            0.72,
            14.,
        ),
        (6, Dune) => (
            [Venom, Spit, Bite, Rush],
            ["流沙突袭", "Sand rush"],
            68.,
            0.66,
            18.,
        ),
        (5, Mangrove) => (
            [Bite, Rush, Rend, Drain],
            ["翻江", "Death roll"],
            74.,
            0.90,
            19.,
        ),
        (6, Mangrove) => (
            [Rend, Quake, Rush, Quake],
            ["裂壳震波", "Shell quake"],
            88.,
            1.12,
            22.,
        ),
        (5, Caldera) => (
            [Scorch, Rush, Bite, Quake],
            ["熔岩践踏", "Lava stomp"],
            95.,
            0.95,
            23.,
        ),
        (6, Caldera) => (
            [Venom, Scorch, Spit, Scorch],
            ["炎狱", "Flare"],
            79.,
            0.87,
            21.,
        ),
        (5, Cedar) => (
            [Bite, Frost, Leap, Rend],
            ["寒牙撕咬", "Frost fang"],
            63.,
            0.70,
            20.,
        ),
        (6, Cedar) => (
            [Rend, Rush, Quake, Frost],
            ["极寒咆哮", "Polar roar"],
            102.,
            1.11,
            25.,
        ),
        (5, Snow) => (
            [Leap, Bite, Rush, Frost],
            ["霜牙封步", "Rime fang"],
            70.,
            0.78,
            18.,
        ),
        (6, Snow) => (
            [Frost, Rend, Rush, Quake],
            ["雪崩重击", "Avalanche"],
            96.,
            1.05,
            25.,
        ),
        (8, Snow) => (
            [Frost, Leap, Bite, Rend],
            ["极夜裂爪", "Polar rend"],
            72.,
            0.68,
            22.,
        ),
        (10, Snow) => (
            [Frost, Rush, Quake, Frost],
            ["冰川崩解", "Glacier break"],
            102.,
            1.24,
            30.,
        ),
        (5, Grove) => (
            [Rush, Rend, Bite, Venom],
            ["枫毒噬咬", "Maple venom"],
            75.,
            0.85,
            17.,
        ),
        (6, Grove) => (
            [Spit, Rush, Rend, Quake],
            ["樱壳震荡", "Petal shock"],
            84.,
            1.04,
            21.,
        ),
        (8, Grove) => (
            [Drain, Leap, Rend, Venom],
            ["暮色花粉", "Dusk pollen"],
            73.,
            0.75,
            18.,
        ),
        (11, Grove) => (
            [Spit, Venom, Leap, Drain],
            ["万花归潮", "Bloom tide"],
            91.,
            1.08,
            22.,
        ),
        (5, _) => (
            [Bite, Rush, Quake, Rush],
            ["蛮横冲撞", "Stampede"],
            67.,
            0.87,
            18.,
        ),
        (6, _) => (
            [Venom, Bite, Spit, Venom],
            ["毒雾", "Venom mist"],
            71.,
            0.82,
            13.,
        ),
        (7, _) => (
            [Bite, Leap, Rend, Leap],
            ["撕裂扑击", "Wild pounce"],
            64.,
            0.74,
            20.,
        ),
        (8, _) => (
            [Rend, Drain, Leap, Rush],
            ["暗夜突袭", "Nightfall"],
            78.,
            0.6,
            23.,
        ),
        (10, _) => (
            [Quake, Rush, Spit, Quake],
            ["地脉崩裂", "Fault line"],
            94.,
            1.30,
            34.,
        ),
        (11, _) => (
            [Drain, Leap, Venom, Drain],
            ["沼泽吞噬", "Bog maw"],
            80.,
            1.05,
            19.,
        ),
        _ => (
            [Scorch, Spit, Rush, Scorch],
            ["熔心喷发", "Eruption"],
            66.,
            0.92,
            26.,
        ),
    };
    Pattern {
        actions,
        ultimate,
        radius,
        cast,
        power,
        raid: kind >= 22,
    }
}
impl Action {
    pub fn reach(self) -> f32 {
        match self {
            Bite | Rend => 42.,
            Rush => 145.,
            Venom => 66.,
            Quake => 88.,
            Drain => 83.,
            Scorch => 121.,
            Frost => 112.,
            Spit => 235.,
            Leap => 176.,
        }
    }
    pub fn scale(self) -> f32 {
        match self {
            Bite => 1.,
            Rend => 1.16,
            Rush => 1.06,
            Venom => 0.8,
            Quake => 1.18,
            Drain => 0.87,
            Scorch => 0.94,
            Frost => 0.84,
            Spit => 0.75,
            Leap => 1.09,
        }
    }
    pub fn apply(self, s: &mut crate::food::Stats, big: bool) {
        let k = if big { 2. } else { 1. };
        match self {
            Venom => s.venom = s.venom.max(7. * k),
            Drain => s.hunger = (s.hunger - 6. * k).max(0.),
            Scorch => s.thirst = (s.thirst - 8. * k).max(0.),
            Frost => s.cold = s.cold.max(1.1 * k),
            _ => (),
        }
    }
}
#[test]
fn all_patterns_offer_three_attacks_and_a_tell() {
    for biome in crate::biome::ALL.into_iter().chain([Biome::Meadow]) {
        for kind in [5, 6, 7, 8, 10, 11, 12] {
            let p = pattern(kind, biome);
            for i in 0..3 {
                assert!(!p.actions[..i].contains(&p.actions[i]));
            }
            assert!(p.cast >= 0.55 && p.power > 0.);
        }
    }
}

/// 地图与首领战界面共用同一套招式名称。
pub fn label(a: Action, en: bool) -> &'static str {
    use Action::*;
    let names = match a {
        Bite => ["撕咬", "Bite"],
        Rush => ["突进", "Rush"],
        Venom => ["施毒", "Venom"],
        Quake => ["震地", "Quake"],
        Drain => ["饥饿", "Drain"],
        Scorch => ["灼热", "Scorch"],
        Rend => ["撕裂", "Rend"],
        Frost => ["霜冻", "Frost"],
        Spit => ["喷吐", "Spit"],
        Leap => ["跃扑", "Leap"],
    };
    names[en as usize]
}
