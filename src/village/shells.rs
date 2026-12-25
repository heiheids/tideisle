//! 贝类按海滩出现率从高到低排列。渔夫收购，其他职业收礼；两者绝不同时触发。
use super::*;
const SHELLS: [Price; 4] = [(269, 6), (271, 12), (272, 34), (273, 110)];

/// 每日窗口向前挪一格，每种贝类至少隔两日有销路；不同港口错开。
pub(super) fn wanted(d: &Island, i: usize, n: usize, slot: usize) -> Price {
    let offset = mix(d.id ^ mix(i as u64) ^ mix(n as u64 + 369)) as usize % SHELLS.len();
    SHELLS[(offset + day(d) as usize + slot) % SHELLS.len()]
}
// 分位阈值：每档都可能取到 1~5；稀有度越高，获得至少 k 点的概率越高。
fn points(rank: usize, roll: u8) -> u8 {
    let cut = [
        [40, 70, 88, 97],
        [23, 51, 76, 92],
        [10, 25, 50, 78],
        [3, 10, 25, 50],
    ][rank];
    1 + cut.partition_point(|&x| roll >= x) as u8
}
fn give(d: &mut Island, i: usize, n: usize, rank: usize) -> usize {
    let today = day(d);
    if job(n) == 3 || d.bonds.wait_days(i, n, today) > 0 {
        return 9;
    }
    if d.bonds.favor(i, n).1 >= 100 {
        return 10;
    }
    if !d.rules.creative() && !items::take(&mut d.bag, SHELLS[rank].0, 1) {
        return 11;
    }
    // 同一居民当天的分位固定，重读存档不能反复抽取。
    let key = d.id ^ mix(i as u64) ^ mix(n as u64 + 456) ^ mix(today as u64 + 876);
    let gain = points(rank, (mix(key) % 100) as u8);
    20 + d.bonds.thank(i, n, today, gain) as usize
}
fn button(rank: usize) -> Rect {
    Rect::new(473. + 159. * rank as f32, 572., 155., 37.)
}
pub(super) fn click(d: &mut Island, i: usize, n: usize, p: Vec2) -> Option<usize> {
    if job(n) == 3 {
        return None;
    }
    let rank = (0..SHELLS.len()).find(|&k| button(k).contains(p))?;
    Some(give(d, i, n, rank))
}
pub(super) fn draw(d: &Island, i: usize, n: usize, u: &Ui) -> Option<String> {
    let wait = d.bonds.wait_days(i, n, day(d));
    let full = d.bonds.favor(i, n).1 >= 100;
    let label = if full {
        u.tr("好感已满", "Max friendship").into()
    } else if wait > 0 {
        if d.en {
            format!("Gift again in {wait}d")
        } else {
            format!("还需 {wait} 天可再送礼")
        }
    } else {
        u.tr("赠贝 · 每三天一枚", "Gift a shell · every 3d").into()
    };
    u.text(&label, vec2(317., 590.), 18, MINT, 283.);
    let mut tip = None;
    for (k, &(id, _)) in SHELLS.iter().enumerate() {
        let r = button(k);
        let p = r.center();
        let count = items::count(&d.bag, id);
        let hover = r.contains(u.cursor);
        let ready = (d.rules.creative() || count > 0) && wait == 0 && !full;
        u.boxy(
            r,
            if !ready {
                0x243841
            } else if hover {
                0x297769
            } else {
                0x185d62
            },
        );
        u.icon(id, p - vec2(57., 0.), 32.);
        u.text(
            &format!("{} ×{count}", items::name(id, d.en)),
            p + vec2(16., 0.),
            15,
            if ready { PAPER } else { 0x95a7aa },
            108.,
        );
        if hover {
            let odds = (0..100).filter(|&roll| points(k, roll) >= 4).count();
            tip = Some(if d.en {
                format!("Give one shell · Friendship +1–5 · {odds}% chance of +4 or more")
            } else {
                format!("点击赠送一枚 · 个人好感 +1～5 · 获得至少 4 点的概率为 {odds}%")
            });
        }
    }
    tip
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shells_rotate_and_rare_gifts_shift_every_quantile() {
        let mut d = Island::default();
        let i = towns(&d.world).next().unwrap();
        let mut seen = std::collections::HashSet::new();
        let mut prev = None;
        for date in 0..4 {
            d.time = date as f32 * 240.;
            let (first, gold) = offer(&d, i, 3, 8).unwrap();
            let second = offer(&d, i, 3, 9).unwrap().0;
            assert_ne!(first, second);
            if let Some(last) = prev {
                assert_eq!(first, last);
            }
            prev = Some(second);
            seen.insert(first);
            assert!(items::add(&mut d.bag, first, 1));
            let before = d.coins;
            assert_eq!(trade(&mut d, i, 3, 8, false), 1);
            assert_eq!(d.coins, before + gold);
            assert!(offer(&d, i, 3, 10).is_none());
        }
        assert_eq!(seen.len(), 4);
        for k in 0..4 {
            for gain in 1..=5 {
                assert!((0..100).any(|r| points(k, r) == gain));
            }
            if k > 0 {
                assert!((0..100).all(|r| points(k, r) >= points(k - 1, r)));
                assert!((0..100).any(|r| points(k, r) > points(k - 1, r)));
            }
        }
    }
    #[test]
    fn shell_clicks_are_individual_and_cannot_reset_with_a_reload() {
        let mut d = Island {
            name: "Giver".into(),
            ..Default::default()
        };
        let i = towns(&d.world).next().unwrap();
        let send = |d: &mut Island, n: usize| {
            d.player = resident(d, i, n);
            let mut status = 0;
            assert!(!update(
                d,
                &Controls {
                    pressed: true,
                    shift: true,
                    pointer: button(3).center(),
                    ..Default::default()
                },
                i,
                n,
                &mut status,
                &mut None
            ));
            status
        };
        d.time = 0.;
        assert_eq!(send(&mut d, 0), 11);
        assert!(items::add(&mut d.bag, 273, 5));
        assert_eq!(send(&mut d, 3), 0);
        let gain = send(&mut d, CHEF) - 20;
        assert!((1..=5).contains(&gain));
        assert_eq!(d.bonds.favor(i, CHEF), (0, gain as u8));
        assert_eq!(items::count(&d.bag, 273), 4);
        assert_eq!(send(&mut d, CHEF), 9);
        assert!((21..=25).contains(&send(&mut d, 0)));
        let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        d.time = 639.;
        assert_eq!(send(&mut d, CHEF), 9);
        assert_eq!(items::count(&d.bag, 273), 3);
        assert!(d.add_hero("Another".into(), 1));
        assert!(items::add(&mut d.bag, 273, 1));
        assert!((21..=25).contains(&send(&mut d, CHEF)));
        assert!(d.swap_hero(1));
        d.time = 640.;
        assert!((21..=25).contains(&send(&mut d, CHEF)));
        for _ in 0..100 {
            d.time += 240.;
            bond(&mut d, i, 1);
        }
        d.time += 240.;
        assert_eq!(send(&mut d, 1), 10);
        assert_eq!(items::count(&d.bag, 273), 2);
        let mut old = serde_json::to_value(&d.bonds).unwrap();
        for v in old["villages"].as_array_mut().unwrap() {
            v.as_object_mut().unwrap().remove("next_shell");
        }
        let bonds: Bonds = serde_json::from_value(old).unwrap();
        assert!(bonds.recipes.is_empty());
        assert_eq!(bonds.wait_days(i, CHEF, 0), 0);
    }
}
