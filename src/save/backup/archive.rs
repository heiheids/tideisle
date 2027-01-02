//! ZIP32：首项为旧版兼容的 island.json，其后可选按编号升序排列的相册照片。
//! PNG 已压缩，原样存储；导入借用 ZIP 切片，不解码图片或采用包内路径。
use super::album;
use miniz_oxide::{deflate::compress_to_vec, inflate::decompress_to_vec_with_limit};
use std::{io, path::Path};

const NAME: &[u8] = b"island.json";
const MAX_JSON: usize = 16 * 1024 * 1024;
const MAX_SINGLE: usize = MAX_JSON + 1024 * 1024;
// Java 的 SaveBrowser.MAX_ZIP 必须与此保持一致，超限文件才会在选择器后立即被拒绝。
pub(super) const MAX_ZIP: usize = MAX_SINGLE + album::MAX_TOTAL + 256 * album::MAX_PHOTOS;

/// 读写共用固定头的构造，逐字节验证本地头和整个中央目录。
fn header(
    tail: &mut Vec<u8>,
    offset: usize,
    name: &[u8],
    len: usize,
    packed: usize,
    crc: u32,
) -> Vec<u8> {
    let mut head = b"PK\x03\x04".to_vec();
    let method = if name == NAME { 8 } else { 0 };
    for v in [20_u16, 0, method, 0, 33] {
        head.extend(v.to_le_bytes());
    }
    for v in [crc, packed as u32, len as u32] {
        head.extend(v.to_le_bytes());
    }
    head.extend((name.len() as u16).to_le_bytes());
    head.extend([0; 2]);
    tail.extend(b"PK\x01\x02\x14\x00");
    tail.extend(&head[4..]);
    tail.extend([0; 10]);
    tail.extend((offset as u32).to_le_bytes());
    head.extend(name);
    tail.extend(name);
    head
}

fn finish(mut tail: Vec<u8>, offset: usize, count: usize) -> Vec<u8> {
    let size = tail.len() as u32;
    tail.extend(b"PK\x05\x06\0\0\0\0");
    tail.extend((count as u16).to_le_bytes());
    tail.extend((count as u16).to_le_bytes());
    tail.extend(size.to_le_bytes());
    tail.extend((offset as u32).to_le_bytes());
    tail.extend([0; 2]);
    tail
}

pub(super) fn pack_album(json: &[u8], root: &Path) -> io::Result<Option<Vec<u8>>> {
    if json.is_empty() || json.len() > MAX_JSON {
        return Ok(None);
    }
    let (keys, size) = album::index(root)?;
    let data = compress_to_vec(json, 6);
    let mut tail = Vec::new();
    let mut out = header(
        &mut tail,
        0,
        NAME,
        json.len(),
        data.len(),
        crc32fast::hash(json),
    );
    out.reserve_exact(data.len() + size + keys.len() * 256 + 128);
    out.extend(data);
    let mut total = 0;
    for &key in &keys {
        let bytes = album::read(root, key)?;
        total += bytes.len();
        if total > album::MAX_TOTAL {
            return Ok(None);
        }
        let name = format!("album/{}", album::filename(key));
        out.extend(header(
            &mut tail,
            out.len(),
            name.as_bytes(),
            bytes.len(),
            bytes.len(),
            crc32fast::hash(&bytes),
        ));
        out.extend(bytes);
    }
    out.extend(finish(tail, out.len(), 1 + keys.len()));
    Ok((out.len() <= MAX_ZIP).then_some(out))
}

pub(super) struct Contents<'a> {
    pub json: Vec<u8>,
    pub photos: Vec<(u64, &'a [u8])>,
}

pub(super) fn unpack(zip: &[u8]) -> Option<Contents<'_>> {
    if zip.len() > MAX_ZIP {
        return None;
    }
    let mut tail = Vec::new();
    let mut offset = 0;
    let mut entry = |name: &[u8], limit: usize| {
        let h = zip.get(offset..offset + 30)?;
        let field = |at| u32::from_le_bytes(h[at..at + 4].try_into().unwrap());
        let crc = field(14);
        let packed = field(18) as usize;
        let len = field(22) as usize;
        if !(1..=limit).contains(&len) || packed > MAX_SINGLE || (name != NAME && packed != len) {
            return None;
        }
        let expected = header(&mut tail, offset, name, len, packed, crc);
        if !zip[offset..].starts_with(&expected) {
            return None;
        }
        let start = offset + expected.len();
        offset = start + packed;
        Some((zip.get(start..offset)?, len, crc, offset))
    };
    let (data, len, crc, mut pos) = entry(NAME, MAX_JSON)?;
    let json = decompress_to_vec_with_limit(data, len).ok()?;
    if json.len() != len || crc32fast::hash(&json) != crc {
        return None;
    }
    let mut photos = Vec::new();
    let mut remaining = album::MAX_TOTAL;
    while zip[pos..].starts_with(b"PK\x03\x04") {
        if photos.len() >= album::MAX_PHOTOS {
            return None;
        }
        let name = zip.get(pos + 30..pos + 60)?;
        let key = album::key(std::str::from_utf8(name.strip_prefix(b"album/")?).ok()?)?;
        if photos.last().is_some_and(|&(prev, _)| key <= prev) {
            return None;
        }
        let (bytes, len, crc, next) = entry(name, remaining.min(album::MAX_PNG))?;
        if !album::is_png(bytes) || crc32fast::hash(bytes) != crc {
            return None;
        }
        photos.push((key, bytes));
        remaining -= len;
        pos = next;
    }
    (zip[pos..] == finish(tail, pos, photos.len() + 1)).then_some(Contents { json, photos })
}

#[cfg(test)]
pub(super) fn pack(json: &[u8]) -> Option<Vec<u8>> {
    // 独立保留 v13–16 单条目写法，避免读写两端同步变更掩盖兼容性回归。
    let data = compress_to_vec(json, 6);
    let mut head = b"PK\x03\x04\x14\0\0\0\x08\0\0\0!\0".to_vec();
    for v in [crc32fast::hash(json), data.len() as u32, json.len() as u32] {
        head.extend(v.to_le_bytes());
    }
    head.extend(b"\x0b\0\0\0");
    let mut tail = b"PK\x01\x02\x14\0".to_vec();
    tail.extend(&head[4..]);
    tail.extend([0; 14]);
    head.extend(b"island.json");
    head.extend(data);
    tail.extend(b"island.jsonPK\x05\x06\0\0\0\0\x01\0\x01\0\x39\0\0\0");
    tail.extend((head.len() as u32).to_le_bytes());
    tail.extend([0; 2]);
    head.extend(tail);
    (head.len() <= MAX_SINGLE).then_some(head)
}

#[test]
fn fixed_zip_rejects_paths_extra_entries_bad_crc_and_excess_output() {
    let data = vec![b'x'; 4096];
    let zip = pack(&data).unwrap();
    assert_eq!(unpack(&zip).unwrap().json, data);
    for n in 0..zip.len() {
        assert!(unpack(&zip[..n]).is_none());
    }
    let mut edited = zip.clone();
    edited.extend(b"extra");
    assert!(unpack(&edited).is_none());
    let start = zip.len() - (46 + NAME.len()) - 22;
    for (local, replacement) in [
        (30, &b"../bad.json"[..]),
        (14, &[0; 4]),
        (22, &[1, 0, 0, 0]),
        (22, &[255; 4]),
    ] {
        let central = start + if local == 30 { 46 } else { local + 2 };
        let mut edited = zip.clone();
        for offset in [local, central] {
            edited[offset..offset + replacement.len()].copy_from_slice(replacement);
        }
        assert!(unpack(&edited).is_none());
    }
    let mut edited = zip;
    let count = edited.len() - 12;
    edited[count] = 2;
    assert!(unpack(&edited).is_none());
}
