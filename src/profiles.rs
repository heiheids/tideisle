//! 本机角色册只保存身份与上次选择。角色的全部可变物资保存在各自 Island/Hero 内。
use crate::{
    input::Controls,
    save::{self, Entry, Island},
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
mod multiplayer;
mod screen;
pub use multiplayer::Connect;
const MAX: usize = 8;

#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: u64,
    pub name: String,
    pub character: usize,
}
impl Profile {
    // 只在当前岛寻找角色。只允许没有编号的旧存档按名称和外观认领。
    fn index(&self, d: &Island) -> Option<usize> {
        let people = || {
            std::iter::once((d.profile, d.name.as_str(), d.character)).chain(
                d.others
                    .iter()
                    .map(|h| (h.profile, h.name.as_str(), h.character)),
            )
        };
        people()
            .position(|(id, n, _)| id == self.id && !n.starts_with('·'))
            .or_else(|| {
                people()
                    .position(|(id, n, skin)| id == 0 && n == self.name && skin == self.character)
            })
    }
    pub fn enter(&self, d: &mut Island) -> bool {
        if d.spirit {
            return true;
        }
        if let Some(i) = self.index(d) {
            if !d.swap_hero(i) {
                return false;
            }
        } else if !d.add_hero(self.name.clone(), self.character) {
            return false;
        }
        d.profile = self.id;
        true
    }
}
#[derive(Default, Serialize, Deserialize, Clone)]
struct Book {
    heroes: Vec<Profile>,
    last: u64,
    islands: BTreeMap<u64, u64>,
}
impl Book {
    fn add(&mut self, name: &str, character: usize, id: u64) -> bool {
        let name = name.trim();
        if name.is_empty()
            || name.chars().any(char::is_control)
            || name.starts_with('·')
            || name.chars().count() > 12
            || character >= 4
            || self.heroes.len() >= MAX
            || self.heroes.iter().any(|h| {
                if id != 0 {
                    h.id == id
                } else {
                    h.name == name && h.character == character
                }
            })
        {
            return false;
        }
        let id = if id != 0 {
            id
        } else {
            getrandom::u64()
                .unwrap_or_else(|_| save::new_id(Path::new(".")))
                .max(1)
        };
        self.heroes.push(Profile {
            id,
            name: name.into(),
            character,
        });
        self.last = id;
        true
    }
    fn write(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let temp = dir.join("characters.tmp");
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, dir.join("characters.json"))
    }
}

#[derive(Default, PartialEq, Copy, Clone)]
pub enum Page {
    #[default]
    Closed,
    Manage,
    New,
    Switch,
    Network,
}
#[derive(Default, Copy, Clone)]
pub enum After {
    #[default]
    Title,
    Saves,
    Setup,
    Profiles(Page),
    Load(u64),
}
pub enum Action {
    None,
    Close,
    Create,
    Play,
}
#[derive(Default)]
pub struct Front {
    dir: PathBuf,
    book: Book,
    pub page: Page,
    pub after: After,
    pub net: multiplayer::Fields,
    selected: usize,
    confirm: bool,
    pub failed: bool,
    pub from_title: bool,
}
impl Front {
    pub fn open(dir: &Path, entries: &[Entry]) -> Self {
        let mut f = Self {
            dir: dir.into(),
            ..Default::default()
        };
        let roster = dir.join("characters.json");
        if let Ok(bytes) = fs::read(&roster) {
            match serde_json::from_slice::<Book>(&bytes) {
                Ok(b)
                    if b.heroes.len() <= MAX
                        && b.heroes.iter().all(|h| h.character < 4 && h.id != 0) =>
                {
                    f.book = b
                }
                _ => {
                    f.failed = true;
                    return f;
                }
            }
        } else if roster.try_exists().unwrap_or(true) {
            f.failed = true;
            return f;
        } else {
            // 首次升级不改写任何岛屿。优先导入最近游玩的本地角色，不导入房客。
            for e in entries {
                if f.book.heroes.len() == MAX {
                    break;
                }
                f.read_island(e.id);
            }
            f.book.last = f.book.heroes.first().map_or(0, |h| h.id);
            f.failed = f.book.write(dir).is_err();
        }
        f.select_last(0);
        f
    }
    fn read_island(&mut self, id: u64) {
        if let Some(d) = save::load(&self.dir, id) {
            self.book.add(&d.name, d.character, d.profile);
            for h in &d.others {
                self.book.add(&h.name, h.character, h.profile);
            }
            if let Some(h) = self.book.heroes.iter().find(|h| h.index(&d) == Some(0)) {
                self.book.islands.insert(id, h.id);
            }
        }
    }
    // 导入整岛时只登记可用身份，随身物品保留在原存档内。
    pub fn import(&mut self, id: u64) {
        if self.failed {
            return;
        }
        self.read_island(id);
        self.select_last(id);
        self.remember(id);
    }
    pub fn current(&self) -> Option<&Profile> {
        self.book.heroes.get(self.selected)
    }
    pub fn select_last(&mut self, island: u64) {
        let id = self
            .book
            .islands
            .get(&island)
            .copied()
            .unwrap_or(self.book.last);
        self.selected = self
            .book
            .heroes
            .iter()
            .position(|h| h.id == id)
            .unwrap_or(0);
    }
    pub fn remember(&mut self, island: u64) {
        let Some(id) = self.current().map(|h| h.id) else {
            return;
        };
        self.book.last = id;
        if island != 0 {
            self.book.islands.insert(island, id);
        }
        self.failed = self.book.write(&self.dir).is_err();
    }
    pub fn create(&mut self, name: &str, skin: usize) -> bool {
        let mut b = self.book.clone();
        if !b.add(name, skin, 0) {
            return false;
        }
        if self.failed || b.write(&self.dir).is_err() {
            self.failed = true;
            return false;
        }
        self.selected = b.heroes.len() - 1;
        self.book = b;
        true
    }
    fn delete(&mut self) {
        let mut b = self.book.clone();
        let removed = b.heroes.remove(self.selected);
        b.islands.retain(|_, id| *id != removed.id);
        if b.last == removed.id {
            b.last = b.heroes.first().map_or(0, |h| h.id);
        }
        if !self.failed && b.write(&self.dir).is_ok() {
            self.book = b;
            self.select_last(0);
        } else {
            self.failed = true
        }
    }
    pub fn show(&mut self, p: Page) {
        self.page = p;
        self.confirm = false;
    }
    pub fn empty(&self) -> bool {
        self.book.heroes.is_empty()
    }
    pub fn demo() -> Self {
        let mut f = Self::default();
        for (i, n) in ["青禾", "阿澈", "小满"].iter().enumerate() {
            f.book.add(n, i, i as u64 + 1);
        }
        f
    }
}
#[test]
fn profiles_keep_inventory_local_and_never_recycle_deleted_id() {
    let dir = std::env::temp_dir().join(format!("isle-profiles-{}", getrandom::u64().unwrap()));
    let mut f = Front::open(&dir, &[]);
    assert!(f.create("小满", 1));
    let first = f.current().unwrap().clone();
    let mut a = Island {
        name: "小满".into(),
        character: 1,
        ..Default::default()
    };
    let mut b = Island {
        name: "小满".into(),
        character: 1,
        ..Default::default()
    };
    assert!(first.enter(&mut a));
    f.remember(71);
    assert!(crate::items::add(&mut a.bag, 11, 6));
    let saved = a.bag.clone();
    assert!(first.enter(&mut b));
    assert_ne!(b.bag, saved);
    for i in 1..8 {
        assert!(f.create(&format!("岛民{i}"), 0));
    }
    assert!(!f.create("九", 0));
    assert!(f.current().unwrap().enter(&mut a));
    assert_ne!(a.bag, saved);
    let mut f = Front::open(&dir, &[]);
    f.select_last(71);
    assert!(f.current().unwrap().enter(&mut a));
    assert_eq!(a.bag, saved);
    f.delete();
    assert!(f.create("小满", 1));
    assert_ne!(first.id, f.current().unwrap().id);
    assert!(f.current().unwrap().enter(&mut a));
    assert_ne!(a.bag, saved);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn old_save_migrates_local_heroes_only_and_keeps_chest() {
    use crate::{items, world::SPAWN};
    let dir = std::env::temp_dir().join(format!("isle-upgrade-{}", getrandom::u64().unwrap()));
    let mut d = Island {
        id: 14,
        name: "旧角色".into(),
        ..Default::default()
    };
    d.world.nodes.clear();
    d.world.orchard.clear();
    assert!(d.world.place(8, SPAWN, 0.));
    assert!(items::add(&mut d.world.built[0].chest, 10, 19));
    assert!(items::add(&mut d.bag, 11, 7));
    assert!(d.add_hero("新岛民".into(), 1));
    d.others.push(save::Hero {
        name: "·访客".into(),
        ..Default::default()
    });
    save::store(&dir, &d).unwrap();
    let mut f = Front::open(&dir, &save::list(&dir));
    assert_eq!(f.book.heroes.len(), 2);
    assert_eq!(f.current().unwrap().name, "新岛民");
    assert_eq!(save::load(&dir, 14).unwrap().profile, 0);
    f.selected = 1;
    assert!(f.current().unwrap().enter(&mut d));
    assert_eq!(items::count(&d.bag, 11), 7);
    f.remember(14);
    save::store(&dir, &d).unwrap();
    let mut d = save::load(&dir, 14).unwrap();
    assert_ne!(d.profile, 0);
    f.selected = 0;
    assert!(f.current().unwrap().enter(&mut d));
    assert_eq!(items::count(&d.bag, 11), 0);
    assert_eq!(items::count(&d.world.built[0].chest, 10), 19);
    f.select_last(14);
    assert!(f.current().unwrap().enter(&mut d));
    assert_eq!(items::count(&d.bag, 11), 7);
    fs::remove_dir_all(dir).unwrap();
}
