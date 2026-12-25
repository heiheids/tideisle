//! v18：岛是存档单位。共用世界和时钟，个人物资、位置、生存和钓鱼进度随角色切换。
use crate::{
    fishing::Angler,
    food::Stats,
    input::{Bindings, SIZES},
    items::{self, Bag, Stack},
    treasure::Treasure,
    water::Water,
    wild::Wild,
    world::{SPAWN, World},
};
use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const VERSION: u8 = 18;
mod migration14;
const EXTENSIONS: [&str; 3] = ["json", "tmp", "bak"];
pub mod album;
pub mod backup;
#[cfg(test)]
mod migration12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ui_scale: u8,
    /// 世界视距独立于界面比例。旧存档沿用原视野。
    pub view_range: u8,
    pub fullscreen: bool,
    pub music: u8,
    pub size: usize,
    pub autosave: bool,
    pub follow: bool,
    pub show_map: bool,
    /// 普通建筑可选吸附；填海和单株种植使用各自的固定格距。
    pub snap: bool,
    /// 显示世界大小网格辅助线。
    #[serde(default)]
    pub show_grid: bool,
    pub keys: Bindings,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            view_range: 0,
            ui_scale: if cfg!(target_os = "android") { 2 } else { 1 },
            fullscreen: false,
            music: 3,
            size: 1,
            autosave: true,
            follow: true,
            show_map: true,
            snap: false,
            show_grid: false,
            keys: Bindings::default(),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Island {
    #[serde(default)] pub challenge: bool,
    #[serde(default)] pub achievements: u16,
    #[serde(default)] pub bearing_failures: u8,
    /// 只表示角色身份。物资、技能和探索数据仍随各岛保存。
    #[serde(default)] pub profile:u64,
    /// 炉膛、睡眠和时钟均属于世界，换角色时绝不能与个人背包一起交换。
    #[serde(default)]
    pub kitchens: Vec<crate::kitchen::Stove>,
    #[serde(default)]
    pub rest: crate::rest::Rest,
    /// 最近一次确认睡眠的木屋位置，用于死亡后的重生点。
    #[serde(default)]
    pub last_sleep: Option<Vec2>,
    #[serde(default)]
    pub rules: crate::rules::Mode,
    /// 创造岛临时切到生存后仍保留切换权限；旧创造档首次切换时补记。
    #[serde(default)]
    pub creative_origin: bool,
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default)]
    pub spirit: bool,
    #[serde(default, rename = "drops", skip_serializing)]
    pub legacy_drops: Vec<(Vec2, Stack)>,
    #[serde(default)]
    pub loot: Vec<crate::loot::Drop>,
    /// 十二座遗迹各占一位，旧档保留低八位，缺省为未饮用。
    #[serde(default)]
    pub springs: u16,
    #[serde(default)]
    pub coins: u32,
    #[serde(default)]
    pub combat_until: [f32; 2],
    /// 重击按角色计时，换手、切角色、重连不能清空冷却。
    #[serde(default)]
    pub heavy_until: f32,
    #[serde(default)]
    pub bonds: crate::village::Bonds,
    /// 宝匣与泉水独立计次，位序与遗迹轮次一致。
    #[serde(default)]
    pub vaults: u16,
    #[serde(skip)]
    pub online: Vec<Vec2>,
    #[serde(skip)]
    pub seat: usize,
    #[serde(default)]
    pub strand: crate::shore::Strand,
    pub version: u8,
    pub id: u64,
    pub name: String,
    pub character: usize,
    pub en: bool,
    pub mute: bool,
    pub world: World,
    pub player: Vec2,
    pub time: f32,
    // 保存 f32 显示时钟舍去的零头，避免长时间运行后潮汐和作物提前或滞后。
    #[serde(default)]
    pub residual: f64,
    pub bag: Bag,
    pub gear: Bag,
    /// 最近销毁物品，可在销毁格取回；随角色存档。
    #[serde(default)]
    pub trash: Option<Stack>,
    pub selected: usize,
    /// 个人铺设朝向；联机切座时随背包交换，旧档默认向右。
    #[serde(default)]
    pub belt_direction: u8,
    /// 围挡的上次朝向独立于传送带，访客各自记忆。
    #[serde(default)]
    pub barrier_vertical: bool,
    pub marks: Vec<Vec2>,
    // 与 marks 同序；旧档缺少的尾部按无名旗帜读取。
    #[serde(default)]
    pub pin_labels: Vec<crate::maps::Label>,
    #[serde(default)]
    pub explored: crate::maps::Exploration,
    pub settings: Settings,
    #[serde(default)]
    pub stats: Stats,
    #[serde(default)]
    pub angler: Angler,
    #[serde(default)]
    pub record: crate::progress::Record,
    #[serde(default)]
    pub wild: Wild,
    #[serde(default)]
    pub water: Water,
    #[serde(default)]
    pub treasure: Treasure,
    #[serde(default)]
    pub others: Vec<Hero>,
    #[serde(default)]
    /// 新世界独立命名。旧档未命名时沿用首位岛民名，换人后也保持不变。
    pub title: String,
}
impl Default for Island {
    fn default() -> Self {
        Self {
            version: VERSION,
            challenge: false,
            achievements: 0,
            bearing_failures: 0,
            kitchens: vec![],
            rest: Default::default(),
            last_sleep: None,
            rules: Default::default(),
            creative_origin: false,
            seed: None,
            spirit: false,
            legacy_drops: vec![],
            loot: vec![],
            springs: 0,
            coins: 0,
            combat_until: [0.; 2],
            heavy_until: 0.,
            bonds: Default::default(),
            vaults: 0,
            online: vec![],
            seat: 0,
            strand: Default::default(),
            id: 0,
            name: String::new(),
            profile:0,
            character: 0,
            en: false,
            mute: false,
            world: World::new(),
            player: SPAWN,
            explored: Default::default(),
            marks: vec![],
            pin_labels: vec![],
            time: 0.,
            residual: 0.,
            bag: vec![Stack::default(); 64],
            gear: vec![Stack::default(); 7],
            trash: None,
            selected: 0,
            belt_direction: 0,
            barrier_vertical: false,
            settings: Settings::default(),
            stats: Stats::default(),
            angler: Angler::default(),
            record: Default::default(),
            wild: Wild::default(),
            water: Water::default(),
            treasure: Treasure::default(),
            others: vec![],
            title: String::new(),
        }
    }
}

/// 非活动角色只保存个人字段，不复制地图、箱子或世界时间。
#[derive(Clone, Serialize, Deserialize)]
pub struct Hero {
    #[serde(default)] pub bearing_failures: u8,
    #[serde(default)] pub profile:u64,
    #[serde(default)]
    pub last_sleep: Option<Vec2>,
    #[serde(default)]
    pub marks: Vec<Vec2>,
    // 与 marks 同序；旧档缺少的尾部按无名旗帜读取。
    #[serde(default)]
    pub pin_labels: Vec<crate::maps::Label>,
    #[serde(default)]
    pub explored: crate::maps::Exploration,
    #[serde(skip)]
    pub present: bool,
    #[serde(default)]
    pub loot: Vec<crate::loot::Drop>,
    /// 十二座遗迹各占一位，旧档保留低八位，缺省为未饮用。
    #[serde(default)]
    pub springs: u16,
    #[serde(default)]
    pub coins: u32,
    #[serde(default)]
    pub combat_until: [f32; 2],
    /// 重击按角色计时，换手、切角色、重连不能清空冷却。
    #[serde(default)]
    pub heavy_until: f32,
    #[serde(default)]
    pub bonds: crate::village::Bonds,
    /// 宝匣与泉水独立计次，位序与遗迹轮次一致。
    #[serde(default)]
    pub vaults: u16,
    pub name: String,
    pub character: usize,
    pub player: Vec2,
    pub bag: Bag,
    pub gear: Bag,
    /// 最近销毁物品，可在销毁格取回；随角色存档。
    #[serde(default)]
    pub trash: Option<Stack>,
    pub selected: usize,
    /// 个人铺设朝向；联机切座时随背包交换，旧档默认向右。
    #[serde(default)]
    pub belt_direction: u8,
    /// 围挡的上次朝向独立于传送带，访客各自记忆。
    #[serde(default)]
    pub barrier_vertical: bool,
    pub stats: Stats,
    pub angler: Angler,
    #[serde(default)]
    pub record: crate::progress::Record,
}
impl Default for Hero {
    fn default() -> Self {
        Self {
            present: false,
            bearing_failures: 0,
            last_sleep: None,
            loot: vec![],
            springs: 0,
            coins: 0,
            combat_until: [0.; 2],
            heavy_until: 0.,
            bonds: Default::default(),
            vaults: 0,
            name: String::new(),
            profile:0,
            character: 0,
            player: SPAWN,
            explored: Default::default(),
            marks: vec![],
            pin_labels: vec![],
            bag: vec![Stack::default(); 64],
            gear: vec![Stack::default(); 7],
            trash: None,
            selected: 0,
            belt_direction: 0,
            barrier_vertical: false,
            stats: Stats::default(),
            angler: Angler::default(),
            record: Default::default(),
        }
    }
}

/// 存档校验和选人页都从这里读取，避免每次绘制复制整个背包和图鉴。
pub(crate) struct HeroView<'a> {
    pub name: &'a str,
    pub character: usize,
    pub player: Vec2,
    pub bag: &'a [Stack],
    pub gear: &'a [Stack],
    pub selected: usize,
    pub stats: &'a Stats,
    pub angler: &'a Angler,
}
impl Island {
    pub fn slot_title(&self) -> &str {
        if self.title.trim().is_empty() {
            &self.name
        } else {
            &self.title
        }
    }
    pub(crate) fn heroes(&self) -> impl Iterator<Item = HeroView<'_>> {
        std::iter::once(HeroView {
            name: &self.name,
            character: self.character,
            player: self.player,
            bag: &self.bag,
            gear: &self.gear,
            selected: self.selected,
            stats: &self.stats,
            angler: &self.angler,
        })
        .chain(self.others.iter().map(|h| HeroView {
            name: &h.name,
            character: h.character,
            player: h.player,
            bag: &h.bag,
            gear: &h.gear,
            selected: h.selected,
            stats: &h.stats,
            angler: &h.angler,
        }))
    }
    /// 0 为当前角色。使用交换而不是复制，确保任何一件物品只存在于一个背包。
    pub fn swap_hero(&mut self, index: usize) -> bool {
        use std::mem::swap;
        if index == 0 {
            return true;
        }
        let Some(h) = self.others.get_mut(index - 1) else {
            return false;
        };
        if self.title.trim().is_empty() {
            self.title.clone_from(&self.name);
        }
        swap(&mut self.profile,&mut h.profile);
        swap(&mut self.bearing_failures, &mut h.bearing_failures);
        swap(&mut self.name, &mut h.name);
        swap(&mut self.character, &mut h.character);
        swap(&mut self.player, &mut h.player);
        swap(&mut self.explored, &mut h.explored);
        swap(&mut self.marks, &mut h.marks);
        swap(&mut self.pin_labels, &mut h.pin_labels);
        swap(&mut self.bag, &mut h.bag);
        swap(&mut self.gear, &mut h.gear);
        swap(&mut self.trash, &mut h.trash);
        swap(&mut self.selected, &mut h.selected);
        swap(&mut self.belt_direction, &mut h.belt_direction);
        swap(&mut self.barrier_vertical, &mut h.barrier_vertical);
        swap(&mut self.stats, &mut h.stats);
        swap(&mut self.angler, &mut h.angler);
        swap(&mut self.record, &mut h.record);
        swap(&mut self.last_sleep, &mut h.last_sleep);
        swap(&mut self.loot, &mut h.loot);
        swap(&mut self.springs, &mut h.springs);
        swap(&mut self.coins, &mut h.coins);
        swap(&mut self.combat_until, &mut h.combat_until);
        swap(&mut self.heavy_until, &mut h.heavy_until);
        swap(&mut self.bonds, &mut h.bonds);
        swap(&mut self.vaults, &mut h.vaults);
        true
    }
    pub fn add_hero(&mut self, name: String, character: usize) -> bool {
        let name = name.trim();
        if self.name.trim().is_empty()
            || name.is_empty()
            || name.chars().count() > 12
            || name.chars().any(char::is_control)
            || character >= 4
        {
            return false;
        }
        self.others.push(Hero {
            name: name.to_owned(),
            character,
            ..Default::default()
        });
        self.swap_hero(self.others.len())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub rules: crate::rules::Mode,
    pub seed: u64,
    pub spirit: bool,
    pub id: u64,
    pub name: String,
    pub character: usize,
    pub time: f32,
}

mod storage;
mod names;
mod location;
pub use location::open_location;

pub(crate) fn default_title(en:bool)->&'static str{
    if en {"New World"}else{"新的世界"}
}
pub use storage::{folder, prepare};
use storage::{legacy_paths, slot};

/// 只从旧目录读入。任一 v18 快照已存在就跳过，绝不覆盖较新的进度。
pub(crate) fn import_old(dir: &Path, old: &Path, version: u8) -> io::Result<()> {
    if !(3..VERSION).contains(&version) {
        return Ok(());
    }
    for id in storage::legacy_ids(old)? {
        if marker(dir, id, "deleted").try_exists()? || slot(dir, id).try_exists()? {
            continue;
        }
        // 高版本的删除记录也要迁移，否则随后导入更早的备份会让旧岛复活。
        if old.join(format!("{id}.deleted")).try_exists()? {
            mark_deleted(dir, id)?;
            continue;
        }
        for p in legacy_paths(old, id) {
            if !p.try_exists()? {
                continue;
            }
            let Ok(mut d) = serde_json::from_slice::<Island>(&fs::read(&p)?) else {
                continue;
            };
            if d.version != version || d.id != id {
                continue;
            }
            if version < 7 {
                d.world.migrate_nodes(id);
            }
            if version <= 10 {
                d.world.remove_old_stumps();
            }
            d.spirit |= old.join(format!("{id}.spirit")).try_exists()?;
            for (p, s) in d.legacy_drops.drain(..) {
                d.loot.push(crate::loot::Drop::new(p, s, d.time));
            }
            // 已带远洋后缀的快照使用新坐标系，不能把东海资源误当作旧遗迹。
            if version <= 11 && d.world.isles.len() <= 24 {
                // 先平移旧版遗迹中的所有实体；地表与副本坐标段自此独立。
                crate::ruins::migrate_point(&mut d.player);
                for h in &mut d.others {
                    crate::ruins::migrate_point(&mut h.player);
                }
                for item in d
                    .loot
                    .iter_mut()
                    .chain(d.others.iter_mut().flat_map(|h| &mut h.loot))
                {
                    crate::ruins::migrate_point(&mut item.p);
                }
                // 创造模式允许在遗迹内布置营地；炉灶和烹饪队列用同一坐标关联。
                for p in d
                    .world
                    .built
                    .iter_mut()
                    .map(|s| &mut s.p)
                    .chain(&mut d.world.fires)
                    .chain(d.world.nodes.iter_mut().map(|n| &mut n.p))
                    .chain(d.world.shakes.iter_mut().map(|s| &mut s.p))
                    .chain(&mut d.marks)
                {
                    crate::ruins::migrate_point(p);
                }
                for stove in &mut d.kitchens {
                    stove.migrate_room();
                }
                d.wild.migrate_rooms();
            }
            if version <= 11 {
                d.strand.migrate(d.world.isles.len());
                crate::world::expand(&mut d.world, d.seed.unwrap_or(id));
            }
            migration14::upgrade(&mut d);
            if d.title.is_empty() {
                d.title = d.name.clone();
            }
            // 只在原容器拆分旧装备。满箱时保留同属性旧堆，取出一件后独立处理。
            let convert = |b: &mut Bag| {
                // 从第五版起，空词条可能是熔炼提取后的合法状态。
                if version >= 5 {
                    return;
                }
                for i in 0..b.len() {
                    let id = b[i].id;
                    if b[i].n == 0 || !crate::gear::equipment(id) || b[i].roll != Default::default()
                    {
                        continue;
                    }
                    b[i].roll = crate::gear::roll(id, false);
                    while b[i].n > 1 {
                        let Some(j) = b.iter().position(|s| s.n == 0) else {
                            break;
                        };
                        b[i].n -= 1;
                        b[j] = Stack {
                            reforges: 0,
                            id,
                            n: 1,
                            roll: crate::gear::roll(id, false),
                        };
                    }
                }
            };
            convert(&mut d.bag);
            convert(&mut d.gear);
            for h in &mut d.others {
                convert(&mut h.bag);
                convert(&mut h.gear);
            }
            for site in &mut d.world.built {
                convert(&mut site.chest);
            }
            if valid(&d) {
                store(dir, &d)?;
                // 转换格式也保留游玩顺序，避免启动时把多年前的世界排到最前面。
                fs::OpenOptions::new()
                    .write(true)
                    .open(&paths(dir, id)[0])?
                    .set_modified(fs::metadata(&p)?.modified()?)?;
                break;
            }
        }
    }
    Ok(())
}

fn paths(dir: &Path, id: u64) -> [PathBuf; 3] {
    snapshot_paths(&slot(dir,id))
}
fn snapshot_paths(root:&Path)->[PathBuf;3]{
    EXTENSIONS.map(|ext| root.join(format!("island.{ext}")))
}

/// 同一时钟刻度内连续创建也不重号。即使主档损坏，已有快照仍占用该 ID。
pub fn new_id(dir: &Path) -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    loop {
        let last = LAST.load(Ordering::Relaxed);
        let id = now.max(last.wrapping_add(1)).max(1);
        if LAST
            .compare_exchange(last, id, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
            && !marker(dir, id, "deleted").exists()
            && !slot(dir, id).exists()
        {
            return id;
        }
    }
}

// 读写共用校验，防止越界的快捷栏、图集下标或损坏背包覆盖旧快照。
// 非创造角色在深海存档需随身携带木筏；休眠角色同样使用整座岛的模式。
pub(crate) fn valid(d: &Island) -> bool {
    let stacks = |bag: &[Stack]| {
        bag.iter().all(|s| {
            s.id < items::LIMIT
                && crate::gear::valid(*s)
                && s.n <= items::stack_limit(s.id)
        })
    };
    d.version == VERSION
        && d.bearing_failures <= 4
        && d.others.iter().all(|h| h.bearing_failures <= 4)
        && crate::lighting::valid(&d.world)
        && d.id != 0
        && d.settings.size < SIZES.len()
        && d.settings.ui_scale < 3
        && d.settings.view_range < 3
        && d.settings.music <= 4
        && d.legacy_drops.is_empty()
        && d.world.island_index_valid()
        && d.world
            .isles
            .iter()
            .all(|i| i.p.is_finite() && i.phase.is_finite() && i.ore <= 17)
        && d.settings.keys.valid()
        && d.world.valid_digs()
        && d.explored.valid()
        && crate::maps::valid_labels(&d.marks, &d.pin_labels)
        && d.others.iter().all(|h| {
            h.explored.valid()
                && h.marks.iter().all(|p| p.is_finite())
                && crate::maps::valid_labels(&h.marks, &h.pin_labels)
        })
        && d.time.is_finite()
        && d.heavy_until.is_finite()
        && d.others.iter().all(|h| h.heavy_until.is_finite())
        && d.residual.is_finite()
        && d.residual.abs() <= 1.
        && d.time >= 0.
        && d.loot
            .iter()
            .chain(d.others.iter().flat_map(|h| &h.loot))
            .all(|v| {
                v.p.is_finite()
                    && v.expires.is_finite()
                    && v.item.n == 1
                    && stacks(std::slice::from_ref(&v.item))
            })
        && crate::farm::valid(&d.world)
        && crate::orchard::valid(&d.world)
        && crate::kitchen::valid(d)
        && crate::rest::valid(d)
        && d.strand.valid()
        && d.water.valid()
        && d.treasure.valid()
        && d.wild.valid()
        && d.trash.iter().chain(d.others.iter().filter_map(|h| h.trash.as_ref())).all(|s| {
            s.n > 0 && s.n <= items::stack_limit(s.id) && stacks(std::slice::from_ref(s))
        })
        && d.heroes().all(|h| {
            !h.name.trim().is_empty()
                && h.character < 4
                && h.selected < 8
                && h.player.is_finite()
                && h.stats.valid()
                && h.angler.valid()
                && h.bag.len() == 64
                && h.gear.len() == 7
                && stacks(h.bag)
                && stacks(h.gear)
                && h.gear
                    .iter()
                    .enumerate()
                    .all(|(i, s)| s.n == 0 || (s.n == 1 && items::slot(s.id) == Some(i)))
                && (if h.player.abs().max_element() > crate::world::LIMIT {
                    crate::ruins::at(&d.world, h.player).is_some_and(|r| r.fits(h.player))
                } else {
                    crate::shore::footing(d.rules, &d.world, h.player, 0.)
                        || h.bag.iter().any(|s| s.id == 26 && s.n > 0)
                })
        })
        && d.world
            .settling
            .iter()
            .all(|&(i, t)| i < d.world.patches.len() && t.is_finite() && t >= 0.)
        && d.world.settling.windows(2).all(|v| v[0].0 < v[1].0)
        && d.world.fill_materials.iter().all(|&(i, id)| {
            i < d.world.patches.len() && d.world.block(i) && id != 63 && items::fill(id)
        })
        && d.world.fill_materials.windows(2).all(|v| v[0].0 < v[1].0)
        && d.world.inlets.iter().all(|p| {
            p.is_finite() && p.abs().max_element() <= crate::world::LIMIT - crate::world::INLET
        })
        && migration14::valid_blocks(&d.world)
        && d.marks
            .iter()
            .chain(&d.world.fires)
            .chain(&d.world.patches)
            .all(|p| p.is_finite())
        && d.world.nodes.iter().all(|n| {
            (n.kind <= 17 || crate::stone::resource(n.kind))
                && n.p.is_finite()
                && n.cooldown.is_finite()
        })
        && d.world.shakes.len() <= d.world.nodes.len()
        && d.world.shakes.iter().all(|s| {
            s.p.is_finite()
                && s.count <= 2
                && s.at.is_finite()
                && s.at >= 0.
                && s.at <= f64::from(d.time) + d.residual + 1e-6
                && d.world.nodes.iter().any(|n| n.kind < 2 && n.p == s.p)
        })
        && crate::industry::valid(&d.world)
        && d.world.waystone_names.iter().all(|(&i, name)| {
            d.world.built.get(i).is_some_and(|s| s.id == crate::travel::STONE)
                && !name.is_empty() && name.chars().count() <= crate::travel::NAME_LEN
                && !name.chars().any(char::is_control)
        })
        && d.world.smelts.iter().all(|(&i, b)| {
            d.world.built.get(i).is_some_and(|s| s.id == 7) && b.valid(d.time)
        })
        && d.world.chest_locks.iter().all(|(k, locks)| {
            d.world.built.get(*k).is_some_and(|site| {
                site.id == 8 && locks.iter().all(|(&i, &id)| {
                    id < crate::items::LIMIT && site.chest.get(i).is_some_and(|s| s.n == 0 || s.id == id)
                })
            })
        })
        && d.world.built.iter().all(|s| {
            (matches!(s.id,0..=9|13..=18)
                || crate::settlement::crop(s.id)
                || crate::settlement::placeable(s.id))
                && s.p.is_finite()
                && s.since.is_finite()
                && stacks(&s.chest)
                && s.chest.len() == if s.id == 8 { 100 } else { 0 }
        })
}

fn read(p: &Path, id: u64) -> Option<Island> {
    let d: Island = serde_json::from_slice(&fs::read(p).ok()?).ok()?;
    (d.id == id && valid(&d)).then_some(d)
}

fn snapshot(dir: &Path, id: u64) -> Option<(Island, PathBuf)> {
    if marker(dir, id, "deleted").exists() {
        return None;
    }
    let root=names::index(dir).ok()?.remove(&id)?;
    snapshot_at(&root,id)
}
fn snapshot_at(root:&Path,id:u64)->Option<(Island,PathBuf)>{
    snapshot_paths(root).into_iter().find_map(|p| {
        read(&p, id).map(|mut d| {
            d.spirit |= root.join("spirit").exists();
            (d, p)
        })
    })
}

pub fn load(dir: &Path, id: u64) -> Option<Island> {
    snapshot(dir, id).map(|(mut d, _)| {
        crate::dungeon::spread::upgrade(&mut d);
        d.wild.set_challenge(d.challenge);
        d.world.seed_stones(d.seed.unwrap_or(d.id), &d.water);
        d
    })
}

/// 按实际快照的落盘时间排序，而非游戏时长；恢复档也只显示一次。
pub fn list(dir: &Path) -> Vec<Entry> {
    let mut rows: Vec<_> = names::index(dir).unwrap_or_default().into_iter()
        .filter_map(|(id,root)| {
            if marker(dir,id,"deleted").exists(){return None;}
            let (d,p)=snapshot_at(&root,id)?;
            let stamp = fs::metadata(p)
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            Some((
                stamp,
                Entry {
                    id,
                    seed: d.seed.unwrap_or(id),
                    rules: d.rules,
                    spirit: d.spirit,
                    name: d.slot_title().to_owned(),
                    character: d.character,
                    time: d.time,
                },
            ))
        })
        .collect();
    rows.sort_unstable_by_key(|(stamp, e)| std::cmp::Reverse((*stamp, e.id)));
    rows.into_iter().map(|(_, e)| e).collect()
}

pub fn store(dir: &Path, d: &Island) -> io::Result<()> {
    if !valid(d) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid v18 island",
        ));
    }
    if marker(dir,d.id,"deleted").try_exists()?{return Err(io::ErrorKind::PermissionDenied.into());}
    let root=match names::index(dir)?.remove(&d.id){Some(root)=>root,None=>names::create(dir,d)?};
    let [current,tmp,backup]=snapshot_paths(&root);
    let seal=root.join("spirit");
    if seal.try_exists()? {
        if !d.spirit{return Err(io::ErrorKind::PermissionDenied.into());}
        if read(&current,d.id).is_some_and(|saved|saved.spirit){return Ok(())}
    }
    let bytes=serde_json::to_vec(d)?;
    if d.spirit{fs::File::create(seal)?.sync_all()?;}
    // 上次若在轮换中断，先保住唯一有效的临时快照，再复用临时文件名。
    let mut rotate = read(&current, d.id).is_some();
    if !rotate && read(&tmp, d.id).is_some() {
        fs::rename(&tmp, &current)?;
        rotate = true;
    }
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    if rotate {
        fs::rename(&current, backup)?;
    }
    fs::rename(tmp, current)
}

fn marker(dir: &Path, id: u64, kind: &str) -> PathBuf {
    if kind == "deleted" {
        dir.join(".deleted").join(id.to_string())
    } else {
        slot(dir, id).join(kind)
    }
}
fn mark_deleted(dir: &Path, id: u64) -> io::Result<()> {
    fs::create_dir_all(dir.join(".deleted"))?;
    fs::File::create(marker(dir, id, "deleted"))?.sync_all()
}
/// 仅删除选中编号的快照。空标记防止启动迁移把旧目录同名存档重新导入。
pub fn delete(dir: &Path, id: u64) -> io::Result<()> {
    if id == 0 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    // 先记录删除状态，避免中断后从旧快照复活。相册和其他用户文件保留。
    let root=names::index(dir)?.remove(&id).ok_or(io::ErrorKind::NotFound)?;
    mark_deleted(dir,id)?;
    let [current,tmp,backup]=snapshot_paths(&root);
    for p in [tmp,backup,current,root.join("spirit")] {
        if let Err(e) = fs::remove_file(p)
            && e.kind() != io::ErrorKind::NotFound
        {
            return Err(e);
        }
    }
    // 相册在删除世界后也可保留，保留编号可避免导入覆盖它。
    if !root.join("album").try_exists()?{
        let _=fs::remove_file(root.join(names::ID_FILE));
        let _=fs::remove_dir(root);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sandbox() -> PathBuf {
        let root = std::env::temp_dir();
        let dir = root.join(format!(
            "tide-v3-test-{}-{}",
            std::process::id(),
            new_id(&root)
        ));
        fs::create_dir(&dir).unwrap();
        dir
    }
    fn island(dir: &Path) -> Island {
        Island {
            id: new_id(dir),
            name: "晓风 Tide".into(),
            ..Default::default()
        }
    }

    #[test]
    fn v10_no_stumps_then_resume_new_kitchen_and_personal_recipes() {
        use crate::{kitchen, village, world::Node};
        let root = sandbox();
        let old = root.join("v10");
        let dir = root.join("v18");
        fs::create_dir(&old).unwrap();
        let mut d = island(&old);
        let p = d.player;
        d.world.orchard.clear();
        d.world.nodes = vec![
            Node {
                p,
                kind: 0,
                cooldown: 30.,
            },
            Node {
                p: p + macroquad::prelude::vec2(80., 0.),
                kind: 9,
                cooldown: 32.,
            },
        ];
        d.others.push(Hero {
            name: "小满".into(),
            ..Default::default()
        });
        village::bond(&mut d, 0, 0);
        let mut v = serde_json::to_value(&d).unwrap();
        v["version"] = 10.into();
        v["bonds"].as_object_mut().unwrap().remove("recipes");
        for field in ["kitchens", "rest"] {
            v.as_object_mut().unwrap().remove(field);
        }
        v["world"].as_object_mut().unwrap().remove("shakes");
        v["bonds"]["villages"][0]
            .as_object_mut()
            .unwrap()
            .remove("next_shell");
        let file = legacy_paths(&old, d.id)[0].clone();
        let bytes = serde_json::to_vec(&v).unwrap();
        fs::write(&file, &bytes).unwrap();
        import_old(&dir, &old, 10).unwrap();
        let mut a = load(&dir, d.id).unwrap();
        assert_eq!(a.world.nodes.len(), 1);
        assert_eq!(a.world.nodes[0].kind, 9);
        assert!(a.kitchens.is_empty() && !crate::rest::active(&a));
        let meal = kitchen::fixture(&mut a, p);
        kitchen::tick(&mut a, 3.);
        village::preview_learn(&mut a, 318);
        store(&dir, &a).unwrap();
        let mut b = load(&dir, d.id).unwrap();
        assert!(village::learned(&b, 318));
        assert!(b.swap_hero(1));
        assert!(!village::learned(&b, 318));
        assert_eq!(kitchen::display(&b, p), (true, None));
        kitchen::tick(&mut b, crate::food::seconds(meal) - 3.);
        assert_eq!(kitchen::display(&b, p), (false, Some(meal)));
        assert_eq!(fs::read(file).unwrap(), bytes);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn import_v9_missing_combat_clocks() {
        let root = sandbox();
        let old = root.join("v9");
        let dir = root.join("v18");
        fs::create_dir(&old).unwrap();
        let mut d = island(&old);
        d.others.push(Hero {
            name: "青禾".into(),
            ..Default::default()
        });
        crate::wild::preview(&mut d);
        let mut v = serde_json::to_value(&d).unwrap();
        v["version"] = 9.into();
        v.as_object_mut().unwrap().remove("heavy_until");
        v["others"][0]
            .as_object_mut()
            .unwrap()
            .remove("heavy_until");
        for a in v["wild"]["animals"].as_array_mut().unwrap() {
            a.as_object_mut().unwrap().remove("stun");
        }
        let file = legacy_paths(&old, d.id)[0].clone();
        let bytes = serde_json::to_vec(&v).unwrap();
        fs::write(&file, &bytes).unwrap();
        import_old(&dir, &old, 9).unwrap();
        let mut a = load(&dir, d.id).unwrap();
        assert_eq!((a.heavy_until, a.others[0].heavy_until), (0., 0.));
        a.heavy_until = 3.;
        a.others[0].heavy_until = 4.;
        store(&dir, &a).unwrap();
        let b = load(&dir, d.id).unwrap();
        assert_eq!((b.heavy_until, b.others[0].heavy_until), (3., 4.));
        assert_eq!(fs::read(file).unwrap(), bytes);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn import_v8_preserves_original_bindings_and_markers() {
        let root = sandbox();
        let old = root.join("v8");
        let dir = root.join("v18");
        fs::create_dir(&old).unwrap();
        let mut d = island(&old);
        d.rules = crate::rules::Mode::Hardcore;
        let id = d.id;
        let mut value = serde_json::to_value(&d).unwrap();
        value["version"] = 8.into();
        value["settings"].as_object_mut().unwrap().remove("snap");
        value["settings"]["keys"]["keys"]
            .as_array_mut()
            .unwrap()
            .truncate(23);
        let bytes = serde_json::to_vec(&value).unwrap();
        let file = legacy_paths(&old, id)[2].clone();
        fs::write(&file, &bytes).unwrap();
        fs::write(old.join(format!("{id}.spirit")), []).unwrap();
        fs::write(old.join(format!("{}.deleted", id + 1)), []).unwrap();
        import_old(&dir, &old, 8).unwrap();
        let a = load(&dir, id).unwrap();
        assert!(a.spirit && !a.settings.snap);
        assert_eq!(a.settings.keys, d.settings.keys);
        assert_eq!(fs::read(file).unwrap(), bytes);
        assert!(marker(&dir, id + 1, "deleted").exists());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn migrate_delete_and_seal() {
        let root = sandbox();
        let old = root.join("v7");
        let dir = root.join("v18");
        fs::create_dir(&old).unwrap();
        let d = island(&old);
        let id = d.id;
        let mut value = serde_json::to_value(&d).unwrap();
        value["version"] = 7.into();
        for k in ["rules", "seed", "spirit", "combat_until"] {
            value.as_object_mut().unwrap().remove(k);
        }
        let file = legacy_paths(&old, id)[0].clone();
        fs::write(&file, serde_json::to_vec(&value).unwrap()).unwrap();
        import_old(&dir, &old, 7).unwrap();
        let mut a = load(&dir, id).unwrap();
        assert_eq!(a.rules, crate::rules::Mode::Survival);
        assert_eq!(a.world.nodes.len(), d.world.nodes.len());
        assert_eq!(list(&dir)[0].seed, id);
        a.rules = crate::rules::Mode::Hardcore;
        a.seed = Some(0);
        store(&dir, &a).unwrap();
        a.spirit = true;
        store(&dir, &a).unwrap();
        let [current, tmp, _] = paths(&dir, id);
        fs::write(&current, b"broken").unwrap();
        assert!(load(&dir, id).unwrap().spirit);
        assert_eq!(list(&dir)[0].seed, 0);
        assert!(store(&dir, &d).is_err());
        fs::write(tmp, b"partial").unwrap();
        delete(&dir, id).unwrap();
        import_old(&dir, &old, 7).unwrap();
        assert!(
            list(&dir).is_empty() && paths(&dir, id).iter().all(|p| !p.exists()) && file.exists()
        );
        fs::remove_file(marker(&dir, id, "deleted")).unwrap();
        fs::remove_dir(dir.join(".deleted")).unwrap();
        fs::remove_file(file).unwrap();
        for p in [old, dir, root] {
            fs::remove_dir(p).unwrap();
        }
    }
    #[test]
    fn multiple_slots_newest_first() {
        let dir = sandbox();
        let legacy = dir.join("island.json");
        fs::write(&legacy, "legacy").unwrap();
        let mut a = island(&dir);
        let mut b = island(&dir);
        assert_ne!(a.id, b.id);
        assert_eq!(Island::default().id, 0);
        assert_eq!(a.settings.size, 1);
        a.character = 2;
        a.time = 500.;
        b.time = 100.;
        store(&dir, &a).unwrap();
        store(&dir, &b).unwrap();
        // 模拟先建的岛最近又被玩过，无需依赖文件系统的时钟粒度。
        fs::File::options()
            .write(true)
            .open(&paths(&dir, b.id)[0])
            .unwrap()
            .set_modified(UNIX_EPOCH + std::time::Duration::from_secs(86400))
            .unwrap();
        let entries = list(&dir);
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries[0],
            Entry {
                id: a.id,
                seed: a.id,
                rules: Default::default(),
                spirit: false,
                name: a.name,
                character: 2,
                time: 500.
            }
        );
        assert_eq!(entries[1].id, b.id);
        assert_eq!(fs::read_to_string(legacy).unwrap(), "legacy");
    }

    #[test]
    fn fill_material_indices_are_checked() {
        let mut d = island(&sandbox());
        d.world.patches.push(Vec2::new(580., 20.));
        assert!(d.world.construct(286, Vec2::new(660., 20.), 0., true));
        assert!(d.world.construct(287, Vec2::new(740., 20.), 0., true));
        assert!(valid(&d));
        for invalid in [
            vec![(0, 286)],
            vec![(1, 285)],
            vec![(1, 286), (1, 287)],
            vec![(2, 287), (1, 286)],
            vec![(3, 286)],
        ] {
            d.world.fill_materials = invalid;
            assert!(!valid(&d));
        }
    }

    #[test]
    fn at_sea_and_backup_recovery() {
        let dir = sandbox();
        let mut a = island(&dir);
        a.player = (-12..=12)
            .map(|x| Vec2::new(x as f32 * 240., -1630.))
            .find(|&p| !a.world.walkable(p))
            .unwrap();
        assert!(store(&dir, &a).is_err());
        a.bag[63] = Stack {
            id: 26,
            n: 1,
            ..Default::default()
        };
        a.gear[0] = Stack {
            id: 40,
            n: 1,
            ..Default::default()
        };
        a.selected = 7;
        a.settings.follow = false;
        a.marks.push(a.player);
        store(&dir, &a).unwrap();
        let [current, tmp, backup] = paths(&dir, a.id);
        fs::rename(&current, &tmp).unwrap();
        assert_eq!(list(&dir).len(), 1);
        let restored = load(&dir, a.id).unwrap();
        assert_eq!(restored.player, a.player);
        assert_eq!(restored.bag, a.bag);
        assert_eq!(restored.gear, a.gear);
        assert_eq!(restored.selected, 7);
        assert_eq!(restored.settings, a.settings);
        assert_eq!(restored.marks, a.marks);
        a.time = 20.;
        store(&dir, &a).unwrap();
        assert!(backup.exists());
        fs::write(&current, "partial").unwrap();
        assert_eq!(load(&dir, a.id).unwrap().time, 0.);
        store(&dir, &a).unwrap();
        assert_eq!(list(&dir).len(), 1);
        assert_eq!(load(&dir, a.id).unwrap().time, 20.);
    }

    #[test]
    fn rejects_cross_slot_and_invalid_inventory() {
        let dir = sandbox();
        let mut a = island(&dir);
        store(&dir, &a).unwrap();
        let b = new_id(&dir);
        fs::create_dir(slot(&dir, b)).unwrap();
        fs::copy(&paths(&dir, a.id)[0], &paths(&dir, b)[0]).unwrap();
        assert!(load(&dir, b).is_none());
        a.bag.pop();
        assert!(store(&dir, &a).is_err());
        assert_eq!(load(&dir, a.id).unwrap().bag.len(), 64);
        assert_eq!(list(&dir).len(), 1);
    }
}

#[test]
fn v14_machine_stock_and_excess_survive_first_import() {
    use crate::industry::{Unit, catalog::*};
    use macroquad::prelude::vec2;
    let root = std::env::temp_dir().join(format!("tide-migrate15-{}", getrandom::u64().unwrap()));
    let (old, dir) = (root.join("v14"), root.join("v18"));
    fs::create_dir_all(&old).unwrap();
    let mut d = Island {
        id: 735,
        name: "风帆".into(),
        version: 14,
        ..Default::default()
    };
    let mut g = Unit::new(GENERATOR, vec2(20., 20.));
    g.input = vec![Stack::default(); 12];
    g.output = vec![Stack::default(); 8];
    let stack = |id, n| Stack {
        id,
        n,
        ..Default::default()
    };
    g.input[8] = stack(FUEL, 55);
    g.input[10] = stack(LUBE, 99);
    g.output[7] = stack(18, 12);
    g.oil = 62.;
    g.fuel = 71.;
    d.world.factory.units.push(g);
    d.marks.push(vec2(70., 48.));
    let mut old_data = serde_json::to_value(&d).unwrap();
    for name in ["belt_direction", "pin_labels"] {
        old_data.as_object_mut().unwrap().remove(name);
    }
    let bytes = serde_json::to_vec(&old_data).unwrap();
    fs::write(&legacy_paths(&old, d.id)[0], &bytes).unwrap();
    import_old(&dir, &old, 14).unwrap();
    let loaded = load(&dir, d.id).unwrap();
    assert_eq!(loaded.marks, d.marks);
    let u = &loaded.world.factory.units[0];
    assert_eq!(u.input, [stack(FUEL, 55)]);
    assert_eq!((u.lube, u.oil, u.fuel), (stack(LUBE, 99), 62., 71.));
    assert_eq!(u.returns, [stack(18, 12)]);
    assert!(u.output.is_empty());
    assert_eq!(fs::read(&legacy_paths(&old, d.id)[0]).unwrap(), bytes);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn v15_tray_contents_and_occupied_dungeon_survive_upgrade() {
    use crate::{
        dungeon,
        industry::{Unit, catalog::*},
        ruins,
    };
    let root = std::env::temp_dir().join(format!("tide-migrate16-{}", getrandom::u64().unwrap()));
    let (old, dir) = (root.join("v15"), root.join("v18"));
    fs::create_dir_all(&old).unwrap();
    let mut d = Island {
        id: 875,
        name: "遗迹".into(),
        version: 15,
        ..Default::default()
    };
    let mut u = Unit::new(FARM, macroquad::prelude::vec2(20., 20.));
    let stack = |id, n| Stack {
        id,
        n,
        ..Default::default()
    };
    u.input = vec![stack(67, 2)];
    u.output = vec![stack(4, 9)];
    u.lube = stack(LUBE, 10);
    u.plants.clear();
    d.world.factory.units.push(u);
    let id = d
        .world
        .isles
        .iter()
        .position(|i| dungeon::site(&d.world.isles, i))
        .unwrap();
    let isle = d.world.isles[id];
    let gate = ruins::enter(&d.world, isle.p, isle.p).unwrap();
    let legacy = dungeon::Plan::legacy(&isle, 0);
    d.player = ruins::at(&d.world, gate).unwrap().offset + legacy.start;
    let bytes = serde_json::to_vec(&d).unwrap();
    fs::write(&legacy_paths(&old, d.id)[0], &bytes).unwrap();
    import_old(&dir, &old, 15).unwrap();
    let mut x = load(&dir, d.id).unwrap();
    let u = &x.world.factory.units[0];
    assert_eq!(u.plants[0].crop, 13);
    assert_eq!(u.returns, [stack(67, 1), stack(4, 9), stack(LUBE, 10)]);
    assert_eq!(*ruins::plan(&x.world, &isle), legacy);
    assert_eq!(x.player, d.player);
    ruins::renew(&mut x, id);
    let room = ruins::at(&x.world, x.player).unwrap();
    assert!(room.plan.cave.is_some() && room.fits(x.player));
    assert_eq!(fs::read(&legacy_paths(&old, d.id)[0]).unwrap(), bytes);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn import_v17_without_new_fields_then_roundtrip_seeds_and_scale() {
    let root = std::env::temp_dir().join(format!("tide-181-{}", getrandom::u64().unwrap()));
    let (old, dir) = (root.join("v17"), root.join("v18"));
    fs::create_dir_all(&old).unwrap();
    let d = Island {
        id: 874,
        name: "青田".into(),
        version: 17,
        ..Default::default()
    };
    let mut v = serde_json::to_value(&d).unwrap();
    v["settings"].as_object_mut().unwrap().remove("ui_scale");
    v["settings"].as_object_mut().unwrap().remove("view_range");
    let bytes = serde_json::to_vec(&v).unwrap();
    fs::write(&legacy_paths(&old, d.id)[0], &bytes).unwrap();
    import_old(&dir, &old, 17).unwrap();
    let mut x = load(&dir, d.id).unwrap();
    assert_eq!(x.settings.ui_scale, Settings::default().ui_scale);
    assert_eq!(x.settings.view_range, 0);
    x.settings.view_range = 2;
    x.settings.ui_scale = 2;
    for id in 422..=427 {
        assert!(crate::items::add(&mut x.bag, id, 1));
    }
    for id in 19..=21 {
        x.world.built.push(crate::craft::Site {
            id,
            p: macroquad::prelude::vec2(40. * (id - 19) as f32, 0.),
            since: x.time,
            vertical: false,
            chest: vec![],
        });
    }
    assert!(valid(&x));
    let bytes_new = serde_json::to_vec(&x).unwrap();
    let loaded: Island = serde_json::from_slice(&bytes_new).unwrap();
    assert!(valid(&loaded));
    assert_eq!(loaded.settings.ui_scale, 2);
    assert_eq!(loaded.settings.view_range, 2);
    assert_eq!(fs::read(&legacy_paths(&old, d.id)[0]).unwrap(), bytes);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn titled_world_survives_character_changes_and_duplicate_names(){
    let temp=std::env::temp_dir().join(format!("tide-title-{}",getrandom::u64().unwrap()));
    let mut d=Island{id:41,name:"阿澈".into(),title:"新的世界".into(),..Default::default()};
    store(&temp,&d).unwrap();
    assert!(d.add_hero("小满".into(),2));
    assert_eq!(d.slot_title(),"新的世界");
    d.id=42;
    store(&temp,&d).unwrap();
    let entries=list(&temp);
    assert_eq!(entries.len(),2);
    assert!(entries.iter().all(|e|e.name=="新的世界"));
    assert_eq!(load(&temp,41).unwrap().name,"阿澈");
    assert_eq!(load(&temp,42).unwrap().name,"小满");
    d.title.clear();
    assert!(d.swap_hero(1));
    assert_eq!(d.slot_title(),"小满");
    fs::remove_dir_all(temp).unwrap();
}
