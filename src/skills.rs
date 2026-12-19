//! 技能表同时驱动判定、特效和说明。距离是世界逻辑单位，与窗口和屏幕缩放无关。
//! 这里只描述一次出手；地形遮挡、目标去重、冷却计时均由房主处理。
use crate::{gear, items::Stack};
use macroquad::prelude::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Arc,
    Line,
    Circle,
    Fan,
}

#[derive(Debug, Clone, Copy)]
pub struct Skill {
    pub shape: Shape,
    pub reach: f32,
    /// 扇形或多束散射的半角（弧度）。
    pub half: f32,
    /// 直线或每条射线的半宽，不包含怪物碰撞半径。
    pub width: f32,
    pub rays: usize,
    /// 近战为整次出手上限；远程为每束上限，不含词条追加的目标。
    pub targets: usize,
    pub mult: f32,
    pub cd: f32,
    names: [&'static str; 2],
    heavy: bool,
    /// 与真实技能共用的当前区域目标修正。
    /// 附加效果按 gear 的词条分组排列；是否有附加效果与出手时钟无关。
    traits: &'static [(Effect, u8)],
}

#[derive(Debug, Clone, Copy)]
enum Effect {
    Chain,
    Chill,
    Nova,
    Stun,
    Leech,
    Push,
    Blast,
    Crit,
    Pierce,
}

fn base(shape: Shape, reach: f32, angle: f32, width: f32, rays: usize) -> Skill {
    Skill {
        shape,
        reach,
        half: angle.to_radians() / 2.,
        width,
        rays,
        targets: 1,
        mult: 1.,
        cd: 0.,
        names: ["普攻", "Attack"],
        heavy: false,
        traits: &[],
    }
}
fn arc(reach: f32, degrees: f32) -> Skill {
    base(Shape::Arc, reach, degrees, 0., 1)
}
fn line(reach: f32, width: f32) -> Skill {
    base(Shape::Line, reach, 0., width, 1)
}
fn circle(radius: f32) -> Skill {
    base(Shape::Circle, radius, 360., 0., 1)
}
fn fan(rays: usize, degrees: f32, width: f32) -> Skill {
    base(Shape::Fan, f32::INFINITY, degrees, width, rays)
}

impl Skill {
    fn heavy(
        self,
        names: [&'static str; 2],
        targets: usize,
        mult: f32,
        cd: f32,
        traits: &'static [(Effect, u8)],
    ) -> Self {
        Self {
            names,
            targets,
            mult,
            cd,
            traits,
            heavy: true,
            ..self
        }
    }

    /// 普攻与重击都受轻盈影响，但只有重击技能受 1～5 秒冷却限制。
    pub fn cooldown(&self, load: &gear::Loadout) -> f32 {
        let delay = load.delay(self.cd);
        if self.heavy {
            delay.clamp(1., 5.)
        } else {
            delay
        }
    }

    /// 合并时保留更高等阶，不叠加同名效果，也不写回装备。
    pub fn imbue(&self, elements: &mut [u8; 3], procs: &mut [u8; 6]) {
        for &(effect, rank) in self.traits {
            let i = effect as usize;
            let slot = if i < elements.len() {
                &mut elements[i]
            } else {
                &mut procs[i - elements.len()]
            };
            *slot = (*slot).max(rank);
        }
    }

    /// 散射每束等角分布，奇数束的中间一束严格沿瞄准方向。
    pub fn ray(&self, dir: Vec2, i: usize) -> Vec2 {
        let axis = dir.try_normalize().unwrap_or(Vec2::X);
        if self.rays == 1 {
            return axis;
        }
        let step = 2. * i as f32 / (self.rays - 1) as f32 - 1.;
        axis.rotate(Vec2::from_angle(step * self.half))
    }

    /// 近战按目标中心判定。弓另由结算层逐束检查碰撞圆和各自的遮挡终点；
    /// 这里的 Fan 也按离散射线判断，束间空隙不是连续扇形伤害。
    pub fn hit(&self, dir: Vec2, delta: Vec2) -> bool {
        if !dir.is_finite() || !delta.is_finite() {
            return false;
        }
        match self.shape {
            Shape::Circle => delta.length_squared() <= self.reach * self.reach,
            Shape::Arc => {
                let len = delta.length();
                len <= self.reach && delta.dot(self.ray(dir, 0)) >= len * self.half.cos() - 0.0001
            }
            Shape::Line | Shape::Fan => (0..self.rays).any(|i| {
                let ray = self.ray(dir, i);
                (0.0..=self.reach).contains(&delta.dot(ray))
                    && delta.perp_dot(ray).abs() <= self.width
            }),
        }
    }

    pub fn name(&self, en: bool) -> &'static str {
        self.names[en as usize]
    }

    /// 三座大地牢共用的群攻增幅；射击仍逐束计算。
    pub fn in_raid(mut self) -> Self {
        self.targets = self.targets.max(if self.heavy { 24 } else { 12 });
        self
    }

    pub fn description(&self, en: bool) -> String {
        let reach = self.reach;
        let angle = (self.half.to_degrees() * 2.).round();
        let width = self.width * 2.;
        let n = self.targets;
        let rays = self.rays;
        match (self.shape, en) {
            (Shape::Arc, false) => format!("扇形{angle}° · 距离{reach} · {n}目标"),
            (Shape::Arc, true) => format!("{angle}° arc · range {reach} · max {n}"),
            (Shape::Circle, false) => format!("环击半径{reach} · {n}目标"),
            (Shape::Circle, true) => format!("Radius {reach} · max {n}"),
            (Shape::Line, false) if reach.is_infinite() => format!("直线无限 · {n}目标"),
            (Shape::Line, true) if reach.is_infinite() => format!("Unlimited line · max {n}"),
            (Shape::Line, false) => format!("直线{reach}×{width} · {n}目标"),
            (Shape::Line, true) => format!("Line {reach}×{width} · max {n}"),
            (Shape::Fan, false) => format!("{angle}°散射{rays}束 · 每束{n}目标"),
            (Shape::Fan, true) => format!("{angle}° fan · {rays} rays · {n} each"),
        }
    }

    pub fn effects(&self, en: bool) -> String {
        self.traits
            .iter()
            .map(|&(effect, rank)| {
                let code = 30 + 5 * effect as u8 + rank;
                let name = gear::affix_name(code, en);
                if en {
                    format!("{name} {rank}")
                } else {
                    format!("{name}{rank}")
                }
            })
            .collect::<Vec<_>>()
            .join(" · ")
    }
}

/// 依图鉴编号分组：每阶为剑、矛、锤、弓；数据依次为范围、名称、上限、倍率、秒数、附加效果。
/// 散射用奇数束，保留正中瞄准线；所有弓的实际终点由地形决定，不以光标或屏幕为界。
#[rustfmt::skip]
pub fn attack(id: usize, heavy: bool) -> Skill {
    use Effect::*;
    if !heavy {
        let (_, reach, cd) = gear::profile(Stack { id, n: 1, ..Default::default() });
        let (area, targets) = match crate::combat::style(id) {
            _ if id == 360 => (arc(reach, 176.), 5),
            _ if matches!(id, 361 | 365) => (line(reach, 42.), 4),
            _ if matches!(id, 362 | 364) => (arc(reach, 218.), 5),
            _ if id == 363 => (line(reach, 4.), 2),
            0 => (arc(reach, 130.), 3),
            1 => (line(reach, 28.), 3),
            2 => (arc(reach, 100.), 4),
            3 => (line(reach, 0.), 1),
            _ => (arc(reach, 80.), 1),
        };
        return Skill { targets, cd, ..area };
    }
    match id {
        // 铜：短冷却，便于熟悉每类武器的方向与范围。
        222 => arc(146., 176.).heavy(["潮牙斩", "Tide Fang"], 4, 1.65, 1.3, &[(Push, 2)]),
        223 => line(235., 32.).heavy(["破浪刺", "Wave Split"], 4, 1.80, 1.7, &[(Pierce, 2)]),
        224 => circle(125.).heavy(["岸震", "Shore Quake"], 5, 1.70, 2.2, &[(Stun, 2)]),
        225 => fan(3, 32., 2.).heavy(["燕尾阵", "Swallowtail"], 1, 1.55, 1.6, &[(Crit, 2)]),
        // 铁：强调定身、穿透和控制。
        226 => circle(138.).heavy(["铁旋风", "Iron Gyre"], 6, 1.75, 2.1, &[(Leech, 2)]),
        227 => arc(210., 106.).heavy(["霜潮扫", "Frost Sweep"], 5, 1.90, 2.4, &[(Chill, 2), (Push, 1)]),
        228 => arc(170., 148.).heavy(["断礁击", "Reef Break"], 4, 2.20, 2.9, &[(Pierce, 3), (Stun, 1)]),
        229 => line(f32::INFINITY, 6.).heavy(["贯云", "Cloud Lance"], 4, 2.10, 2.3, &[(Push, 3), (Pierce, 2)]),
        // 青铜：元素与近身控场。
        230 => arc(186., 120.).heavy(["雷弧斩", "Storm Arc"], 3, 2.25, 2.6, &[(Chain, 3), (Crit, 2)]),
        231 => line(290., 38.).heavy(["焰脊", "Flame Crest"], 5, 2.05, 2.8, &[(Nova, 3), (Pierce, 2)]),
        232 => line(218., 62.).heavy(["裂岛波", "Rift Wave"], 6, 2.15, 3.2, &[(Push, 4), (Blast, 3)]),
        233 => fan(5, 56., 3.).heavy(["飞雪阵", "Snow Flurry"], 1, 1.85, 3.0, &[(Chill, 3), (Crit, 3)]),
        // 合金：扇区覆盖与单向爆发各有取舍。
        234 => arc(205., 242.).heavy(["赤月轮", "Red Moon"], 7, 2.30, 3.4, &[(Leech, 4), (Nova, 2)]),
        235 => arc(258., 74.).heavy(["雷霆扇", "Thunder Fan"], 6, 2.40, 3.6, &[(Chain, 4), (Stun, 3)]),
        236 => circle(176.).heavy(["寒钟", "Frost Bell"], 8, 2.35, 4.0, &[(Chill, 4), (Blast, 4)]),
        237 => line(f32::INFINITY, 12.).heavy(["熔光束", "Solar Beam"], 6, 2.65, 3.8, &[(Nova, 4), (Crit, 4)]),
        // 星陨：宽覆盖，保留较长冷却。
        238 => circle(208.).heavy(["星环斩", "Star Halo"], 9, 2.55, 4.2, &[(Chain, 5), (Leech, 4)]),
        239 => line(360., 48.).heavy(["彗尾贯", "Comet Trail"], 8, 3.10, 4.4, &[(Pierce, 5), (Chill, 4)]),
        240 => arc(244., 210.).heavy(["天陨崩", "Skyfall"], 10, 2.85, 5.0, &[(Stun, 5), (Blast, 5)]),
        241 => fan(7, 78., 5.).heavy(["星海雨", "Star Shower"], 2, 2.45, 4.8, &[(Chain, 4), (Nova, 4)]),
        360 => arc(230., 260.).heavy(["落日破", "Sunset Cleave"], 8, 2.80, 4.6, &[(Push, 4), (Crit, 5)]),
        361 => line(320., 75.).heavy(["三潮贯海", "Tidal Fork"], 7, 2.70, 4.1, &[(Chain, 4), (Pierce, 4)]),
        362 => circle(194.).heavy(["夜轮回旋", "Night Reap"], 9, 2.25, 3.9, &[(Leech, 5), (Crit, 3)]),
        363 => fan(3, 26., 8.).heavy(["贯星连弩", "Star Volley"], 5, 2.65, 4.7, &[(Pierce, 5), (Blast, 3)]),
        364 => circle(212.).heavy(["蛇影毒环", "Viper Coil"], 9, 2.40, 4.5, &[(Leech, 4), (Stun, 3)]),
        365 => arc(286., 112.).heavy(["冰川裂潮", "Glacial Rift"], 7, 2.85, 4.8, &[(Chill, 5), (Blast, 4)]),
        _ => arc(105., 92.).heavy(["重拳", "Heavy Punch"], 1, 1.45, 1.2, &[(Push, 1)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn heavy_skills_are_distinct_in_both_languages_and_gameplay() {
        let mut names = HashSet::new();
        let mut geometry = HashSet::new();
        let mut effects = HashSet::new();
        for id in (222..=241).chain(360..=365) {
            let normal = attack(id, false);
            let heavy = attack(id, true);
            assert!(normal.traits.is_empty() && heavy.mult > normal.mult);
            assert!(heavy.targets > 0 && (1.0..=5.0).contains(&heavy.cd));
            assert!(heavy.reach > normal.reach || heavy.reach.is_infinite());
            assert!(heavy.hit(Vec2::X, Vec2::X * 80.));
            for en in [false, true] {
                assert!(names.insert(heavy.name(en)));
                assert_ne!(heavy.description(en), normal.description(en));
                assert!(!heavy.effects(en).is_empty() && !heavy.effects(en).contains('—'));
            }
            assert!(geometry.insert((
                heavy.reach.to_bits(),
                heavy.half.to_bits(),
                heavy.width.to_bits(),
                heavy.rays
            )));
            let mut elements = [0; 3];
            let mut procs = [0; 6];
            heavy.imbue(&mut elements, &mut procs);
            assert!(effects.insert((elements, procs)));
            assert!(elements.iter().chain(&procs).all(|&v| v <= 5));
        }
        for id in [0, 11, 274, usize::MAX] {
            assert_eq!(attack(id, false).reach, 105.);
        }
    }

    #[test]
    fn rotated_melee_bounds_and_wide_arc() {
        let spear = attack(223, true);
        let dir = Vec2::Y * 8.;
        assert!(spear.hit(dir, Vec2::new(-32., 235.)));
        assert!(!spear.hit(dir, Vec2::new(33., 20.)));
        assert!(!spear.hit(dir, Vec2::new(0., 236.)));
        assert!(!spear.hit(dir, -Vec2::Y));
        assert!(!attack(222, false).hit(dir, Vec2::X * 60.));
        let wide = attack(234, true);
        assert!(wide.hit(dir, Vec2::new(60., -15.)));
        assert!(!wide.hit(dir, -Vec2::Y));
        let spin = attack(226, true);
        assert!(spin.hit(dir, -Vec2::Y * spin.reach));
        assert!(!spin.hit(dir, -Vec2::Y * (spin.reach + 1.)));
        assert!(!spin.hit(dir, Vec2::NAN));
    }

    #[test]
    fn every_bow_keeps_center_ray_and_empty_spaces_between_rays() {
        for id in (225..=241).step_by(4).chain([363]) {
            for heavy in [false, true] {
                let s = attack(id, heavy);
                assert!(s.reach.is_infinite());
                assert!(s.rays <= 7 && s.rays % 2 == 1);
                assert_eq!(s.ray(Vec2::Y, s.rays / 2), Vec2::Y);
                assert!(s.hit(Vec2::Y, Vec2::Y * 9500.));
                assert!(!s.hit(Vec2::Y, -Vec2::Y));
                if s.rays > 1 {
                    let first = s.ray(Vec2::Y, 0);
                    let second = s.ray(Vec2::Y, 1);
                    assert!(s.hit(Vec2::Y, first * 9500.));
                    assert!(!s.hit(Vec2::Y, (first + second) * 4750.));
                }
            }
        }
    }

    #[test]
    fn imbue_takes_max_and_speed_shortens_both_cooldowns() {
        let mut elements = [0, 1, 5];
        let mut procs = [0, 1, 2, 3, 5, 1];
        attack(230, true).imbue(&mut elements, &mut procs);
        assert_eq!(elements, [3, 1, 5]);
        assert_eq!(procs, [0, 1, 2, 3, 5, 1]);
        attack(240, true).imbue(&mut elements, &mut procs);
        assert_eq!(procs, [5, 1, 2, 5, 5, 1]);
        let mut d = crate::save::Island::default();
        d.gear.fill(Stack::default());
        d.bag[56 + d.selected] = Stack::default();
        let plain = gear::Loadout::current(&d);
        let mut item = Stack {
            id: 222,
            n: 1,
            ..Default::default()
        };
        item.roll.mods[0] = 15;
        let quick = plain.trial(item);
        for id in (222..=241).chain(360..=365) {
            let normal = attack(id, false);
            let heavy = attack(id, true);
            assert_eq!(normal.cooldown(&plain), normal.cd);
            assert_eq!(normal.cooldown(&quick), normal.cd * 0.875);
            assert_eq!(heavy.cooldown(&plain), heavy.cd);
            assert_eq!(heavy.cooldown(&quick), heavy.cd * 0.875);
        }
        for (i, slot) in d.gear.iter_mut().enumerate() {
            *slot = Stack {
                id: [40, 41, 42, 43, 48, 49, 50][i],
                ..item
            };
        }
        assert_eq!(attack(222, true).cooldown(&gear::Loadout::current(&d)), 1.);
    }
}
