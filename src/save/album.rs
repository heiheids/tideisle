//! 极品鱼相册独立于主档和快照；删除岛屿不删除玩家的照片。
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

pub(super) const MAX_PHOTOS: usize = 256;
pub(super) const MAX_PNG: usize = 16 * 1024 * 1024;
pub(super) const MAX_TOTAL: usize = 128 * 1024 * 1024;

pub(super) fn folder(dir: &Path, id: u64) -> PathBuf {
    super::slot(dir,id).join("album")
}

pub(super) fn filename(key: u64) -> String {
    format!("{key:020}.png")
}

// 仅识别本游戏生成的名称；所有写入路径均从整数重新构造。
pub(super) fn key(name: &str) -> Option<u64> {
    let digits = name.strip_suffix(".png")?;
    (digits.len() == 20 && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digits.parse().ok())?
}

// 相册只搬运 PNG 字节，不在导入时解码像素。
pub(super) fn is_png(bytes: &[u8]) -> bool {
    (57..=MAX_PNG).contains(&bytes.len())
        && bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")
        && bytes.ends_with(b"\0\0\0\0IEND\xaeB`\x82")
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

pub(super) fn index(root: &Path) -> io::Result<(Vec<u64>, usize)> {
    let mut keys = Vec::new();
    let mut total = 0;
    match root.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((keys, total)),
        Err(e) => return Err(e),
        Ok(meta) if !meta.is_dir() => return Err(invalid()),
        Ok(_) => (),
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let Some(k) = entry.file_name().to_str().and_then(key) else {
            continue;
        };
        if !entry.file_type()?.is_file() {
            return Err(invalid());
        }
        let size = entry.metadata()?.len();
        if size > MAX_PNG as u64 || keys.len() >= MAX_PHOTOS {
            return Err(invalid());
        }
        total += size as usize;
        if total > MAX_TOTAL {
            return Err(invalid());
        }
        keys.push(k);
    }
    keys.sort_unstable();
    Ok((keys, total))
}

pub(super) fn read(root: &Path, k: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(root.join(filename(k)))?
        .take(MAX_PNG as u64 + 1)
        .read_to_end(&mut bytes)?;
    if !is_png(&bytes) {
        return Err(invalid());
    }
    Ok(bytes)
}

pub fn store(dir: &Path, id: u64, png: &[u8]) -> io::Result<PathBuf> {
    if !is_png(png) {
        return Err(invalid());
    }
    let root = folder(dir, id);
    fs::create_dir_all(&root)?;
    let (keys, total) = index(&root)?;
    if keys.len() >= MAX_PHOTOS || total + png.len() > MAX_TOTAL {
        return Err(invalid());
    }
    let path = root.join(filename(super::new_id(dir)));
    super::backup::write_new(&path, png)?;
    Ok(path)
}

/// 仅向独占创建的新相册写入，失败时撤销本次导入。
pub(super) fn restore(root: &Path, photos: &[(u64, &[u8])]) -> io::Result<()> {
    if photos.is_empty() {
        return Ok(());
    }
    fs::create_dir(root)?;
    for (i, &(k, data)) in photos.iter().enumerate() {
        if let Err(err) = super::backup::write_new(&root.join(filename(k)), data) {
            for &(saved, _) in &photos[..i] {
                let _ = fs::remove_file(root.join(filename(saved)));
            }
            let _ = fs::remove_dir(root);
            return Err(err);
        }
    }
    Ok(())
}
