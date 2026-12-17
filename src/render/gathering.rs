//! 采集图标的美术排版和存档编号分离，避免在石铲之后覆盖基础钓竿。
use super::*;
const SHEETS: [(&[u8], usize, &[usize]); 2] = [
    (
        include_bytes!("../../assets/gathering.png"),
        3,
        &[30, 31, 32, 34, 35, 36, 37, 38, 39],
    ),
    (
        include_bytes!("../../assets/rods.png"),
        4,
        &[33, 64, 65, 66],
    ),
];
pub(super) fn upload(t: &Texture2D) {
    for (bytes, cols, ids) in SHEETS {
        let sheet = Image::from_file_with_format(bytes, None).expect("采集图集");
        for (i, &id) in ids.iter().enumerate() {
            let tile = sheet.sub_image(Rect::new(
                (i % cols * 96) as f32,
                (i / cols * 96) as f32,
                96.,
                96.,
            ));
            let pos = ui::source(id);
            t.update_part(&tile, pos.x as i32, pos.y as i32, 96, 96);
        }
    }
}
#[test]
fn complete_gathering_catalog() {
    use crate::items;
    let mut seen = std::collections::HashSet::new();
    let mut unique = std::collections::HashSet::new();
    for (bytes, cols, ids) in SHEETS {
        let sheet = ::image::load_from_memory(bytes).unwrap().into_rgba8();
        assert_eq!(
            sheet.dimensions(),
            ((cols * 96) as u32, (ids.len() / cols * 96) as u32)
        );
        for (i, &id) in ids.iter().enumerate() {
            assert!(seen.insert(id));
            let rod = cols == 4;
            assert_eq!(items::tier(id), 1 + if rod { i } else { i / cols });
            assert!(items::name(id, false).ends_with(if rod {
                "钓竿"
            } else {
                ["斧", "镐", "铲"][i % cols]
            }));
            let tile = ::image::imageops::crop_imm(
                &sheet,
                (i % cols * 96) as u32,
                (i / cols * 96) as u32,
                96,
                96,
            )
            .to_image();
            assert!(tile.pixels().filter(|p| p[3] > 0).count() > 1000);
            assert!(
                tile.enumerate_pixels()
                    .all(|(x, y, p)| p[3] == 0 || ((2..94).contains(&x) && (2..94).contains(&y))),
                "{id}"
            );
            assert!(unique.insert(tile.into_raw()));
        }
    }
    assert_eq!(seen.len(), 13);
}
