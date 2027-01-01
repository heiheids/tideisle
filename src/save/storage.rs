//! 存档位置与旧目录迁移。目录名采用世界名，编号用于识别同名世界。
use super::{EXTENSIONS, VERSION, album, backup, import_old, mark_deleted, marker, new_id};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
};

pub fn folder() -> PathBuf {
    // Windows 从快捷方式启动也以 EXE 为准。Android 的 APK 目录不可写，HOME 由 Activity 设为 filesDir。
    #[cfg(not(any(target_os = "android", target_os = "macos")))]
    let base = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_owned));
    // Finder 启动时工作目录不固定，签名后的 .app 内也不应写入用户数据。
    #[cfg(target_os = "macos")]
    let base = std::env::home_dir().map(|home| home.join("Library/Application Support/TideIsle"));
    #[cfg(target_os = "android")]
    let base = std::env::var_os("HOME").map(PathBuf::from);
    base.unwrap_or_else(|| PathBuf::from(".")).join("Saves")
}

pub(super) fn slot(dir: &Path, id: u64) -> PathBuf {
    super::names::index(dir)
        .ok()
        .and_then(|mut index| index.remove(&id))
        .unwrap_or_else(|| dir.join(id.to_string()))
}

pub(super) fn legacy_paths(dir: &Path, id: u64) -> [PathBuf; 3] {
    EXTENSIONS.map(|ext| dir.join(format!("{id}.{ext}")))
}

pub(super) fn legacy_ids(old: &Path) -> io::Result<BTreeSet<u64>> {
    let mut ids = BTreeSet::new();
    if !old.try_exists()? {
        return Ok(ids);
    }
    for f in fs::read_dir(old)? {
        let f = f?;
        let name = f.file_name();
        let Some((stem, ext)) = name.to_str().and_then(|s| s.rsplit_once('.')) else {
            continue;
        };
        if let Ok(id) = stem.parse::<u64>()
            && id != 0
            && stem == id.to_string()
            && (EXTENSIONS.contains(&ext) || matches!(ext, "spirit" | "deleted" | "album"))
        {
            ids.insert(id);
        }
    }
    Ok(ids)
}

// 复制真实存在的文件。写入完成后恢复原修改时间，防止“继续游戏”随迁移顺序改变。
fn copy_file(src: &Path, dst: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(src)?;
    if !meta.is_file() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut input = fs::File::open(src)?;
    let mut output = fs::File::create_new(dst)?;
    if io::copy(&mut input, &mut output)? != meta.len() {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    output.set_modified(meta.modified()?)?;
    output.sync_all()
}

// 同一岛的快照、只读标记和照片全部就绪后再发布。半途失败的临时目录不会被列表识别。
fn copy_slot(old: &Path, dir: &Path, id: u64) -> io::Result<()> {
    let target = slot(dir, id);
    let deleted = old.join(format!("{id}.deleted")).try_exists()?;
    // 已删除世界的照片也要能在中断后重试，绝不能恢复已删除的进度。
    if target.try_exists()? || (!deleted && marker(dir, id, "deleted").try_exists()?) {
        return Ok(());
    }
    let photos = old.join(format!("{id}.album"));
    if deleted {
        mark_deleted(dir, id)?;
        if !photos.try_exists()? {
            return Ok(());
        }
    }
    fs::create_dir_all(dir)?;
    let stage = dir.join(format!(".import-{id}-{}", new_id(dir)));
    fs::create_dir(&stage)?;
    let result = (|| {
        if !deleted {
            for (src, ext) in legacy_paths(old, id).into_iter().zip(EXTENSIONS) {
                if src.try_exists()? {
                    copy_file(&src, &stage.join(format!("island.{ext}")))?;
                }
            }
            if old.join(format!("{id}.spirit")).try_exists()? {
                backup::write_new(&stage.join("spirit"), &[])?;
            }
        }
        if photos.try_exists()? {
            let dest = stage.join("album");
            fs::create_dir(&dest)?;
            for key in album::index(&photos)?.0 {
                let file = album::filename(key);
                copy_file(&photos.join(&file), &dest.join(file))?;
            }
        }
        fs::rename(&stage, &target)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}

#[cfg(target_os = "macos")]
mod portable;

pub fn prepare(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    #[cfg(target_os = "macos")]
    if dir == folder() {
        let exe = std::env::current_exe()?;
        if let Some(parent) = exe.parent() {
            portable::import(&parent.join("Saves"), dir)?;
        }
    }
    if let Some(base) = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("HOME")) {
        migrate(dir, &PathBuf::from(base).join("TideIsle"))?;
    }
    super::names::upgrade(dir)
}

fn migrate(dir: &Path, legacy: &Path) -> io::Result<()> {
    let done = dir.join(".migrated-v18");
    if done.try_exists()? {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let old = legacy.join("v18");
    let book = dir.join("characters.json");
    if !book.try_exists()? && old.join("characters.json").try_exists()? {
        let tmp = dir.join(format!(".characters-{}", new_id(dir)));
        if let Err(err) =
            copy_file(&old.join("characters.json"), &tmp).and_then(|_| fs::rename(&tmp, &book))
        {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
    }
    for id in legacy_ids(&old)? {
        copy_slot(&old, dir, id)?;
    }
    for id in legacy_ids(&old.join("visits"))? {
        copy_slot(&old.join("visits"), &dir.join("visits"), id)?;
    }
    for version in (3..VERSION).rev() {
        import_old(dir, &legacy.join(format!("v{version}")), version)?;
    }
    // 复制整份 Saves 到另一台机器时不再混入那台机器的老岛屿。
    backup::write_new(&done, b"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{self, Island};
    #[cfg(target_os = "macos")]
    #[test]
    fn mac_saves_are_outside_the_app_bundle() {
        let root = std::env::home_dir().unwrap();
        assert_eq!(folder(), root.join("Library/Application Support/TideIsle/Saves"));
    }
    #[test]
    fn first_launch_preserves_roster_recovery_seals_albums_and_deletions() {
        let temp =
            std::env::temp_dir().join(format!("tide-portable-{}", getrandom::u64().unwrap()));
        let old = temp.join("TideIsle/v18");
        let dir = temp.join("游戏/Saves");
        fs::create_dir_all(&old).unwrap();
        let mut d = Island {
            id: 41,
            profile: 7,
            name: "小满".into(),
            title: "海岛".into(),
            ..Default::default()
        };
        let data = serde_json::to_vec(&d).unwrap();
        let roster =
            br#"{"heroes":[{"id":7,"name":"Sam","character":0}],"last":7,"islands":{"41":7}}"#;
        fs::write(old.join("characters.json"), roster).unwrap();
        fs::write(old.join("41.json"), b"crash").unwrap();
        fs::write(old.join("41.bak"), &data).unwrap();
        fs::write(old.join("41.spirit"), []).unwrap();
        fs::write(old.join("42.deleted"), []).unwrap();
        d.id = 43;
        fs::write(old.join("43.tmp"), serde_json::to_vec(&d).unwrap()).unwrap();
        d.id = 44;
        fs::write(old.join("44.json"), serde_json::to_vec(&d).unwrap()).unwrap();
        d.coins = 88;
        save::store(&dir, &d).unwrap();
        for base in [&old, &old.join("visits")] {
            let album = base.join("41.album");
            fs::create_dir_all(&album).unwrap();
            fs::write(album.join(album::filename(9)), b"image").unwrap();
        }
        migrate(&dir, &temp.join("TideIsle")).unwrap();
        let a = save::load(&dir, 41).unwrap();
        assert!(a.spirit && a.profile == 7 && a.title == "海岛");
        assert!(marker(&dir, 42, "deleted").exists());
        assert!(save::load(&dir, 43).is_some());
        assert_eq!(save::load(&dir, 44).unwrap().coins, 88);
        assert_eq!(save::list(&dir).len(), 3);
        for base in [&dir, &dir.join("visits")] {
            assert_eq!(
                fs::read(album::folder(base, 41).join(album::filename(9))).unwrap(),
                b"image"
            );
        }
        assert_eq!(fs::read(dir.join("characters.json")).unwrap(), roster);
        assert_eq!(fs::read(old.join("41.bak")).unwrap(), data);
        assert_eq!(
            fs::metadata(old.join("41.bak"))
                .unwrap()
                .modified()
                .unwrap(),
            fs::metadata(dir.join("41/island.bak"))
                .unwrap()
                .modified()
                .unwrap()
        );
        save::delete(&dir, 43).unwrap();
        migrate(&dir, &temp.join("TideIsle")).unwrap();
        assert!(!slot(&dir, 43).exists());
        assert!(old.join("43.tmp").is_file());
        fs::remove_dir_all(temp).unwrap();
    }
    #[test]
    fn new_id_and_reads_leave_no_empty_directories() {
        let dir = std::env::temp_dir().join(format!("tide-read-{}", getrandom::u64().unwrap()));
        let id = save::new_id(&dir);
        assert!(save::load(&dir, id).is_none() && !dir.exists());
        assert_eq!(folder().file_name().unwrap(), "Saves");
    }
}
