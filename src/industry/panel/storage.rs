//! 储存机没有物品槽，背面始终接集装箱；切换模式只改变流向，不必拆管重建。
use super::*;

const MODES: [Transfer; 3] = [Transfer::Import, Transfer::Export, Transfer::Off];
const AMOUNT: [i32; 6] = [-100, -10, -1, 1, 10, 100];
const INTERVAL: [i32; 8] = [-7500, -300, -5, -1, 1, 5, 300, 7500];
const CLEAR_FILTER: Rect = Rect::new(985., 540., 220., 48.);
fn mode(i: usize) -> Rect {
    Rect::new(480. + 245. * i as f32, 156., 235., 42.)
}
fn amount(i: usize) -> Rect {
    Rect::new(480. + 122. * i as f32, 256., 115., 40.)
}
fn interval(i: usize) -> Rect {
    Rect::new(480. + 91. * i as f32, 361., 85., 40.)
}

pub(super) fn update(m: &mut Unit, c: &Controls) {
    if !c.pressed {
        return;
    }
    let p = c.pointer;
    let old = (m.transfer, m.amount, m.interval);
    for (i, value) in MODES.into_iter().enumerate() {
        if mode(i).contains(p) {
            m.transfer = value;
        }
    }
    for (i, delta) in AMOUNT.into_iter().enumerate() {
        if amount(i).contains(p) {
            m.amount = (m.amount as i32 + delta).clamp(1, 100) as u32;
        }
    }
    for (i, delta) in INTERVAL.into_iter().enumerate() {
        if interval(i).contains(p) {
            m.interval = (i32::from(m.interval) + delta).clamp(1, 7500) as u16;
        }
    }
    if old != (m.transfer, m.amount, m.interval) {
        m.progress = 0.;
    }
    if CLEAR_FILTER.contains(p) {
        m.filter = None;
    }
}

/// 与物流判定一致：接触边有重合即可，不要求大小不同的设备中心共线。
fn connection(d: &Island, m: &Unit, u: &Ui) -> (&'static str, u32) {
    let mut back = false;
    let mut front = false;
    for v in d.world.factory.units.iter().filter(|v| m.touches(v)) {
        let delta = v.p - m.p;
        let dist = v.half() + m.half();
        if delta.dot(m.forward()) == -dist && v.id == CONTAINER {
            back = true;
        }
        if delta.dot(m.forward()) == dist {
            if matches!(v.id, BELT | PIPE) {
                if m.transfer != Transfer::Off
                    && ((-delta).dot(v.forward()) == dist) != (m.transfer == Transfer::Import)
                {
                    return (
                        u.tr(
                            "带或管道方向错误，请旋转对接端。",
                            "Reverse the belt or pipe at the front port.",
                        ),
                        WARN,
                    );
                }
                front = true;
            } else if matches!(v.id,STILL|KILN|MINER..=SMELTER|ASSEMBLER..=PROCESSOR) {
                front = true;
            }
        }
    }
    if !back {
        (u.tr("背面缺少集装箱", "No container at the back"), WARN)
    } else if !front {
        (
            u.tr(
                "正面缺少传送带、管道或生产设备",
                "No belt, pipe or production machine at the front",
            ),
            WARN,
        )
    } else {
        (u.tr("两端已接驳", "Both ports connected"), MINT)
    }
}

pub(super) fn draw(d: &Island, m: &Unit, u: &Ui) {
    let (status, tint) = connection(d, m, u);
    line(
        u,
        128.,
        &format!(
            "{}: {}    /    {}: {}    /    {}",
            u.tr("背面 · 箱", "Back: container"),
            direction(u, (m.direction % 4 + 2) % 4),
            u.tr("正面 · 设备", "Front: port"),
            direction(u, m.direction),
            status
        ),
        tint,
    );
    let labels = [
        u.tr("输入 · 装箱", "Import to container"),
        u.tr("输出 · 出箱", "Export from container"),
        u.tr("关闭", "Off"),
    ];
    for (i, s) in labels.into_iter().enumerate() {
        u.button(mode(i), s, m.transfer == MODES[i]);
    }
    line(
        u,
        229.,
        &format!(
            "{}    {}    /    100",
            u.tr("每次上限", "Units per transfer"),
            m.amount
        ),
        GOLD,
    );
    let min = u.tr("最小", "Min");
    let max = u.tr("最大", "Max");
    for (i, s) in [min, "-10", "-1", "+1", "+10", max].into_iter().enumerate() {
        u.button(amount(i), s, false);
    }
    let seconds = production::duration(m);
    line(
        u,
        333.,
        &format!(
            "{}  {} min  {:.1} s     /     0.2 s – 25 min",
            u.tr("间隔", "Interval"),
            m.interval / 300,
            f32::from(m.interval % 300) / 5.
        ),
        GOLD,
    );
    for (i, s) in [
        min, "-1 min", "-1 s", "-0.2 s", "+0.2 s", "+1 s", "+1 min", max,
    ]
    .into_iter()
    .enumerate()
    {
        u.button(interval(i), s, false);
    }
    let state = if m.transfer == Transfer::Off {
        u.tr("已关闭", "Disabled")
    } else if !m.powered {
        u.tr("未通电", "No power")
    } else {
        u.tr("已启用", "Enabled")
    };
    line(
        u,
        441.,
        &format!(
            "{state}    /    {}  {:.1} s",
            u.tr("下次尝试", "Next attempt"),
            (seconds - m.progress).max(0.)
        ),
        PAPER,
    );
    work::bar(482., 465., 720., m.progress / seconds, MINT);
    line(
        u,
        506.,
        if m.lube.n > 0 {
            u.tr(
                "仅需供电。点下方旧机油格取回备用机油。",
                "Power only. Tap the old oil slot below to take back unused drums.",
            )
        } else {
            u.tr(
                "只需供电，不耗机油。断电时计时暂停。",
                "Power only, no oil. The timer pauses without power.",
            )
        },
        MINT,
    );
    u.text(
        &format!(
            "{}：{}",
            u.tr("过滤", "Filter"),
            m.filter
                .map_or_else(|| u.tr("全部物品", "All items"), |id| items::name(id, u.en))
        ),
        vec2(780., 562.),
        18,
        PAPER,
        355.,
    );
    if let Some(id) = m.filter {
        u.icon(id, vec2(568., 564.), 43.);
    }
    u.button(
        CLEAR_FILTER,
        u.tr("清除过滤", "Clear filter"),
        m.filter.is_some(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rate_limits_and_filter_reset() {
        let mut unit = Unit::new(STORAGE, Vec2::ZERO);
        let click = |m: &mut Unit, r: Rect| {
            update(
                m,
                &Controls {
                    pointer: r.center(),
                    pressed: true,
                    ..Default::default()
                },
            )
        };
        unit.progress = 0.6;
        unit.filter = Some(0);
        click(&mut unit, mode(1));
        assert_eq!(unit.transfer, Transfer::Export);
        assert_eq!(unit.progress, 0.);
        for r in [amount(5), amount(4), interval(7), interval(6)] {
            click(&mut unit, r);
        }
        assert_eq!(
            (unit.interval, unit.amount, unit.oil, unit.filter),
            (7500, 100, 0., Some(0))
        );
        click(&mut unit, CLEAR_FILTER);
        assert_eq!(unit.filter, None);
        for r in [amount(0), amount(1), interval(0), interval(1), mode(2)] {
            click(&mut unit, r);
        }
        assert_eq!(
            (unit.interval, unit.amount, unit.transfer),
            (1, 1, Transfer::Off)
        );
    }
}
