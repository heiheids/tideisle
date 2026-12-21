//! 世界名只决定目录的可读部分。world.id 让角色册、相册和快照始终按同一个编号关联。
use super::{Island, backup, marker, read, snapshot_paths};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

pub(super) const ID_FILE: &str = "world.id";

/// Windows 不允许的字符在目录名中替换，游戏内的标题原样保存。
fn safe_name(title: &str, en: bool) -> String {
    let mut name = String::new();
    for c in title.trim().chars() {
        if name.len() >= 128 {
            break;
        }
        name.push(if c.is_control() || "<>:\"/\\|?*".contains(c) {
            '_'
        } else {
            c
        });
    }
    name.truncate(name.trim_end_matches(['.', ' ']).len());
    if name.is_empty() {
        return super::default_title(en).into();
    }
    let key = name
        .split('.')
        .next()
        .unwrap()
        .trim_end()
        .to_ascii_uppercase();
    let device = matches!(
        key.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        key.strip_prefix(prefix).is_some_and(|n| {
            matches!(
                n,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    });
    if device
        || name.starts_with('.')
        || name.eq_ignore_ascii_case("visits")
        || name.eq_ignore_ascii_case("characters.json")
        || name.eq_ignore_ascii_case("characters.tmp")
    {
        name.insert(0, '_');
    }
    name
}

// 不跟随指向 Saves 外部的目录链接，也不把系统目录或临时导入目录列为世界。
fn directories(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let files = match fs::read_dir(dir) {
        Ok(files) => files,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut roots = Vec::new();
    for entry in files {
        let entry = entry?;
        let file = entry.file_name();
        let name = file.to_string_lossy();
        if name.starts_with('.')
            || name.eq_ignore_ascii_case("visits")
            || !entry.file_type()?.is_dir()
        {
            continue;
        }
        roots.push(entry.path());
    }
    roots.sort();
    Ok(roots)
}
fn identity(root: &Path) -> Option<u64> {
    let file = root.join(ID_FILE);
    if file.is_file() {
        return fs::read_to_string(file).ok()?.trim().parse().ok();
    }
    // 0.18.26 的编号目录没有 world.id。仍按原编号读，快照另做内容校验。
    root.file_name()?.to_str()?.parse().ok()
}

pub(super) fn index(dir: &Path) -> io::Result<BTreeMap<u64, PathBuf>> {
    let mut map = BTreeMap::new();
    for root in directories(dir)? {
        if let Some(id) = identity(&root).filter(|&id| id != 0) {
            map.entry(id).or_insert(root);
        }
    }
    Ok(map)
}

/// 创建和迁移都只使用一级目录。同名世界按 (2)、(3) 顺延，绝不复用别人的目录。
fn allocate(dir: &Path, d: &Island, old: Option<&Path>) -> io::Result<PathBuf> {
    let stem = safe_name(d.slot_title(), d.en);
    for n in 1u32.. {
        let target = if n == 1 {
            dir.join(&stem)
        } else {
            dir.join(format!("{stem} ({n})"))
        };
        if let Some(source) = old {
            if target == source {
                return Ok(target);
            }
            if target.try_exists()? {
                continue;
            }
            match fs::rename(source, &target) {
                Ok(()) => return Ok(target),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        match fs::create_dir(&target) {
            Ok(()) => {
                if let Err(e) =
                    backup::write_new(&target.join(ID_FILE), d.id.to_string().as_bytes())
                {
                    let _ = fs::remove_dir(&target);
                    return Err(e);
                }
                return Ok(target);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

pub(super) fn create(dir: &Path, d: &Island) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    allocate(dir, d, None)
}

/// 整目录改名，保留主档时间、备份、极限封存标记、相册和用户额外放入的文件。
/// 先写编号再改名，若目录被占用，旧位置仍能读档，下次启动再试。
pub(super) fn upgrade(dir: &Path) -> io::Result<()> {
    for root in directories(dir)? {
        let Some(id) = identity(&root) else { continue };
        if id == 0 || root != dir.join(id.to_string()) || marker(dir, id, "deleted").try_exists()? {
            continue;
        }
        let Some(world) = snapshot_paths(&root).iter().find_map(|p| read(p, id)) else {
            continue;
        };
        let tag = root.join(ID_FILE);
        if !tag.try_exists()? {
            backup::write_new(&tag, id.to_string().as_bytes())?;
        }
        allocate(dir, &world, Some(&root))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{self, load, store};
    fn scratch() -> PathBuf {
        std::env::temp_dir().join(format!("isle-name-{}", getrandom::u64().unwrap()))
    }
    fn world(id: u64, title: &str) -> Island {
        Island {
            id,
            title: title.into(),
            name: "岛民".into(),
            coins: id as u32,
            ..Default::default()
        }
    }
    #[test]
    fn migrate_numbered_folder_keeps_backup_album_and_seal() {
        let dir = scratch();
        let old = dir.join("502");
        fs::create_dir_all(old.join("album")).unwrap();
        let d = world(502, "月牙湾");
        let data = serde_json::to_vec(&d).unwrap();
        fs::write(old.join("island.json"), b"broken").unwrap();
        fs::write(old.join("island.bak"), &data).unwrap();
        fs::write(old.join("spirit"), []).unwrap();
        fs::write(old.join("album/treasure.png"), b"photo").unwrap();
        fs::write(dir.join(".migrated-v18"), []).unwrap();
        save::prepare(&dir).unwrap();
        save::prepare(&dir).unwrap();
        assert!(load(&dir, 502).unwrap().spirit);
        assert_eq!(fs::read(dir.join("月牙湾/island.bak")).unwrap(), data);
        assert_eq!(
            fs::read(dir.join("月牙湾/album/treasure.png")).unwrap(),
            b"photo"
        );
        assert!(!old.exists());
        assert_eq!(save::list(&dir).len(), 1);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn disambiguate_duplicate_names_and_preserve_custom_titles() {
        let dir = scratch();
        for i in 1..=3 {
            store(&dir, &world(i, "New World")).unwrap();
        }
        let mut a = load(&dir, 2).unwrap();
        a.coins = 75;
        a.en = false;
        store(&dir, &a).unwrap();
        for (i, name) in [(1, "New World"), (2, "New World (2)"), (3, "New World (3)")] {
            assert_eq!(index(&dir).unwrap()[&i], dir.join(name));
            assert_eq!(
                load(&dir, i).unwrap().coins,
                if i == 2 { 75 } else { i as u32 }
            );
        }
        save::delete(&dir, 1).unwrap();
        assert_eq!(load(&dir, 2).unwrap().title, "New World");
        store(&dir, &world(4, "A:B?")).unwrap();
        store(&dir, &world(5, "A/B?")).unwrap();
        assert!(dir.join("A_B_/island.json").is_file());
        assert!(dir.join("A_B_ (2)/island.json").is_file());
        assert_eq!(load(&dir, 5).unwrap().title, "A/B?");
        store(&dir, &world(6, "2026")).unwrap();
        upgrade(&dir).unwrap();
        assert_eq!(index(&dir).unwrap()[&6], dir.join("2026"));
        assert!(load(&dir, 2026).is_none());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn safe_portable_names() {
        for (value, expected) in [
            ("CON.txt", "_CON.txt"),
            ("Nul", "_Nul"),
            (".deleted", "_.deleted"),
            ("..", "New World"),
            ("  Sunset.  ", "Sunset"),
            ("visits", "_visits"),
            ("海 风", "海 风"),
            ("characters.json", "_characters.json"),
        ] {
            assert_eq!(safe_name(value, true), expected);
        }
        assert_eq!(safe_name("...", false), "新的世界");
        assert_eq!(
            Path::new(&safe_name("../x\\y:|?*", true))
                .components()
                .count(),
            1
        );
    }
}
