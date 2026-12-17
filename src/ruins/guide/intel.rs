//! 首领厅悬停情报：只展示本轮蓝图的招式表，不将出生点误报为实时位置。
use super::*;
use crate::{
    dungeon::Guard,
    moves::{self, label},
};
pub(super) fn draw(u: &Ui, chief: &Guard, b: crate::biome::Biome, level: Option<u8>) {
    let m = moves::pattern(chief.kind, b);
    let delay = m.windup(chief.rank, chief.level);
    let en = u.en;
    let names = m.actions.map(|a| label(a, en));
    let title = format!(
        "{} {} · {}",
        u.tr("首领", "Boss"),
        level.map_or_else(|| u.tr("已击败", "Slain").to_owned(), |v| format!("LV{v}")),
        m.ultimate[en as usize]
    );
    let cast = if en {
        format!("Opens with ult · {delay:.2}s wind-up")
    } else {
        format!("起手大招 · 前摇 {delay:.2} 秒")
    };
    let aim = if moves::centered(chief.kind) {
        u.tr("以首领为圆心 · 拉开距离", "Boss-centered · back away")
    } else {
        u.tr("锁定起手落点 · 移出红圈", "Targets initial spot · move out")
    };
    let chain = names[..3].join("  >  ");
    let tip = if delay <= 0.1 {
        u.tr(
            "窗口极短 · 提前移动或预判命中",
            "Very short tell · anticipate it",
        )
    } else {
        u.tr("前摇时命中首领可打断", "Hit during wind-up to interrupt")
    };
    u.boxy(Rect::new(938., 477., 308., 165.), 0x122534);
    for (i, (line, ink)) in [
        (title.as_str(), 0xffdc90),
        (cast.as_str(), 0xff9a99),
        (aim, 0xe0eef0),
        (tip, 0x84ffda),
        (
            u.tr("随后三招 · 再次蓄力", "Then three moves · repeat"),
            0xaec9cf,
        ),
        (chain.as_str(), 0xffdc90),
    ]
    .into_iter()
    .enumerate()
    {
        u.text(line, vec2(1092., 496. + 25. * i as f32), 17, ink, 280.);
    }
}
#[test]
fn both_rings_read_combat_timing() {
    use crate::biome::Biome::*;
    for (k, b) in [
        (10, Dune),
        (5, Mangrove),
        (12, Caldera),
        (8, Cedar),
        (10, Snow),
        (11, Grove),
    ] {
        let m = moves::pattern(k, b);
        assert_eq!(m.windup(2, 12), 0.1);
        assert_eq!(m.windup(2, 9), m.cast);
        assert_eq!(m.windup(1, 12), m.cast);
        for a in m.actions {
            assert_ne!(label(a, false), label(a, true));
        }
    }
}
