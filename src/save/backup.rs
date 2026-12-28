//! 整岛备份与存档列表解耦。ZIP 只带一份可恢复快照和该岛的相册，不复制本地路径。
mod archive;
#[cfg(target_os = "android")]
mod android;
#[cfg(windows)]
mod dialog;
#[cfg(test)]
use super::paths;
use super::{Island, album, load, marker, new_id, valid};
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    Cancelled,
    Exported,
    Imported(u64),
    Copied(u64),
    Invalid,
    FileError,
}
impl Notice {
    pub fn imported(self) -> Option<u64> {
        match self {
            Self::Imported(id) | Self::Copied(id) => Some(id),
            _ => None,
        }
    }
}

#[cfg(not(target_os = "android"))]
pub fn choose(dir: &Path, export: Option<u64>, en: bool) -> Notice {
    #[cfg(windows)]
    let path = dialog::pick(export, en);
    #[cfg(not(windows))]
    let path: io::Result<Option<std::path::PathBuf>> = {
        let _ = en;
        Err(io::Error::from(io::ErrorKind::Unsupported))
    };
    match path {
        Ok(Some(path)) => transfer(dir, export, &path).unwrap_or(Notice::FileError),
        Ok(None) => Notice::Cancelled,
        Err(_) => Notice::FileError,
    }
}

// Android 通过系统文档选择器异步传输；返回 Some 表示已立即得出结果，None 表示等待回调。
#[cfg(target_os = "android")]
pub fn start_android(dir: &Path, export: Option<u64>, en: bool) -> Option<Notice> {
    if let Some(id) = export {
        let bytes = match pack_island(dir, id) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Some(Notice::Invalid),
            Err(_) => return Some(Notice::FileError),
        };
        let Some(temp) = android::temp_file("export", "zip") else {
            return Some(Notice::FileError);
        };
        if write_new(&temp, &bytes).is_err() {
            let _ = fs::remove_file(&temp);
            return Some(Notice::FileError);
        }
        let name = format!("TideIsle-{id}.zip");
        if !android::start_export(temp, &name, en) {
            return Some(Notice::FileError);
        }
        None
    } else if android::start_import(en) {
        None
    } else {
        Some(Notice::FileError)
    }
}

#[cfg(target_os = "android")]
pub fn poll_android(dir: &Path) -> Option<Notice> {
    match android::take_reply() {
        android::Reply::Pending => None,
        android::Reply::Cancelled => Some(Notice::Cancelled),
        android::Reply::Exported => Some(Notice::Exported),
        android::Reply::Failed => Some(Notice::FileError),
        android::Reply::Imported(path) => {
            let result = read_archive(Path::new(&path))
                .and_then(|bytes| import_archive(dir, &bytes))
                .unwrap_or(Notice::FileError);
            let _ = fs::remove_file(&path);
            Some(result)
        }
    }
}

// 在调用原有全岛校验之前限制外部输入规模，避免异常存档拖住列表绘制。
fn portable(d: &Island) -> bool {
    let label = |s: &str| s.len() <= 256 && !s.chars().any(char::is_control);
    d.legacy_drops.is_empty()
        && d.world.isles.len() <= 512
        && !d.world.isles.is_empty()
        && d.others.len() <= 256
        && d.settings.music <= 4
        && label(&d.title)
        && d.heroes().all(|h| label(h.name))
        && valid(d)
}

fn pack_island(dir: &Path, id: u64) -> io::Result<Option<Vec<u8>>> {
    let Some(d) = load(dir, id).filter(portable) else {
        return Ok(None);
    };
    Ok(archive::pack_album(
        &serde_json::to_vec(&d)?,
        &album::folder(dir, id),
    )?)
}

fn read_archive(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(archive::MAX_ZIP as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(not(target_os = "android"))]
fn transfer(dir: &Path, export: Option<u64>, path: &Path) -> io::Result<Notice> {
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
    {
        return Ok(Notice::Invalid);
    }
    if let Some(id) = export {
        let Some(bytes) = pack_island(dir, id)? else {
            return Ok(Notice::Invalid);
        };
        // 系统对话框已确认覆盖。先在同目录完整写入，失败时原备份不动。
        let tmp = path.with_extension(format!("{}.part", new_id(dir)));
        write_new(&tmp, &bytes)?;
        if let Err(err) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(tmp);
            return Err(err);
        }
        return Ok(Notice::Exported);
    }
    let bytes = read_archive(path)?;
    import_archive(dir, &bytes)
}

fn import_archive(dir: &Path, bytes: &[u8]) -> io::Result<Notice> {
    let Some(contents) = archive::unpack(bytes) else {
        return Ok(Notice::Invalid);
    };
    let Some(mut d) = serde_json::from_slice::<Island>(&contents.json)
        .ok()
        // v13 首次支持整岛 ZIP；更早版本经各自的目录迁移链导入。
        .map(|mut d| {
            if matches!(d.version, 13..=17) {
                super::migration14::upgrade(&mut d);
            }
            d
        })
        .filter(portable)
    else {
        return Ok(Notice::Invalid);
    };
    fs::create_dir_all(dir)?;
    // 备份、临时快照甚至删除标记都视为已占用；不得使封存的极限世界复活。
    crate::dungeon::spread::upgrade(&mut d);
    d.world.seed_stones(d.seed.unwrap_or(d.id), &d.water);
    let original = d.id;
    let sealed = marker(dir, original, "spirit").try_exists()?;
    d.spirit |= sealed;
    let occupied = super::slot(dir, original).try_exists()?
        || marker(dir, original, "deleted").try_exists()?;
    if occupied {
        d.seed.get_or_insert(original);
        d.id = new_id(dir);
    }
    // 先独占存档目录和主档再创建封存标记，避免并发导入抢先封存另一实例的主档。
    // JSON 本身也含只读状态，在标记写入前意外退出时依旧不可游玩。
    let body = serde_json::to_vec(&d)?;
    let root = super::names::create(dir, &d)?;
    let current = &super::snapshot_paths(&root)[0];
    if let Err(err) = write_new(current, &body) {
        let _ = fs::remove_file(root.join(super::names::ID_FILE));
        let _ = fs::remove_dir(&root);
        return Err(err);
    }
    if d.spirit
        && let Err(err) = write_new(&marker(dir, d.id, "spirit"), &[])
    {
        let _ = fs::remove_file(current);
        let _ = fs::remove_file(root.join(super::names::ID_FILE));
        let _ = fs::remove_dir(&root);
        return Err(err);
    }
    if let Err(err) = album::restore(&album::folder(dir, d.id), &contents.photos) {
        if d.spirit {
            let _ = fs::remove_file(marker(dir, d.id, "spirit"));
        }
        let _ = fs::remove_file(current);
        let _ = fs::remove_file(root.join(super::names::ID_FILE));
        let _ = fs::remove_dir(&root);
        return Err(err);
    }
    Ok(if original == d.id {
        Notice::Imported(d.id)
    } else {
        Notice::Copied(d.id)
    })
}

/// create_new 是最终的防覆盖检查，即使有另一个实例同时导入也不能截断旧文件。
pub(super) fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create_new(path)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

#[cfg(test)]
mod tests;
