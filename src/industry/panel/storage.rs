//! 储存机没有物品槽，背面始终接集装箱；切换模式只改变流向，不必拆管重建。
use super::*;

const MODES: [Transfer; 3] = [Transfer::Import, Transfer::Export, Transfer::Off];
const AMOUNT: [i32; 6] = [-100, -10, -1, 1, 10, 100];
const INTERVAL: [i32; 8] = [-7500, -300, -5, -1, 1, 5, 300, 7500];
const SERVICE: Rect = Rect::new(985., 540., 220., 48.);
fn mode(i: usize) -> Rect {
    Rect::new(480. + 245. * i as f32, 156., 235., 42.)
}
fn amount(i: usize) -> Rect {
    Rect::new(480. + 122. * i as f32, 256., 115., 40.)
}
fn interval(i: usize) -> Rect {
    Rect::new(480. + 91. * i as f32, 361., 85., 40.)
}

pub(super) fn update(m: &mut Unit, bag: &mut [Stack], c: &Controls, free: bool) {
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
    if SERVICE.contains(p)
        && m.oil <= 0.
        && (items::take(std::slice::from_mut(&mut m.lube), LUBE, 1)
            || free
            || items::take(bag, LUBE, 1))
    {
        m.oil = 600.;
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
    } else if m.oil <= 0. && m.lube.n == 0 {
        u.tr("缺机油", "Needs oil")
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
        u.tr(
            "储存机需连接电缆。供电或润滑中断时，计时暂停。",
            "Connect a power cable. The timer pauses without power or oil.",
        ),
        MINT,
    );
    u.text(
        &format!(
            "{}  {:.0} / 600 s    ·    {}  {}",
            u.tr("润滑", "Lubrication"),
            m.oil.ceil(),
            u.tr("备用机油 5L", "Oil stock 5L"),
            m.lube.n
        ),
        vec2(752., 562.),
        18,
        PAPER,
        414.,
    );
    u.button(SERVICE, u.tr("立即润滑  x1", "Refill oil  x1"), m.oil <= 0.);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rate_limits_and_service() {
        let mut unit = Unit::new(STORAGE, Vec2::ZERO);
        let mut bag = vec![Stack {
            id: LUBE,
            n: 2,
            ..Default::default()
        }];
        let click = |m: &mut Unit, b: &mut [Stack], r: Rect| {
            update(
                m,
                b,
                &Controls {
                    pointer: r.center(),
                    pressed: true,
                    ..Default::default()
                },
                false,
            )
        };
        unit.progress = 0.6;
        click(&mut unit, &mut bag, mode(1));
        assert_eq!(unit.transfer, Transfer::Export);
        assert_eq!(unit.progress, 0.);
        for r in [
            amount(5),
            amount(4),
            interval(7),
            interval(6),
            SERVICE,
            SERVICE,
        ] {
            click(&mut unit, &mut bag, r);
        }
        assert_eq!(
            (unit.interval, unit.amount, unit.oil, bag[0].n),
            (7500, 100, 600., 1)
        );
        unit.oil = 129.;
        click(&mut unit, &mut bag, SERVICE);
        assert_eq!((unit.oil, bag[0].n), (129., 1));
        for r in [amount(0), amount(1), interval(0), interval(1), mode(2)] {
            click(&mut unit, &mut bag, r);
        }
        assert_eq!(
            (unit.interval, unit.amount, unit.transfer),
            (1, 1, Transfer::Off)
        );
    }
}
