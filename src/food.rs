//! 个人生存、恢复与临时增益。固定岛味与进食时的随机加成相互独立。
use crate::{
    items::{self, Recipe, Stack},
    save::Island,
    ui::{INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Stats {
    pub hp: f32,
    /// 饱食与水分均为剩余量，100 为满。
    pub hunger: f32,
    pub thirst: f32,
    /// 由野兽模块负责计时和扣血，随角色切换。
    pub venom: f32,
    /// 当前最长的中毒效果是否来自首领；旧存档默认普通毒伤。
    pub venom_boss: bool,
    pub cold: f32,
    /// 清凉剩余秒数。独立于战斗寒冷，不挤占旧档的五种增益。
    pub refresh: f32,
    pub meal_until: f32,
    pub last_meal: usize,
    pub tide: f32,
    pub pulse: f32,
    /// 顺序与 Effect 一致；同类强化刷新时间，不叠倍率。
    pub buffs: [f32; 5],
}
impl Default for Stats {
    fn default() -> Self {
        Self {
            hp: 100.,
            hunger: 100.,
            thirst: 100.,
            venom: 0.,
            venom_boss: false,
            cold: 0.,
            refresh: 0.,
            meal_until: 0.,
            last_meal: 0,
            tide: 0.,
            pulse: 0.,
            buffs: [0.; 5],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
enum Effect {
    Speed,
    Power,
    Defense,
    Luck,
    Harvest,
}
use Effect::*;
const EFFECTS: [Effect; 5] = [Speed, Power, Defense, Luck, Harvest];
impl Effect {
    fn label(self, en: bool) -> &'static str {
        let (zh, eng) = match self {
            Speed => ("移速", "Speed"),
            Power => ("攻击", "Power"),
            Defense => ("防御", "Guard"),
            Luck => ("渔运", "Luck"),
            Harvest => ("采集", "Gather"),
        };
        if en { eng } else { zh }
    }
    fn percent(self) -> u8 {
        match self {
            Speed => 15,
            Luck => 20,
            _ => 25,
        }
    }
}
impl Stats {
    pub fn valid(&self) -> bool {
        [self.hp, self.hunger, self.thirst]
            .iter()
            .all(|v| (0.0..=100.).contains(v))
            && (0.0..=600.).contains(&self.venom)
            && (0.0..=5.).contains(&self.cold)
            && self.meal_until.is_finite() && self.last_meal < items::LIMIT
            && (0.0..=150.).contains(&self.refresh)
            && (0.0..=crate::wild::pulse::CD).contains(&self.pulse)
            && (0.0..=crate::game::tide::CD).contains(&self.tide)
            && self.buffs.iter().all(|v| (0.0..=150.).contains(v))
    }
    fn multiplier(&self, e: Effect) -> f32 {
        if self.buffs[e as usize] > 0. {
            1. + e.percent() as f32 / 100.
        } else {
            1.
        }
    }
    pub fn speed(&self) -> f32 {
        self.multiplier(Speed)
            * if self.riding() { 1.35 } else { 1. }
            // 冰人重击的深寒持续到剩余 2.2 秒，再回到普通霜冻的减速幅度。
            * if self.cold > 2.2 { 0.42 } else if self.cold > 0. { 0.68 } else { 1. }
    }
    pub fn power(&self) -> f32 {
        self.multiplier(Power)
    }
    pub fn defense(&self) -> f32 {
        self.multiplier(Defense) * if self.riding() { 1.5 } else { 1. }
    }
    pub fn luck(&self) -> f32 {
        self.multiplier(Luck)
    }
    pub fn harvest(&self) -> f32 {
        self.multiplier(Harvest)
    }
}

/// 一昼夜 240 秒：静止消耗 33.6/48，持续移动消耗 52.8/72。新角色有一整天找水。
/// 按穿过阈值的实际时长结算回血和损伤，不把长帧中最后一刻的饥渴算到整帧。
pub fn tick(d: &mut Island, dt: f32, moving: bool) {
    let outfit = crate::gear::Loadout::current(d);
    let hunger = outfit.satiety();
    let night = !(60.0..180.).contains(&((d.time + 80.) % 240.));
    let near = |id| {
        night
            && d.world
                .built
                .iter()
                .any(|s| s.id == id && s.p.distance(d.player) < crate::settlement::base_radius(id))
    };
    let healing = near(273);
    let thirst = outfit.bonus(4) + if near(272) { 0.25 } else { 0. };
    let s = &mut d.stats;
    if dt <= 0. || !dt.is_finite() || s.hp <= 0. {
        return;
    }
    // 跨过清凉失效时刻时分段计算，避免整帧享受减耗，或过早触发缺水。
    if s.refresh > 0. && s.refresh < dt {
        let left = s.refresh;
        tick(d, left, moving);
        tick(d, dt - left, moving);
        return;
    }
    let cooling = s.refresh > 0.;
    s.refresh = (s.refresh - dt).max(0.);
    s.cold = (s.cold - dt).max(0.);
    let (food, water) = if moving { (0.22, 0.30) } else { (0.14, 0.20) };
    let food = food / (1. + hunger);
    let water = water / (1. + thirst) * if cooling { 0.5 } else { 1. };
    if healing && s.hunger > 0. && s.thirst > 0. {
        s.hp = (s.hp + dt * 0.25).min(100.);
    }
    let fed = ((s.hunger - 65.) / food)
        .min((s.thirst - 65.) / water)
        .clamp(0., dt);
    let starving = (dt - s.hunger / food).max(0.);
    let dry = (dt - s.thirst / water).max(0.);
    s.hp = ((s.hp + fed * 0.18).min(100.) - starving * 0.40 - dry * 0.60).max(0.);
    s.hunger = (s.hunger - dt * food).max(0.);
    s.thirst = (s.thirst - dt * water).max(0.);
    for left in &mut s.buffs {
        *left = (*left - dt).max(0.);
    }
}

mod menu;
use menu::{DISHES, flavor};
pub use menu::{dominant, name, oven, recipes, seconds};

struct Serving {
    restore: [u8; 3],
    bonus: Option<(Effect, u8)>,
    special: bool,
}
fn serving(id: usize, seed: u64) -> Option<Serving> {
    let restore = match id {
        281..=283 => {
            return Some(Serving {
                restore: [[55, 15, 18], [12, 55, 25], [15, 15, 40]][id - 281],
                bonus: Some(([Harvest, Defense, Power][id - 281], 150)),
                special: false,
            });
        }
        // 应急口粮不带增益。通用鱼与各图鉴鱼种一致，生吃不会获得烹饪奖励。
        3 | 102..=221 => [7, 1, 0],
        4 | 67 => [4, 0, 0],
        68 => [6, 1, 0],
        69 => [7, 5, 0],
        70 => [8, 2, 0],
        75 => [6, 10, 0],
        425 => [6, 7, 0],
        426 => [5, 45, 0], // 西瓜以直接补水为主，不作为烤箱配料。
        427 => [16, 4, 0],
        items::CANTEEN => [0, 100, 0],
        76 => [8, 0, 0],
        268 => [7, 8, 0],
        269 => [12, 0, 3],
        270 => [0, 0, 6],
        319 => [9, 7, 1],
        320 => [6, 14, 1],
        321 => [12, 3, 0],
        322 => [8, 18, 0],
        323 => [7, 11, 2],
        324 => [10, 12, 3],
        331 => [0, 12, 0],
        _ => {
            let index = menu::index(id)?;
            let d = DISHES.get(index)?;
            let e = flavor(index, seed);
            return Some(Serving {
                restore: d.restore,
                bonus: Some((e, d.seconds)),
                special: e != d.effect,
            });
        }
    };
    Some(Serving {
        restore,
        bonus: None,
        special: false,
    })
}
fn describe(restore: [u8; 3], bonus: Option<(Effect, u8)>, special: bool, en: bool) -> String {
    let labels = if en {
        ["Food", "Water", "HP"]
    } else {
        ["饱食", "水分", "生命"]
    };
    let mut parts = Vec::new();
    for (key, n) in labels.into_iter().zip(restore) {
        if n > 0 {
            parts.push(format!("{key}+{n}"));
        }
    }
    if let Some((effect, seconds)) = bonus {
        let tag = match (special, en) {
            (true, true) => "Local ",
            (true, false) => "岛味·",
            _ => "",
        };
        let unit = if en { "s" } else { "秒" };
        parts.push(format!(
            "{tag}{}+{}% {seconds}{unit}",
            effect.label(en),
            effect.percent()
        ));
    }
    parts.join(" ")
}
/// 进食动作只依赖食物，不消耗随机数，也不提前授予效果。
pub fn eat_seconds(id: usize) -> Option<f32> {
    if let Some(k) = menu::complexity(id) {
        return Some([1., 1.2, 1.4, 1.6, 1.8][k]);
    }
    serving(id, 0).map(|_| 0.8)
}

// 不同原料数决定额外增益的概率和基础时长；堆同一种原料不提升概率。
const RARE: [(u32, u8); 5] = [(3, 30), (8, 45), (16, 65), (28, 90), (42, 120)];

/// 冰直接食用适合救急，甜品提供更长的清凉。持续时间仅刷新，不叠加。
fn refresh_seconds(id: usize) -> u8 {
    match id {
        331 => 20,
        337 => 60,
        338 => 90,
        366 => 150,
        _ => 0,
    }
}
fn extra_hint(id: usize, en: bool) -> String {
    let secs = refresh_seconds(id);
    if secs > 0 {
        if en {
            format!(" · Cool: half water loss {secs}s")
        } else {
            format!(" · 清凉：水分消耗减半 {secs}秒")
        }
    } else if id == 333 {
        if en {
            " · Clears frost slow"
        } else {
            " · 解除寒冷减速"
        }
        .into()
    } else {
        String::new()
    }
}
/// 空串表示不能直接吃。厨具面板以中点分行，附加效果另起一行。
pub fn hint(id: usize, seed: u64, en: bool) -> String {
    let Some(s) = serving(id, seed) else {
        return String::new();
    };
    if id == items::CANTEEN {
        return match (en, crate::ui::touch_hints()) {
            (false, false) => "工作台 · 铜锭×1 · 可喝5次，持壶右键淡水装水，对准角色按住右键饮水",
            (false, true) => "工作台 · 铜锭×1 · 可喝5次，持壶长按淡水水面装水，点「进食」饮水",
            (true, false) => "5 drinks · Right-click fresh water to fill · Hold RMB on yourself to drink",
            (true, true) => "5 drinks · Long-press fresh water to fill · Tap Eat to drink",
        }.into();
    }
    let mut text = describe(s.restore, s.bonus, s.special, en);
    // 原料提示从实际配方取菜名，不另维护中英文配料表。
    if matches!(id, 425 | 427) {
        text += if en { " · Oven: " } else { " · 烤箱：" };
        text += &menu::uses(id, en);
    } else if id == 426 {
        text += if en {
            " · Eat fresh"
        } else {
            " · 直接食用补水"
        };
    }
    if let Some(k) = menu::complexity(id) {
        let station = match (oven(id), en) {
            (true, true) => "Oven",
            (true, false) => "烤箱",
            (false, true) => "Campfire",
            (false, false) => "篝火",
        };
        let t = seconds(id);
        let (chance, duration) = RARE[k];
        text += &if en {
            format!(" · {station} {t}s | {chance}% extra buff {duration}s")
        } else {
            format!(" · {station} {t}秒 | {chance}%稀有双效 {duration}秒")
        };
    }
    text += &extra_hint(id, en);
    text
}

/// 只消耗指定格，不从其它格取同名物品。状态充足且增益无法延长时不浪费食物。
pub fn eat(d: &mut Island, slot: usize) -> Option<String> {
    eat_with(d, slot, || rand::gen_range(0, 400))
}
// 只在扣除一份成品后抽一次：每四个相邻值代表一个百分点，余数选第二种增益。
fn eat_with(d: &mut Island, slot: usize, roll: impl FnOnce() -> u32) -> Option<String> {
    let stack = d.bag.get_mut(slot)?;
    if stack.n == 0 || d.stats.hp <= 0. {
        return None;
    }
    let id = stack.id;
    let food = serving(id, d.id)?;
    let s = &mut d.stats;
    if d.time < s.meal_until {
        return Some(if d.en { "Wait before eating again" } else { "进食冷却中" }.into());
    }
    if id == items::CANTEEN {
        if stack.drinks() == 0 {
            return Some(crate::water::refill_hint(d.en, crate::ui::touch_hints()).into());
        }
        if s.thirst >= 100. {
            return Some(if d.en { "Water already full" } else { "水分已满，未消耗水壶" }.into());
        }
        let left = stack.drinks().checked_sub(1)?;
        s.thirst = 100.;
        s.last_meal = id;
        s.meal_until = d.time + 3.;
        stack.reforges += 1;
        return Some(if d.en { format!("Water full · {left}/5 drinks left") } else { format!("水分已补满 · 水壶剩余 {left}/5 次") });
    }
    let mut gain = [0; 3];
    for (i, stat) in [&mut s.hunger, &mut s.thirst, &mut s.hp]
        .into_iter()
        .enumerate()
    {
        gain[i] = (100. - *stat).round().clamp(0., food.restore[i] as f32) as u8;
    }
    let bonus = food
        .bonus
        .filter(|&(e, secs)| s.buffs[e as usize] + 0.5 < secs as f32);
    let refresh = f32::from(refresh_seconds(id));
    let cool = s.refresh + 0.5 < refresh;
    let thaw = id == 333 && s.cold > 0.;
    if gain == [0; 3] && bonus.is_none() && !cool && !thaw {
        return Some(
            if d.en {
                "Already full · food kept"
            } else {
                "状态已满，食物已保留"
            }
            .into(),
        );
    }
    s.hunger = (s.hunger + food.restore[0] as f32).min(100.);
    s.thirst = (s.thirst + food.restore[1] as f32).min(100.);
    s.hp = (s.hp + food.restore[2] as f32).min(100.);
    if let Some((e, secs)) = bonus {
        s.buffs[e as usize] = secs as f32;
    }
    s.last_meal = id;
    s.meal_until = d.time + 3.;
    stack.n -= 1;
    if stack.n == 0 {
        *stack = Stack::default();
    }
    let mut message = items::name(id, d.en).to_owned();
    if gain != [0; 3] || bonus.is_some() {
        message += " · ";
        message += &describe(gain, bonus, food.special, d.en);
    }
    if cool {
        s.refresh = refresh;
    }
    if thaw {
        s.cold = 0.;
    }
    if cool || thaw {
        message += &extra_hint(id, d.en);
    }
    if let Some(k) = menu::complexity(id)
        && let Some((main, _)) = food.bonus
    {
        let (chance, time) = RARE[k];
        let draw = roll();
        if draw < chance * 4 {
            // 从剩余四类随机挑选，避免把更长的已有增益缩短。其余都已更长时不覆盖。
            let mut extras = EFFECTS
                .into_iter()
                .filter(|&e| e != main)
                .cycle()
                .skip((draw % 4) as usize)
                .take(4);
            if let Some(extra) = extras.find(|&e| s.buffs[e as usize] < time as f32) {
                s.buffs[extra as usize] = time as f32;
                message += if d.en {
                    " · Rare: "
                } else {
                    " · 稀有双效："
                };
                message += &describe([0; 3], Some((extra, time)), false, d.en);
            }
        }
    }
    Some(message)
}

fn survival_warning(thirst: f32, hunger: f32, en: bool) -> &'static str {
    let text = match (thirst <= 20., hunger <= 20.) {
        (true, true) => ["红边：又饿又渴 · 吃喝", "Red edge: eat & drink"],
        (true, false) => ["红边：缺水 · 用水壶", "Red edge: use canteen"],
        (false, true) => ["红边：饥饿 · 吃食物", "Red edge: eat food"],
        (false, false) => ["", ""],
    };
    text[en as usize]
}

/// 低数值行按约一秒的节奏明暗闪烁，最低仍保留可读的亮度。
fn blink_amount(t: f32, low: bool) -> f32 {
    if low {
        0.3 + 0.7 * ((t * 6.5).sin() * 0.5 + 0.5)
    } else {
        1.
    }
}

/// 按比例混合两种不透明十六进制颜色。
fn blend_color(dst: u32, src: u32, amount: f32) -> u32 {
    let amount = amount.clamp(0., 1.);
    let channel = |shift: u32| {
        let a = ((dst >> shift) & 0xff) as f32;
        let b = ((src >> shift) & 0xff) as f32;
        ((a + (b - a) * amount).round() as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// 左上角小地图下方，后续钓鱼状态从 y=340 开始。低水分/饱食有独立提醒栏。
pub fn draw(d: &Island, u: &Ui) {
    let s = &d.stats;
    let warning = survival_warning(s.thirst, s.hunger, u.en);
    let active = s.buffs.iter().filter(|&&x| x > 0.).count() + usize::from(s.refresh > 0.);
    let rows = active.div_ceil(2) + 1;
    let key = d.settings.keys.label(crate::input::Bind::Tide);
    let h = 74. + rows as f32 * 17. + if warning.is_empty() { 0. } else { 18. };
    u.boxy(Rect::new(16., 190., 190., h), INK);
    let t = get_time() as f32;
    for (i, (label, value, col)) in [
        (u.tr("生命", "HP"), s.hp, 0xff796b),
        (u.tr("饱食", "Food"), s.hunger, 0xfbc15b),
        (u.tr("水分", "Water"), s.thirst, 0x62ceef),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 205. + i as f32 * 22.;
        let value = value.clamp(0., 100.);
        let low = value <= 20.;
        let blink = blink_amount(t, low);
        let color = if low {
            blend_color(INK, 0xff9785, blink)
        } else {
            PAPER
        };
        u.text(label, vec2(46., y), 15, color, 44.);
        draw_rectangle(71., y - 6., 94., 12., Color::from_hex(0x071e29));
        let bar = Color::from_hex(col);
        draw_rectangle(
            73.,
            y - 4.,
            (value * 0.90).round(),
            8.,
            Color::new(bar.r, bar.g, bar.b, blink),
        );
        u.text(
            &format!("{:.0}", value.ceil()),
            vec2(182., y),
            14,
            color,
            31.,
        );
    }
    for (i, (label, left)) in EFFECTS
        .into_iter()
        .map(|e| (e.label(u.en), s.buffs[e as usize]))
        .chain([(u.tr("清凉", "Cool"), s.refresh)])
        .filter(|&(_, left)| left > 0.)
        .enumerate()
    {
        let p = vec2(67. + (i % 2) as f32 * 88., 269. + (i / 2) as f32 * 17.);
        u.text(&format!("{label} {:.0}s", left.ceil()), p, 14, MINT, 84.);
    }
    let skill = if s.riding() {
        u.tr("潮步中", "Surge").to_string()
    } else if s.tide > 0. {
        format!("{:.1}s", s.tide)
    } else {
        u.tr("潮步", "Tide").to_string()
    };
    u.text(
        &if crate::ui::touch_hints() {
            skill
        } else {
            format!("{key} · {skill}")
        },
        vec2(67., 269. + active.div_ceil(2) as f32 * 17.),
        14,
        if s.riding() {
            0x67efff
        } else if s.tide > 0. {
            0xa0bcca
        } else {
            MINT
        },
        84.,
    );
    let key = d.settings.keys.label(crate::input::Bind::Pulse);
    let label = if s.pulse > 0. {
        format!("{:.1}s", s.pulse)
    } else {
        u.tr("震潮", "Pulse").to_string()
    };
    u.text(
        &if crate::ui::touch_hints() {
            label
        } else {
            format!("{key} · {label}")
        },
        vec2(155., 269. + active.div_ceil(2) as f32 * 17.),
        14,
        if s.pulse > 0. { 0xa0bcca } else { MINT },
        84.,
    );
    u.text(warning, vec2(111., 190. + h - 13.), 14, 0xff9785, 176.);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn red_border_warning_names_each_need_at_threshold() {
        for en in [false, true] {
            assert_eq!(survival_warning(20.1, 20.1, en), "");
            assert!(survival_warning(20., 21., en).contains(if en { "canteen" } else { "水壶" }));
            assert!(survival_warning(21., 20., en).contains(if en { "food" } else { "饥饿" }));
            assert!(survival_warning(20., 20., en).contains(if en { "eat & drink" } else { "又饿又渴" }));
        }
    }
    #[test]
    fn low_vitals_blink_between_dim_and_bright() {
        assert_eq!(blink_amount(1.25, false), 1.);
        let (mut min, mut max) = (f32::MAX, f32::MIN);
        for i in 0..100 {
            let v = blink_amount(i as f32 * 0.1, true);
            min = min.min(v);
            max = max.max(v);
        }
        assert!(min >= 0.29 && max <= 1.);
        assert!(max - min > 0.5);
        assert_eq!(blend_color(0x113443, 0xff9785, 0.), 0x113443);
        assert_eq!(blend_color(0x113443, 0xff9785, 1.), 0xff9785);
    }
    #[test]
    fn menu_is_seeded_unique_and_always_has_starter_buffs() {
        let menu = |seed| std::array::from_fn::<_, 24, _>(|i| flavor(i, seed));
        let mut seen = [false; 6];
        for seed in 0..128 {
            let m = menu(seed);
            assert_eq!(menu(seed), m);
            assert!(EFFECTS.iter().all(|e| m[..5].contains(e)));
            let count = m
                .into_iter()
                .zip(DISHES)
                .filter(|(e, d)| *e != d.effect)
                .count();
            assert!((5..=10).contains(&count));
            seen[count - 5] = true;
        }
        assert!(seen.iter().all(|&v| v));
        assert_ne!(menu(0), menu(u64::MAX));
    }
    #[test]
    fn watermelon_is_eaten_fresh_for_water() {
        let mut d = Island::default();
        d.bag[0] = Stack {
            id: 426,
            n: 2,
            ..Default::default()
        };
        d.stats.hunger = 10.;
        d.stats.thirst = 20.;
        assert_eq!(eat_seconds(426), Some(0.8));
        eat(&mut d, 0).unwrap();
        assert_eq!((d.stats.hunger, d.stats.thirst, d.bag[0].n), (15., 65., 1));
        assert!(hint(426, 0, false).contains("水分+45"));
        assert!(hint(426, 0, true).contains("Food+5"));
        assert!(menu::uses(426, false).is_empty());
        d.stats = Stats::default();
        eat(&mut d, 0).unwrap();
        assert_eq!(d.bag[0].n, 1);
    }
    #[test]
    fn kitchen_can_prepare_every_meal_from_raw_ingredients() {
        let all = recipes();
        assert_eq!(all.len(), 58);
        for (i, r) in all.into_iter().enumerate() {
            assert_eq!(menu::index(r.out), Some(i));
            let mut d = Island::default();
            for (id, n) in &r.cost {
                assert!(items::add(&mut d.bag, *id, *n));
            }
            assert!(r.make(&mut d.bag));
            let k = d.bag.iter().position(|s| s.id == r.out).unwrap();
            let effect = flavor(i, d.id);
            assert!(hint(r.out, d.id, true).contains(effect.label(true)));
            assert!(eat(&mut d, k).is_some());
            assert!(d.stats.buffs[effect as usize] > 0.);
            assert!(d.stats.valid());
        }
    }
    #[test]
    fn distinct_costs_timers_stations_and_icons() {
        use std::collections::HashSet;
        let mut inputs = HashSet::new();
        let mut outputs = HashSet::new();
        let mut names = HashSet::new();
        for r in recipes() {
            let mut cost = r.cost;
            cost.sort_unstable();
            assert!(outputs.insert(r.out));
            assert!(names.insert(name(r.out, false)));
            assert!(oven(r.out) == (cost.len() > 1));
            assert!(
                cost.iter()
                    .any(|&(id, n)| id == dominant(r.out) && cost.iter().all(|x| x.1 <= n))
            );
            assert!(
                cost.iter()
                    .all(|&(id, n)| id != 0 && n > 0 && eat_seconds(id).is_some())
            );
            assert!(!cost.windows(2).any(|pair| pair[0].0 == pair[1].0));
            assert!(inputs.insert(cost));
            assert!((8.0..=300.).contains(&seconds(r.out)));
            let hint = hint(r.out, 123, false);
            assert!(hint.contains(if oven(r.out) { "烤箱" } else { "篝火" }));
            assert!(hint.contains(&format!("{}秒", seconds(r.out))));
        }
        assert_eq!(outputs.len(), 58);
        assert_eq!(outputs.iter().filter(|&&id| oven(id)).count(), 46);
        assert_eq!(seconds(318), 300.);
        for id in [0, 77, 102, 221, 292, 319, usize::MAX] {
            assert!(!oven(id));
            assert_eq!(seconds(id), 0.);
        }
    }
    #[test]
    fn richer_recipes_improve_average_recovery_and_take_longer() {
        let mut groups = [(0_u32, 0_u32, 0_f32, 0_f32); 5];
        for r in recipes() {
            let group = &mut groups[r.cost.len() - 1];
            let meal = serving(r.out, 0).unwrap();
            group.0 += meal.restore.into_iter().map(u32::from).sum::<u32>();
            group.1 += 1;
            group.2 += seconds(r.out);
            group.3 += eat_seconds(r.out).unwrap();
        }
        for pair in groups.windows(2) {
            let (a, n, t, e) = pair[0];
            let (b, m, u, f) = pair[1];
            assert!(a * m < b * n);
            assert!(t / (n as f32) < u / (m as f32));
            assert!(e / (n as f32) < f / (m as f32));
        }
    }
    #[test]
    fn rare_second_effect_has_exact_odds_and_real_duration() {
        let mut d = Island::default();
        for (k, id) in [78, 87, 98, 101, 318].into_iter().enumerate() {
            let main = serving(id, d.id).unwrap().bonus.unwrap().0;
            let (chance, time) = RARE[k];
            let mut triggered = 0;
            for roll in 0..400 {
                d.stats = Stats::default();
                d.bag[0] = Stack {
                    id,
                    n: 1,
                    ..Default::default()
                };
                eat_with(&mut d, 0, || roll).unwrap();
                assert_eq!(d.bag[0].n, 0);
                assert!(d.stats.multiplier(main) > 1.);
                let extras: Vec<_> = EFFECTS
                    .into_iter()
                    .filter(|&e| e != main && d.stats.multiplier(e) > 1.)
                    .collect();
                if roll < chance * 4 {
                    assert_eq!(extras.len(), 1);
                    assert_eq!(d.stats.buffs[extras[0] as usize], time as f32);
                    triggered += 1;
                } else {
                    assert!(extras.is_empty());
                }
                assert!(d.stats.valid());
            }
            assert_eq!(triggered, chance * 4);
        }
        assert!(RARE.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 < w[1].1));
    }
    #[test]
    fn raw_food_is_modest_and_never_rolls_bonus() {
        let mut d = Island::default();
        for id in [3, 4, 67, 68, 69, 70, 75, 76, 102, 221, 268, 269, 270] {
            d.stats = Stats {
                hp: 20.,
                hunger: 20.,
                thirst: 20.,
                ..Default::default()
            };
            d.bag[0] = Stack {
                id,
                n: 1,
                ..Default::default()
            };
            assert_eq!(eat_seconds(id), Some(0.8));
            eat_with(&mut d, 0, || panic!("raw food rolled a rare effect")).unwrap();
            assert_eq!(d.bag[0].n, 0);
            assert!((20.0..=32.).contains(&d.stats.hunger));
            assert_eq!(d.stats.buffs, [0.; 5]);
        }
        assert!(eat_seconds(292).is_none());
    }
    #[test]
    fn fruit_raw_or_cooked_and_ice_refreshes_without_shortening() {
        let mut d = Island::default();
        for id in 319..=324 {
            assert!(recipes().iter().any(|r| r.cost.iter().any(|x| x.0 == id)));
            d.stats.hunger = 0.;
            d.stats.thirst = 0.;
            d.bag[0] = Stack {
                id,
                n: 1,
                ..Default::default()
            };
            d.time += 3.;
            eat_with(&mut d, 0, || panic!("raw fruit rolled a rare effect")).unwrap();
            assert!(d.stats.hunger > 0. && d.stats.thirst > 0.);
        }
        for (id, secs) in [(331, 20.), (337, 60.), (338, 90.), (366, 150.)] {
            d.stats = Stats::default();
            d.bag[0] = Stack {
                id,
                n: 1,
                ..Default::default()
            };
            assert!(hint(id, 0, true).contains("half water loss"));
            assert!(eat_with(&mut d, 0, || 399).is_some());
            assert_eq!(d.stats.refresh, secs);
            assert!(d.stats.valid());
        }
        d.stats.thirst = 80.;
        d.bag[0] = Stack {
            id: 331,
            n: 1,
            ..Default::default()
        };
        d.time += 3.;
        eat(&mut d, 0).unwrap();
        assert_eq!(d.stats.refresh, 150.);
        assert_eq!(d.stats.thirst, 92.);
        d.time += 160.;
        tick(&mut d, 160., false);
        assert_eq!(d.stats.refresh, 0.);
        assert_eq!(d.stats.thirst, 75.);
        d.stats.cold = 1.;
        d.bag[0] = Stack {
            id: 333,
            n: 1,
            ..Default::default()
        };
        eat(&mut d, 0).unwrap();
        assert_eq!(d.stats.cold, 0.);
    }
    #[test]
    fn targeted_eating_handles_full_stats_and_expiration() {
        let mut d = Island::default();
        d.bag[0] = Stack {
            id: 75,
            n: 2,
            ..Default::default()
        };
        d.bag[57] = d.bag[0];
        assert!(eat(&mut d, 64).is_none());
        assert!(eat(&mut d, 2).is_none());
        eat(&mut d, 57).unwrap();
        assert_eq!(d.bag[57].n, 2);
        d.stats.thirst = 92.;
        eat(&mut d, 57).unwrap();
        assert_eq!((d.bag[0].n, d.bag[57].n, d.stats.thirst), (2, 1, 100.));
        d.bag[5] = Stack {
            id: 79,
            n: 2,
            ..Default::default()
        };
        d.time += 2.99;
        eat(&mut d, 5).unwrap();
        assert_eq!(d.bag[5].n, 2);
        d.time = 3.;
        eat(&mut d, 5).unwrap();
        assert_eq!(d.bag[5].n, 1);
        d.time += 30.;
        tick(&mut d, 30., false);
        eat(&mut d, 5).unwrap();
        assert_eq!(d.stats.power(), 1.25);
        assert_eq!(d.bag[5], Stack::default());
        assert_eq!(
            serde_json::from_str::<Stats>(&serde_json::to_string(&d.stats).unwrap()).unwrap(),
            d.stats
        );
        tick(&mut d, 60., false);
        assert_eq!(d.stats.power(), 1.);
    }
    #[test]
    fn one_day_is_safe_but_deprivation_is_not() {
        let mut d = Island::default();
        d.stats.hp = 90.;
        tick(&mut d, 240., true);
        assert_eq!(d.stats.hp, 100.);
        assert!(d.stats.thirst > 20. && d.stats.hunger > 40.);
        d.stats.thirst = 0.;
        tick(&mut d, 10., false);
        assert_eq!(d.stats.hp, 94.);
        tick(&mut d, 400., false);
        assert_eq!(d.stats.hp, 0.);
        assert!(d.stats.valid());
    }
}
