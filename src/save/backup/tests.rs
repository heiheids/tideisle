use super::*;
use crate::save::{delete, list, store};

fn fixture() -> (std::path::PathBuf, Island) {
    let root = std::env::temp_dir();
    let id = new_id(&root);
    let dir = root.join(format!("潮生岛-备份测试-{}-{id}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut d = Island {
        id,
        name: "海风".into(),
        ..Default::default()
    };
    assert!(d.add_hero("云帆".into(), 1));
    store(&dir, &d).unwrap();
    (dir, d)
}

#[test]
fn unicode_roundtrip_conflict_and_tombstone_never_replace_progress() {
    let (dir, mut d) = fixture();
    let path = dir.join("岛屿 备份.ZIP");
    assert_eq!(transfer(&dir, Some(d.id), &path).unwrap(), Notice::Exported);
    let other = dir.join("另一台电脑");
    assert_eq!(
        transfer(&other, None, &path).unwrap(),
        Notice::Imported(d.id)
    );
    let loaded = load(&other, d.id).unwrap();
    assert_eq!(
        serde_json::to_vec(&loaded).unwrap(),
        serde_json::to_vec(&d).unwrap()
    );
    d.coins = 100;
    store(&dir, &d).unwrap();
    let Notice::Copied(copy) = transfer(&dir, None, &path).unwrap() else {
        panic!()
    };
    assert_ne!(copy, d.id);
    let restored = load(&dir, copy).unwrap();
    assert_eq!(restored.coins, 0);
    assert_eq!(restored.seed, Some(d.id));
    assert_eq!(load(&dir, d.id).unwrap().coins, 100);
    assert_eq!(list(&dir).len(), 2);
    delete(&dir, d.id).unwrap();
    assert!(matches!(
        transfer(&dir, None, &path).unwrap(),
        Notice::Copied(_)
    ));
    assert!(load(&dir, d.id).is_none());
    fs::remove_dir_all(dir).unwrap();
}

fn screenshot(color: u8) -> Vec<u8> {
    use image::ImageEncoder;
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&[color, 10, 20, 255], 1, 1, image::ColorType::Rgba8)
        .unwrap();
    bytes
}

#[test]
fn photos_follow_only_their_island_even_on_an_album_only_conflict() {
    let (dir, d) = fixture();
    let path = dir.join("相册.zip");
    let a = album::store(&dir, d.id, &screenshot(1)).unwrap();
    let b = album::store(&dir, d.id, &screenshot(2)).unwrap();
    album::store(&dir, d.id + 1, &screenshot(3)).unwrap();
    fs::write(a.with_file_name("private.png"), screenshot(4)).unwrap();
    assert_eq!(transfer(&dir, Some(d.id), &path).unwrap(), Notice::Exported);
    let other = dir.join("新电脑");
    assert_eq!(
        transfer(&other, None, &path).unwrap(),
        Notice::Imported(d.id)
    );
    let conflict = dir.join("只剩相册");
    let old = album::store(&conflict, d.id, &screenshot(5)).unwrap();
    let Notice::Copied(copy) = transfer(&conflict, None, &path).unwrap() else {
        panic!()
    };
    assert_ne!(copy, d.id);
    assert_eq!(fs::read(old).unwrap(), screenshot(5));
    for root in [album::folder(&other, d.id), album::folder(&conflict, copy)] {
        assert_eq!(root.read_dir().unwrap().count(), 2);
        for (original, color) in [(&a, 1), (&b, 2)] {
            assert_eq!(
                fs::read(root.join(original.file_name().unwrap())).unwrap(),
                screenshot(color)
            );
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn album_limits_do_not_evict_photos_and_failed_restores_roll_back() {
    let (dir, d) = fixture();
    let root = album::folder(&dir, d.id);
    let png = screenshot(42);
    assert!(album::store(&dir, d.id, b"invalid").is_err());
    assert!(album::restore(&root, &[(1, &png), (1, &png)]).is_err());
    assert!(!root.exists());
    fs::create_dir(&root).unwrap();
    for k in 0..album::MAX_PHOTOS {
        fs::write(root.join(album::filename(k as u64)), &png).unwrap();
    }
    assert!(album::store(&dir, d.id, &png).is_err());
    assert_eq!(root.read_dir().unwrap().count(), album::MAX_PHOTOS);
    assert_eq!(fs::read(root.join(album::filename(0))).unwrap(), png);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn altered_photo_or_path_never_creates_a_save() {
    let (dir, d) = fixture();
    let path = dir.join("照片.zip");
    let other = dir.join("新电脑");
    let png = screenshot(7);
    let photo = album::store(&dir, d.id, &png).unwrap();
    transfer(&dir, Some(d.id), &path).unwrap();
    let original = fs::read(&path).unwrap();
    for (needle, change) in [(&b"album/"[..], b"../ab/".as_slice()), (&png[..], b"bad")] {
        let mut bytes = original.clone();
        let mut count = 0;
        for (at, window) in original.windows(needle.len()).enumerate() {
            if window == needle {
                bytes[at..at + change.len()].copy_from_slice(change);
                count += 1;
            }
        }
        assert!(count > 0);
        fs::write(&path, bytes).unwrap();
        assert_eq!(transfer(&other, None, &path).unwrap(), Notice::Invalid);
        assert!(!other.exists());
    }
    fs::write(&path, &original).unwrap();
    fs::File::create(photo)
        .unwrap()
        .set_len(album::MAX_PNG as u64 + 1)
        .unwrap();
    assert!(transfer(&dir, Some(d.id), &path).is_err());
    assert_eq!(fs::read(path).unwrap(), original);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sealed_island_stays_read_only_even_from_pre_death_backup() {
    let (dir, mut d) = fixture();
    let path = dir.join("存档.zip");
    transfer(&dir, Some(d.id), &path).unwrap();
    d.spirit = true;
    store(&dir, &d).unwrap();
    let id = transfer(&dir, None, &path).unwrap().imported().unwrap();
    assert_ne!(id, d.id);
    assert!(load(&dir, id).unwrap().spirit);
    assert!(marker(&dir, id, "spirit").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn v16_archive_without_photos_keeps_its_original_id() {
    let (dir, mut d) = fixture();
    d.version = 16;
    let path = dir.join("旧岛.zip");
    let other = dir.join("升级");
    fs::write(
        &path,
        archive::pack(&serde_json::to_vec(&d).unwrap()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        transfer(&other, None, &path).unwrap(),
        Notice::Imported(d.id)
    );
    assert_eq!(load(&other, d.id).unwrap().version, crate::save::VERSION);
    assert!(!album::folder(&other, d.id).exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn v13_archive_imports_as_new_version_without_replacing_current_island() {
    let (dir, mut d) = fixture();
    d.version = 13;
    d.bag[0] = crate::items::Stack {
        id: 73,
        n: 2,
        ..Default::default()
    };
    let path = dir.join("旧岛.zip");
    fs::write(
        &path,
        archive::pack(&serde_json::to_vec(&d).unwrap()).unwrap(),
    )
    .unwrap();
    let Notice::Copied(copy) = transfer(&dir, None, &path).unwrap() else {
        panic!()
    };
    let loaded = load(&dir, copy).unwrap();
    assert_eq!(loaded.version, crate::save::VERSION);
    assert_eq!((loaded.bag[0].id, loaded.bag[0].n), (69, 2));
    assert_eq!(load(&dir, d.id).unwrap().bag[0].n, 0);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn invalid_island_cannot_write_or_replace_files() {
    let (dir, mut d) = fixture();
    let path = dir.join("坏档.zip");
    d.version = 0;
    let json = serde_json::to_vec(&d).unwrap();
    for bytes in [b"not a zip".to_vec(), archive::pack(&json).unwrap()] {
        fs::write(&path, bytes).unwrap();
        assert_eq!(transfer(&dir, None, &path).unwrap(), Notice::Invalid);
    }
    d.version = crate::save::VERSION;
    d.bag.clear();
    fs::write(
        &path,
        archive::pack(&serde_json::to_vec(&d).unwrap()).unwrap(),
    )
    .unwrap();
    assert_eq!(transfer(&dir, None, &path).unwrap(), Notice::Invalid);
    let file = &paths(&dir, d.id)[0];
    assert_eq!(transfer(&dir, Some(d.id), file).unwrap(), Notice::Invalid);
    assert!(write_new(file, b"bad").is_err());
    assert_eq!(list(&dir).len(), 1);
    assert!(load(&dir, d.id).is_some());
    fs::remove_dir_all(dir).unwrap();
}
