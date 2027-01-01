//! 旧 macOS 版本把整份 Saves 放在可执行文件旁。角色册与世界编号相互关联，
//! 只向空目录整批迁移，不与新存档混合，不移动或删除旧文件。
use super::{Path, copy_file, fs, io};

pub(super) fn import(old: &Path, dir: &Path) -> io::Result<()> {
    if old == dir || fs::read_dir(dir)?.next().transpose()?.is_some() {
        return Ok(());
    }
    match fs::symlink_metadata(old) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
        Ok(meta) if !meta.is_dir() => return Err(io::ErrorKind::InvalidData.into()),
        Ok(_) => {}
    }
    let parent = dir.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let stage = parent.join(format!(".portable-{}", super::new_id(dir)));
    fs::create_dir(&stage)?;
    // 在同一文件系统内发布。若另一实例已写入新目录，rename 不会覆盖非空目录。
    let result = copy_tree(old, &stage, 0).and_then(|_| fs::rename(&stage, dir));
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}

// 仅复制存档布局中的普通文件，保留主档、恢复快照、封存标记、相册和访客数据。
// 最深为 visits/<世界>/album。拒绝符号链接，避免跟随到存档以外。
fn copy_tree(src: &Path, dst: &Path, depth: u8) -> io::Result<()> {
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let from = entry.path();
        let to = dst.join(&name);
        let Some(name) = name.to_str() else { continue };
        if kind.is_dir() {
            let known = match name {
                "visits" => depth == 0,
                ".deleted" => depth <= 1,
                "album" if depth > 0 => depth <= 2,
                _ => {
                    depth <= 1
                        && (name.parse::<u64>().is_ok() || from.join("world.id").try_exists()?)
                }
            };
            if known {
                fs::create_dir(&to)?;
                copy_tree(&from, &to, depth + 1)?;
            }
        } else if kind.is_file()
            && (matches!(
                name,
                ".migrated-v18"
                    | ".settings.json"
                    | ".settings.tmp"
                    | "characters.json"
                    | "characters.tmp"
                    | "world.id"
                    | "island.json"
                    | "island.tmp"
                    | "island.bak"
                    | "spirit"
            ) || name.parse::<u64>().is_ok()
                || (src.ends_with("album") && name.ends_with(".png")))
        {
            copy_file(&from, &to)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{self, Island};
    use std::os::unix::fs::symlink;

    #[test]
    fn portable_saves_keep_identity_recovery_albums_and_deletions() {
        let temp = std::env::temp_dir().join(format!("mac-saves-{}", getrandom::u64().unwrap()));
        let old = temp.join("Old.app/Contents/MacOS/Saves");
        let dst = temp.join("Library/Application Support/TideIsle/Saves");
        fs::create_dir_all(&dst).unwrap();
        fs::create_dir_all(&old).unwrap();
        let island = Island {
            id: 41,
            profile: 7,
            name: "岛民".into(),
            title: "海岛".into(),
            ..Default::default()
        };
        save::store(&old, &island).unwrap();
        let world = save::slot(&old, 41);
        fs::rename(world.join("island.json"), world.join("island.bak")).unwrap();
        fs::write(world.join("island.json"), b"interrupted").unwrap();
        fs::write(world.join("spirit"), []).unwrap();
        for file in ["characters.json", ".settings.json", ".migrated-v18"] {
            fs::write(old.join(file), file).unwrap();
        }
        for base in [&old, &old.join("visits")] {
            let album = save::album::folder(base, 41);
            fs::create_dir_all(&album).unwrap();
            fs::write(album.join(save::album::filename(3)), b"photo").unwrap();
            save::mark_deleted(base, 42).unwrap();
        }
        import(&old, &dst).unwrap();
        let loaded = save::load(&dst, 41).unwrap();
        assert!(loaded.spirit && loaded.profile == 7 && loaded.title == island.title);
        for file in ["characters.json", ".settings.json", ".migrated-v18"] {
            assert_eq!(fs::read_to_string(dst.join(file)).unwrap(), file);
        }
        for base in [&dst, &dst.join("visits")] {
            assert!(save::marker(base, 42, "deleted").is_file());
            assert_eq!(
                fs::read(save::album::folder(base, 41).join(save::album::filename(3))).unwrap(),
                b"photo"
            );
        }
        let modified = |p: &Path| {
            fs::metadata(p.join("island.bak"))
                .unwrap()
                .modified()
                .unwrap()
        };
        assert_eq!(modified(&world), modified(&save::slot(&dst, 41)));
        save::delete(&dst, 41).unwrap();
        fs::write(dst.join("characters.json"), "new").unwrap();
        import(&old, &dst).unwrap();
        assert!(save::load(&dst, 41).is_none());
        assert!(save::load(&old, 41).is_some());
        assert_eq!(fs::read(dst.join("characters.json")).unwrap(), b"new");
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn failure_leaves_an_empty_destination_and_can_retry() {
        let temp = std::env::temp_dir().join(format!("mac-retry-{}", getrandom::u64().unwrap()));
        let old = temp.join("target/release/Saves");
        let dst = temp.join("Saves");
        fs::create_dir_all(&dst).unwrap();
        import(&old, &dst).unwrap();
        fs::create_dir_all(old.join("1")).unwrap();
        fs::write(old.join("characters.json"), b"original").unwrap();
        symlink(old.join("characters.json"), old.join("1/island.json")).unwrap();
        assert!(import(&old, &dst).is_err());
        assert_eq!(fs::read_dir(&dst).unwrap().count(), 0);
        fs::remove_file(old.join("1/island.json")).unwrap();
        fs::write(old.join("1/island.tmp"), b"recovery").unwrap();
        import(&old, &dst).unwrap();
        assert_eq!(fs::read(dst.join("1/island.tmp")).unwrap(), b"recovery");
        fs::remove_dir_all(temp).unwrap();
    }
}
