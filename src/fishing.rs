//! 垂钓：物种索引永久对应物品图集。生态条件、图鉴和实际抽样共用同一份资料。
//! 每位岛民只存各鱼种的尾数和尺寸纪录；抛投、候鱼和搏斗是短暂的现场状态。
use crate::{
    input::Controls,
    items,
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

const FIRST: usize = 102;
const PER: usize = 24;
const N: usize = 120;
const RANGE: [f32; 5] = [180., 230., 290., 360., 430.];
const RODS: [usize; 5] = [33, 64, 65, 66, 284];
const RARITY: [u32; 5] = [0xc4dbe4, 0x86ebae, 0x77d6ff, 0xddabff, 0xffcb60];
// 图鉴与抽样共用物品 ID；不重排 FISH，否则旧存档的尺寸纪录会串种。
// 按代表性栖地分区，洄游、广布与深海种按游戏生态补齐各区鱼种和品级。
#[rustfmt::skip]
const POOLS: [[usize; PER]; 5] = [
    [102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125],
    // 寒带：鲱、鲭、狼鱼及冷水深海种
    [174,128,135,175,198,209,140,147,200,201,202,208,210,141,194,206,211,215,217,142,216,220,188,221],
    // 温带：近海鲷鲈和洄游鱼
    [126,127,143,146,199,205,130,131,148,178,183,185,203,132,138,193,204,213,214,189,195,196,197,149],
    // 亚热带：河口、暖流与礁缘鱼
    [181,129,144,156,176,207,133,136,145,153,166,168,179,212,137,139,154,165,187,134,173,219,167,218],
    // 热带：珊瑚礁与暖洋鱼
    [150,155,160,161,172,184,151,152,157,163,171,177,180,182,164,169,170,186,190,158,159,191,162,192],
];
pub(crate) fn daily_fish(day: u32) -> usize {
    POOLS[day as usize % POOLS.len()][0]
}
fn zone_name(z: usize, en: bool) -> &'static str {
    if z == 0 {
        ["淡水", "Freshwater"][en as usize]
    } else {
        crate::ocean_zone::name(z - 1, en)
    }
}
const RANKS: [[&str; 2]; 5] = [
    ["普通", "Common"],
    ["少见", "Uncommon"],
    ["稀有", "Rare"],
    ["史诗", "Epic"],
    ["极品", "Legendary"],
];
const SEASONS: [[&str; 2]; 5] = [
    ["四季", "All year"],
    ["春季", "Spring"],
    ["夏季", "Summer"],
    ["秋季", "Autumn"],
    ["冬季", "Winter"],
];
const HOURS: [[&str; 2]; 4] = [
    ["全天", "All day"],
    ["日间 06–18", "Day 06–18"],
    ["夜间 18–06", "Night 18–06"],
    ["晨昏 05–08 / 17–20", "Dawn / dusk 05–08 / 17–20"],
];
// 中文名、英文名、游戏体长范围(cm)、稀有度、季节、日周期。后三项分别索引上表。
struct Fish(&'static str, &'static str, u16, u16, usize, usize, usize);
#[rustfmt::skip]
const FISH:[Fish;N]=[
// 102–125 淡水
Fish("鲫鱼","Crucian carp",8,38,0,0,0),
Fish("鲤鱼","Common carp",20,110,0,0,3),
Fish("草鱼","Grass carp",30,125,1,2,1),
Fish("青鱼","Black carp",45,165,2,3,3),
Fish("鲢鱼","Silver carp",25,115,0,0,1),
Fish("鳙鱼","Bighead carp",30,135,1,0,1),
Fish("团头鲂","Bluntnose bream",15,55,1,1,1),
Fish("麦穗鱼","Stone moroko",3,11,0,0,0),
Fish("白条鱼","Sharpbelly",6,21,0,0,1),
Fish("鲮鱼","Mud carp",15,52,1,2,3),
Fish("鳜鱼","Mandarin fish",25,73,2,1,2),
Fish("大口黑鲈","Largemouth bass",15,82,1,0,3),
Fish("黄颡鱼","Yellow catfish",8,33,0,0,2),
Fish("鲶鱼","Amur catfish",22,109,1,0,2),
Fish("乌鳢","Northern snakehead",24,93,2,2,3),
Fish("泥鳅","Pond loach",5,24,0,0,2),
Fish("黄鳝","Rice eel",19,86,1,3,2),
Fish("虹鳟","Rainbow trout",19,84,2,4,1),
Fish("褐鳟","Brown trout",25,97,2,3,2),
Fish("香鱼","Ayu",10,28,2,2,1),
Fish("北极红点鲑","Arctic char",24,97,3,4,3),
Fish("北方狗鱼","Northern pike",50,140,3,1,1),
Fish("欧洲鳇","Beluga sturgeon",140,510,4,1,3),
Fish("巨骨舌鱼","Arapaima",95,300,4,2,2),
// 126–149 浅海
Fish("欧洲沙丁鱼","European pilchard",9,27,0,0,0),
Fish("日本鳀","Japanese anchovy",5,15,0,0,0),
Fish("太平洋鲱","Pacific herring",11,42,0,4,1),
Fish("鲻鱼","Flathead mullet",20,90,0,0,1),
Fish("花鲈","Spotted sea bass",23,100,1,0,3),
Fish("黑鲷","Black porgy",16,62,1,0,2),
Fish("真鲷","Red seabream",30,102,2,1,3),
Fish("黄鳍鲷","Yellowfin seabream",12,45,1,2,1),
Fish("大黄鱼","Large yellow croaker",22,78,3,1,2),
Fish("小黄鱼","Small yellow croaker",8,31,0,0,2),
Fish("银鲳","Silver pomfret",13,49,1,3,1),
Fish("金鲳","Snubnose pompano",20,96,2,2,1),
Fish("日本鳗鲡","Japanese eel",30,103,2,3,2),
Fish("海鳗","Daggertooth pike conger",52,200,2,2,2),
Fish("星斑川鲽","Starry flounder",15,85,1,0,2),
Fish("牙鲆","Olive flounder",24,103,2,4,3),
Fish("大菱鲆","Turbot",33,100,3,4,1),
Fish("黄鳍刺虾虎鱼","Yellowfin goby",6,24,0,0,1),
Fish("弹涂鱼","Shuttles mudskipper",5,18,0,0,1),
Fish("尖嘴圆尾鹤鱵","Spottail needlefish",26,102,1,2,3),
Fish("竹荚鱼","Japanese jack mackerel",12,47,0,0,3),
Fish("秋刀鱼","Pacific saury",13,39,1,3,2),
Fish("斑鰶","Dotted gizzard shad",10,29,1,1,1),
Fish("红鳍东方鲀","Tiger puffer",25,79,4,4,2),
// 150–173 礁区
Fish("公子小丑鱼","Ocellaris clownfish",4,11,0,0,0),
Fish("透红小丑鱼","Maroon clownfish",6,17,1,2,1),
Fish("蓝倒吊","Palette surgeonfish",9,31,1,0,1),
Fish("黄高鳍刺尾鱼","Yellow tang",7,21,1,1,1),
Fish("镰鱼","Moorish idol",9,23,2,3,1),
Fish("人字蝶鱼","Threadfin butterflyfish",9,23,0,0,1),
Fish("耳斑蝶鱼","Panda butterflyfish",8,18,0,0,1),
Fish("铜带蝴蝶鱼","Copperband butterflyfish",7,20,1,0,3),
Fish("皇帝神仙鱼","Emperor angelfish",12,40,3,2,1),
Fish("皇后神仙鱼","Queen angelfish",15,45,3,1,3),
Fish("双色刺尻鱼","Bicolor angelfish",5,15,0,0,0),
Fish("六线龙","Six-line wrasse",3,10,0,0,1),
Fish("苏眉鱼","Humphead wrasse",56,220,4,3,3),
Fish("蓝头隆头鱼","Bluehead wrasse",6,25,1,0,1),
Fish("绿鹦嘴鱼","Green humphead parrotfish",33,129,2,2,1),
Fish("豹纹鳃棘鲈","Coral trout",20,113,2,4,3),
Fish("青石斑鱼","Orange-spotted grouper",30,130,1,0,2),
Fish("龙胆石斑鱼","Giant grouper",68,270,4,2,2),
Fish("狮子鱼","Red lionfish",10,45,1,0,2),
Fish("红海骑士","Sohal surgeonfish",13,40,2,4,1),
Fish("斑马裸胸鳝","Zebra moray",38,150,2,3,2),
Fish("角箱鲀","Longhorn cowfish",12,46,1,1,1),
Fish("叉斑锉鳞鲀","Picasso triggerfish",9,29,0,0,3),
Fish("斑点鹰鲼","Spotted eagle ray",80,330,3,4,2),
// 174–197 远洋
Fish("日本鲭","Chub mackerel",14,61,0,0,0),
Fish("大西洋鲭","Atlantic mackerel",21,65,0,0,1),
Fish("蓝圆鲹","Round scad",13,41,0,0,2),
Fish("军曹鱼","Cobia",55,195,1,0,1),
Fish("大鰤","Greater amberjack",45,185,1,2,3),
Fish("高体鰤","Almaco jack",42,155,1,3,1),
Fish("鲯鳅","Mahi-mahi",45,203,1,0,1),
Fish("燕鳐鱼","Japanese flying fish",17,40,0,0,0),
Fish("大魣","Great barracuda",40,180,1,0,3),
Fish("异鳞蛇鲭","Escolar",49,189,1,0,2),
Fish("鲣鱼","Skipjack tuna",31,108,0,0,3),
Fish("长鳍金枪鱼","Albacore",52,136,1,1,1),
Fish("黄鳍金枪鱼","Yellowfin tuna",67,219,2,2,1),
Fish("大眼金枪鱼","Bigeye tuna",65,236,2,3,2),
Fish("太平洋蓝鳍金枪鱼","Pacific bluefin tuna",115,300,4,4,3),
Fish("剑鱼","Swordfish",120,455,3,2,2),
Fish("平鳍旗鱼","Indo-Pacific sailfish",113,337,2,1,1),
Fish("蓝枪鱼","Blue marlin",161,490,3,3,3),
Fish("黑枪鱼","Black marlin",190,457,4,2,1),
Fish("条纹四鳍旗鱼","Striped marlin",126,390,2,4,1),
Fish("月鱼","Opah",62,193,2,4,2),
Fish("翻车鱼","Ocean sunfish",70,325,3,1,1),
Fish("灰鲭鲨","Shortfin mako",116,421,3,3,2),
Fish("长尾鲨","Common thresher",158,570,3,1,3),
// 198–221 深海
Fish("北方灯笼鱼","Northern lampfish",6,17,0,0,0),
Fish("银斧鱼","Silver hatchetfish",4,11,0,0,2),
Fish("吞鳗","Pelican eel",23,100,1,0,2),
Fish("黑巨口鱼","Pacific blackdragon",12,60,1,2,2),
Fish("毒蛇鱼","Sloane's viperfish",13,35,1,0,3),
Fish("黑叉齿龙鱼","Black snaggletooth",8,30,1,1,2),
Fish("丝带龙鱼","Ribbon sawtailfish",19,45,2,2,3),
Fish("星光褶胸鱼","Highlight hatchetfish",3,8,0,0,0),
Fish("管眼鱼","Barreleye",7,16,2,3,1),
Fish("短鼻绿眼鱼","Shortnose greeneye",9,39,0,0,1),
Fish("裸盖鱼","Sablefish",36,110,1,4,2),
Fish("蓝鳕","Blue whiting",14,50,0,0,3),
Fish("圆吻长尾鳕","Roundnose grenadier",32,109,1,0,1),
Fish("橙鲷","Orange roughy",22,73,2,4,1),
Fish("棘鳞蛇鲭","Oilfish",43,280,1,0,2),
Fish("水滴鱼","Smooth-head blobfish",12,30,2,1,1),
Fish("三脚鱼","Tripodfish",15,43,2,3,3),
Fish("大西洋狼鱼","Atlantic wolffish",51,150,2,4,2),
Fish("黑魔鬼鮟鱇","Humpback anglerfish",4,18,3,1,2),
Fish("欧洲鮟鱇","European angler",39,190,2,2,2),
Fish("皇带鱼","Giant oarfish",250,850,4,4,2),
Fish("灰六鳃鲨","Bluntnose sixgill shark",153,482,3,2,3),
Fish("皱鳃鲨","Frilled shark",87,196,3,3,2),
Fish("欧氏尖吻鲨","Goblin shark",151,450,4,1,3),
];

pub fn name(id: usize, en: bool) -> &'static str {
    FISH.get(id.wrapping_sub(FIRST))
        .map_or(
            if en { "Fish" } else { "鱼" },
            |f| if en { f.1 } else { f.0 },
        )
}
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Record {
    count: u32,
    mm: u16,
}
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Angler {
    book: Vec<Record>,
}
impl Angler {
    pub fn valid(&self) -> bool {
        self.book.len() <= N
            && self.book.iter().zip(&FISH).all(|(r, f)| {
                if r.count == 0 {
                    r.mm == 0
                } else {
                    (f.2 * 10..=f.3 * 10).contains(&r.mm)
                }
            })
    }
    pub fn species(&self) -> usize {
        self.book.iter().filter(|r| r.count > 0).count()
    }
    pub fn total(&self) -> u32 {
        self.book
            .iter()
            .fold(0u32, |n, r| n.saturating_add(r.count))
    }
    pub fn level(&self) -> usize {
        (1 + (self.total() as f32 * 4.).sqrt() as usize).min(30)
    }
    fn caught(&self, i: usize) -> bool {
        self.book.get(i).is_some_and(|r| r.count > 0)
    }
    fn log(&mut self, i: usize, mm: u16) -> bool {
        self.book.resize(N, Record::default());
        let r = &mut self.book[i];
        let best = mm > r.mm;
        r.count = r.count.saturating_add(1);
        r.mm = r.mm.max(mm);
        best
    }
}

fn zone(d: &Island, p: Vec2, fresh: bool) -> usize {
    if fresh {
        0
    } else {
        1 + crate::ocean_zone::at(&d.world, p)
    }
}
fn season(t: f32) -> usize {
    1 + crate::climate::season(t)
}
fn in_time(f: &Fish, t: f32) -> bool {
    let h = (t + 80.).rem_euclid(240.) / 10.;
    (f.5 == 0 || f.5 == season(t))
        && match f.6 {
            1 => (6.0..18.).contains(&h),
            2 => !(6.0..18.).contains(&h),
            3 => (5.0..8.).contains(&h) || (17.0..20.).contains(&h),
            _ => true,
        }
}
fn tier(rod: usize) -> Option<usize> {
    RODS.iter().position(|&r| r == rod).map(|i| i + 1)
}
fn min_power(i: usize) -> usize {
    // 原深海组即使游到近岸也需要能下深钩的竿。
    FISH[i].4.max(if FIRST + i >= 198 { 3 } else { 1 })
}

// 先按群系、装备和时间过滤，再按稀有度加权。幸运只提高稀有种权重。
fn weight(i: usize, t: f32, power: usize, luck: f32) -> f32 {
    let f = &FISH[i];
    if !in_time(f, t) || power < min_power(i) {
        return 0.;
    }
    // 二级竿只开放少量稀有权重，随竿级稳步提高；五星保留全稀有档 ×1.6。
    let rare = [0., 0., 6., 8., 10., 10.][power];
    let base = [100., 45., rare, 4., 1.8][f.4];
    if f.4 < 2 {
        base
    } else {
        base * luck * if power == 5 { 1.6 } else { 1. }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Trophy {
    pub id: usize,
    pub mm: u16,
    pub best: bool,
    pub p: Vec2,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Line {
    #[serde(skip)]
    trophy: Option<Trophy>,
    #[serde(default)]
    flight: f32,
    power: usize,
    p: Vec2,
    zone: usize,
    i: usize,
    mm: u16,
    wait: f32,
    age: f32,
    tension: f32,
    progress: f32,
}
impl Line {
    pub fn take_trophy(&mut self) -> Option<Trophy> {
        self.trophy.take()
    }
    pub fn active(&self) -> bool {
        self.power > 0
    }
    pub fn cast(&mut self, d: &Island, p: Vec2, rod: usize, fresh: bool) -> Result<(), String> {
        let power = tier(rod).ok_or("Invalid rod")?;
        if p.distance(d.player) > RANGE[power - 1]
            || p.abs().max_element() > crate::horizon::PASSAGE
        {
            return Err(if d.en {
                "Out of reach"
            } else {
                "距离太远，无法抛竿"
            }
            .into());
        }
        let z = zone(d, p, fresh);
        let pool = POOLS[z].iter().map(|id| id - FIRST);
        let luck = crate::gear::Loadout::current(d).luck(d);
        let w = |i| weight(i, d.time, power, luck);
        let total = pool.clone().map(w).sum::<f32>();
        let mut roll = rand::gen_range(0., total);
        let i = pool
            .filter(|&j| w(j) > 0.)
            .find(|&j| {
                roll -= w(j);
                roll <= 0.
            })
            .ok_or(if d.en {
                "No bites"
            } else {
                "此时没有鱼讯"
            })?;
        let f = &FISH[i];
        *self = Self {
            power,
            trophy: None,
            flight: 0.52,
            p,
            zone: z,
            i,
            mm: rand::gen_range(f.2 * 10, f.3 * 10 + 1),
            wait: rand::gen_range(1.7, 4.8) * if power == 5 { 0.65 } else { 1. },
            progress: 0.23,
            tension: 0.25,
            age: 0.,
        };
        Ok(())
    }
    fn surge(&self) -> bool {
        (self.age * (2.2 + FISH[self.i].4 as f32 * 0.5)).sin() > 0.4
    }
    pub fn update(&mut self, d: &mut Island, c: &Controls, dt: f32) -> Option<String> {
        if self.flight > 0. {
            self.flight = (self.flight - dt).max(0.);
            return None;
        }
        if self.wait > 0. {
            self.wait -= dt;
            return None;
        }
        let f = &FISH[self.i];
        self.age += dt;
        let force = f.4 as f32 * 0.18 + self.mm as f32 / (f.3 as f32 * 25.);
        let skill = (1.
            + self.power as f32 * 0.10
            + if self.power == 5 { 0.35 } else { 0. }
            + d.angler.level() as f32 * 0.035)
            * (1. + d.bonds.bonus(4, d.time));
        let rush = self.surge();
        // 冲刺时持续收线容易断线，放松太久则鱼会游走。
        self.tension = (self.tension
            + dt * if c.held {
                (0.52 + force * 0.27 + if rush { 0.88 } else { 0. }) / skill
            } else {
                -0.92
            })
        .max(0.);
        self.progress += dt
            * if c.held {
                skill * if rush { 0.13 } else { 0.36 } / (1. + force)
            } else {
                -0.075
            };
        let mut trophy = None;
        let msg = if self.tension >= 1. || self.progress <= 0. || self.age > 32. {
            if d.en {
                "Fish escaped!"
            } else {
                "鱼逃走了，再试一次！"
            }
            .to_string()
        } else if self.progress >= 1. {
            if items::add(&mut d.bag, FIRST + self.i, 1) {
                let best = d.angler.log(self.i, self.mm);
                if f.4 == 4 {
                    trophy = Some(Trophy {
                        id: FIRST + self.i,
                        mm: self.mm,
                        best,
                        p: self.p,
                    });
                }
                format!(
                    "{} · {}  {:.1} cm  {}",
                    RANKS[f.4][d.en as usize],
                    name(FIRST + self.i, d.en),
                    self.mm as f32 / 10.,
                    if best {
                        if d.en { "Record!" } else { "新纪录！" }
                    } else {
                        ""
                    }
                )
            } else {
                if d.en {
                    "Bag full"
                } else {
                    "背包已满，已放生"
                }
                .into()
            }
        } else {
            return None;
        };
        *self = Self {
            trophy,
            ..Self::default()
        };
        Some(msg)
    }
    /// 鱼竿、钓线和浮漂属于世界层，必须和落水点共用相机。
    pub fn rig(&self, d: &Island, o: Vec2, u: &Ui) {
        if !self.active() {
            return;
        }
        let hand = d.bag[56 + d.selected];
        let p = self.p;
        // 手腕是旋转支点。浮漂沿固定抛物线飞行，放线时绳段弯曲，落水时收直。
        let t = 1. - self.flight / 0.52;
        let side = if p.x < d.player.x { -1. } else { 1. };
        let wrist = o + d.player + vec2(side * 13., -20.);
        let angle =
            side * (-1.13 * (1. - t * 4.).max(0.) + 0.46 * (t * std::f32::consts::PI).sin());
        let dir = Vec2::from_angle(angle);
        let grip = vec2(19. * side, -22.);
        let center = wrist + dir.rotate(grip);
        draw_texture_ex(
            u.icons,
            center.x - 30.,
            center.y - 30.,
            WHITE,
            DrawTextureParams {
                source: Some(crate::ui::source(hand.id)),
                rotation: angle,
                flip_x: side < 0.,
                dest_size: Some(Vec2::splat(60.)),
                ..Default::default()
            },
        );
        let tip = center + dir.rotate(grip);
        let start = wrist + Vec2::from_angle(-1.13 * side).rotate(grip * 2.);
        let q = trajectory(start, p + o, t);
        let mut last = tip;
        for j in 1..=16 {
            let a = j as f32 / 16.;
            let next = tip.lerp(q, a)
                - Vec2::Y
                    * (4.
                        * a
                        * (1. - a)
                        * q.distance(tip)
                        * 0.24
                        * (std::f32::consts::PI * t).sin());
            draw_line(last.x, last.y, next.x, next.y, 1.5, WHITE);
            last = next;
        }
        draw_circle(q.x, q.y, 6., RED);
        if self.flight > 0. {
            for j in 1..=5 {
                let a = trajectory(
                    start,
                    p + o,
                    (1. - self.flight / 0.52 - j as f32 * 0.032).max(0.),
                );
                draw_circle(a.x, a.y, 3. - j as f32 * 0.38, Color::new(1., 1., 1., 0.65));
            }
            return;
        }
        draw_circle_lines(q.x, q.y, 11. + (d.time * 6.).sin() * 3., 2., WHITE);
    }

    /// 钓鱼面板沿用界面比例，群系根据已换算的实际指向位置查询。
    pub fn draw(&self, d: &Island, target: Vec2, u: &Ui) {
        let e = d.en as usize;
        let p = if self.active() { self.p } else { target };
        let z = if self.active() {
            self.zone
        } else {
            zone(d, p, d.water.fresh(p, d.time))
        };
        let hand = d.bag[56 + d.selected];
        if !self.active() && (hand.n == 0 || tier(hand.id).is_none()) {
            return;
        }
        u.boxy(Rect::new(16., 348., 200., 89.), INK);
        u.text(
            &format!(
                "Lv.{}  {} · {}",
                d.angler.level(),
                SEASONS[season(d.time)][e],
                zone_name(z, d.en)
            ),
            vec2(116., 372.),
            17,
            MINT,
            180.,
        );
        u.text(
            &format!(
                "[{}] {}   {} px",
                if crate::ui::touch_hints() {
                    u.tr("右侧", "Right")
                } else {
                    d.settings.keys.label(crate::input::Bind::Journal)
                },
                u.tr("图鉴", "Guide"),
                RANGE[tier(hand.id).unwrap_or(1) - 1]
            ),
            vec2(116., 407.),
            16,
            GOLD,
            180.,
        );
        if !self.active() || self.flight > 0. {
            return;
        }
        u.boxy(Rect::new(420., 490., 440., 109.), INK);
        let msg = if self.wait > 0. {
            u.tr("等待咬钩…", "Waiting…")
        } else if self.surge() || self.tension > 0.75 {
            u.tr("松开！降低张力", "Release to ease tension")
        } else {
            u.gesture(
                "按住左键收线，红条满会断线",
                "Hold left to reel · avoid full red",
                "按住「收线」，红条满前松开",
                "Hold Reel · Release before red fills",
            )
        };
        u.text(msg, vec2(640., 514.), 20, PAPER, 405.);
        for (j, (v, col, title)) in [
            (self.progress, MINT, u.tr("收线", "Reel")),
            (self.tension, 0xff7869, u.tr("张力", "Tension")),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 543. + j as f32 * 26.;
            u.text(title, vec2(476., y), 16, PAPER, 80.);
            draw_rectangle(527., y - 6., 302., 12., BLACK);
            draw_rectangle(527., y - 6., 302. * v, 12., Color::from_hex(col));
        }
    }
}

#[derive(Default)]
pub struct Journal(usize);
impl Journal {
    pub fn update(&mut self, c: &Controls) -> bool {
        if c.back || c.right || c.journal || c.pressed && c.pointer.y < 90. {
            return true;
        }
        if c.wheel != 0. || c.pressed && c.pointer.y > 608. {
            self.0 = (self.0
                + if c.wheel > 0. || c.pressed && c.pointer.x < 640. {
                    9
                } else {
                    1
                })
                % 10;
        }
        false
    }
    pub fn draw(&self, d: &Island, u: &Ui) {
        let e = d.en as usize;
        u.boxy(Rect::new(80., 25., 1120., 670.), INK);
        u.text(
            &format!(
                "{}   Lv.{}   {} / 120   ·   {}   ·   {}   ×",
                zone_name(self.0 / 2, d.en),
                d.angler.level(),
                d.angler.species(),
                SEASONS[season(d.time)][e],
                u.tr("最低竿级见右侧图标", "Minimum rod shown on right")
            ),
            vec2(640., 61.),
            24,
            GOLD,
            1050.,
        );
        for j in 0..12 {
            let i = POOLS[self.0 / 2][self.0 % 2 * 12 + j] - FIRST;
            let f = &FISH[i];
            let p = vec2(110. + 535. * (j / 6) as f32, 96. + 84. * (j % 6) as f32);
            u.boxy(Rect::new(p.x, p.y, 526., 80.), 0x225361);
            u.icon(FIRST + i, p + vec2(46., 40.), 58.);
            u.icon(RODS[min_power(i) - 1], p + vec2(490., 39.), 48.);
            let record = if d.angler.caught(i) {
                let r = &d.angler.book[i];
                format!("×{}  {:.1} cm", r.count, r.mm as f32 / 10.)
            } else {
                format!("{}–{} cm", f.2, f.3)
            };
            u.text(
                &format!(
                    "{}  ·  {}   {}",
                    name(FIRST + i, d.en),
                    RANKS[f.4][e],
                    record
                ),
                p + vec2(274., 24.),
                19,
                RARITY[f.4],
                372.,
            );
            u.text(
                &format!("{}    {}", SEASONS[f.5][e], HOURS[f.6][e]),
                p + vec2(274., 55.),
                16,
                PAPER,
                372.,
            );
        }
        u.button(
            Rect::new(125., 620., 240., 46.),
            u.tr("上一页", "Previous"),
            false,
        );
        u.button(
            Rect::new(915., 620., 240., 46.),
            u.tr("下一页", "Next"),
            true,
        );
        u.text(
            &format!(
                "{} / 10{}",
                self.0 + 1,
                if crate::ui::touch_hints() {
                    ""
                } else {
                    " · Esc"
                }
            ),
            vec2(640., 644.),
            20,
            MINT,
            350.,
        );
    }
}

pub fn hint(id: usize, en: bool) -> String {
    let i = id - FIRST;
    let f = &FISH[i];
    let e = en as usize;
    let z = POOLS.iter().position(|pool| pool.contains(&id)).unwrap();
    let habitat = zone_name(z, en);
    format!("{} · {} · {}–{} cm", habitat, RANKS[f.4][e], f.2, f.3)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_species_is_reachable_and_each_zone_has_starter_fish() {
        let mut names = std::collections::HashSet::new();
        for (i, f) in FISH.iter().enumerate() {
            assert!(names.insert(f.0), "{}", f.0);
            assert!(f.2 < f.3 && f.3 < 6553);
            assert!((0..480).any(|h| weight(i, h as f32 * 10., 4, 1.) > 0.));
            if f.4 == 4 {
                assert!(f.5 > 0 && f.6 > 0);
                assert_eq!(weight(i, 0., 3, 1.), 0.);
            }
        }
        for (z, pool) in POOLS.iter().enumerate() {
            for h in 0..480 {
                assert!(
                    pool.iter()
                        .any(|&id| weight(id - FIRST, h as f32 * 10., 1, 1.) > 0.),
                    "zone {z} hour {h}"
                );
            }
        }
    }
    #[test]
    fn pools_cover_catalog_once_and_follow_rod_curve() {
        let mut all = POOLS.concat();
        all.sort_unstable();
        assert_eq!(all, (FIRST..FIRST + N).collect::<Vec<_>>());
        assert!(POOLS[0].iter().all(|&id| id < 126));
        for pool in POOLS {
            for rank in 0..=4 {
                assert!(pool.iter().any(|&id| FISH[id - FIRST].4 == rank));
            }
        }
        // 五水域 × 全年逐小时精确积分，不依赖随机样本或收线操作。
        let mut prev = -1.;
        for power in 1..=5 {
            let mut avg = [0_f64; 5];
            let mut windows = 0;
            let mut peak = 0_f64;
            for pool in &POOLS {
                for h in 0..480 {
                    let mut ranks = [0_f64; 5];
                    for &id in pool {
                        let i = id - FIRST;
                        let w = weight(i, h as f32 * 10., power, 1.);
                        if (id >= 198 && power < 3) || FISH[i].4 > power {
                            assert_eq!(w, 0.);
                        }
                        ranks[FISH[i].4] += w as f64;
                    }
                    let sum: f64 = ranks.iter().sum();
                    assert!(sum > 0.);
                    for r in 0..5 {
                        avg[r] += ranks[r] / sum / 2400.;
                    }
                    windows += usize::from(ranks[4] > 0.);
                    peak = peak.max(ranks[4] / sum);
                }
            }
            let rare: f64 = avg[2..].iter().sum();
            assert!(rare > prev && rare < 0.03);
            prev = rare;
            if power >= 4 {
                assert!(windows > 0 && peak < 0.011);
            }
            println!(
                "rod {power}: {avg:.6?}, rare+ {rare:.6}, legendary in window {:.6}, peak {peak:.6}",
                avg[4] * 2400. / windows.max(1) as f64
            );
        }
    }
    #[test]
    fn range_line_break_and_landing() {
        let mut d = Island::default();
        let mut line = Line::default();
        assert!(line.cast(&d, d.player + vec2(181., 0.), 33, false).is_err());
        for i in [0, 22] {
            let make = || Line {
                power: if i == 0 { 1 } else { 4 },
                i,
                mm: FISH[i].3 * 10,
                progress: 0.23,
                tension: 0.25,
                ..Default::default()
            };
            // 收线只读左键；两个武器键即使一并按下，也应保持松线。
            line = make();
            let keys = Controls {
                normal: true,
                heavy: true,
                ..Default::default()
            };
            line.update(&mut d, &keys, 0.05);
            assert!(line.tension < 0.25 && line.progress < 0.23);
            line = make();
            let before = d.angler.total();
            for _ in 0..600 {
                if line
                    .update(
                        &mut d,
                        &Controls {
                            held: true,
                            ..Default::default()
                        },
                        0.05,
                    )
                    .is_some()
                {
                    break;
                }
            }
            assert_eq!(d.angler.total(), before);
            assert!(line.take_trophy().is_none());
            line = make();
            for _ in 0..600 {
                let reel = line.tension < 0.4 || (!line.surge() && line.tension < 0.85);
                if line
                    .update(
                        &mut d,
                        &Controls {
                            held: reel,
                            ..Default::default()
                        },
                        0.05,
                    )
                    .is_some()
                {
                    break;
                }
            }
            assert_eq!(d.angler.total(), before + 1);
            assert_eq!(
                line.take_trophy().map(|t| (t.id, t.mm, t.best)),
                (i == 22).then_some((FIRST + i, FISH[i].3 * 10, true))
            );
            assert!(line.take_trophy().is_none());
            assert!(d.angler.valid());
        }
        d.bag.fill(items::Stack {
            id: 4,
            n: 100,
            ..Default::default()
        });
        let before = d.angler.total();
        line = Line {
            power: 4,
            i: 22,
            mm: 2000,
            progress: 1.,
            ..Default::default()
        };
        assert!(line.update(&mut d, &Controls::default(), 0.).is_some());
        assert_eq!(d.angler.total(), before);
        assert!(line.take_trophy().is_none());
    }
}

fn trajectory(start: Vec2, end: Vec2, t: f32) -> Vec2 {
    let height = 48. + start.distance(end) * 0.23;
    start.lerp(end, t) - Vec2::Y * 4. * height * t * (1. - t)
}
#[test]
fn cast_arc_and_rod_range() {
    let d = Island::default();
    let mut line = Line::default();
    let p = d.player + vec2(425., 0.);
    assert!(line.cast(&d, p, 66, false).is_err());
    line.cast(&d, p, 284, false).unwrap();
    assert_eq!(trajectory(d.player, p, 0.), d.player);
    assert_eq!(trajectory(d.player, p, 1.), p);
    assert!(trajectory(d.player, p, 0.5).y < p.y - 90.);
}
