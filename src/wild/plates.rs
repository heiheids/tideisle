//! 名牌在屏幕坐标中排版。先给首领留位；同级保持生成顺序，避免靠近时反复互换。
use super::*;

fn frame(c: Vec2, width: f32) -> Rect {
    Rect::new(c.x - width * 0.5 - 2., c.y - 17., width + 4., 34.)
}
fn reserved(b: Rect, warnings: &[Vec2]) -> Vec<Rect> {
    let mut used = vec![
        Rect::new(b.x, b.y, 210., 286.),
        Rect::new(b.x, b.y, b.w, 63.),
        Rect::new(380., b.bottom() - 110., b.right() - 380., 110.),
        Rect::new(610., 296., 60., 85.),
    ];
    used.extend(warnings.iter().map(|p| frame(*p, 212.)));
    used
}
// 先向上错一行，再尝试左右。普通怪找不到近处空位时不把名牌推到无关目标上。
fn place(anchor: Vec2, b: Rect, used: &[Rect], boss: bool) -> Option<Vec2> {
    let w = if boss { 168. } else { 132. };
    let center = anchor.clamp(
        b.point() + vec2(w * 0.5 + 5., 20.),
        vec2(b.right() - w * 0.5 - 5., b.bottom() - 20.),
    );
    for (rows, cols) in [
        (&[0., -36.][..], &[0., -34., 34.][..]),
        (&[0., -36., -72.][..], &[-82., 82., 0.][..]),
        (
            &[
                0., -36., 36., -72., 72., -108., 108., 144., 180., 216., 252., 288.,
            ][..],
            &[0., -82., 82., -158., 158., -220., 220.][..],
        ),
    ] {
        for &row in rows {
            for &x in cols {
                let p = center + vec2(x, row);
                let r = frame(p, w);
                if r.x < b.x
                    || r.right() > b.right()
                    || r.y < b.y
                    || r.bottom() > b.bottom()
                    || (!boss && p.distance_squared(anchor) > 180. * 180.)
                {
                    continue;
                }
                if !used.iter().any(|s| s.overlaps(&r)) {
                    return Some(p);
                }
            }
        }
    }
    None
}

// 同心蓄力优先在圈外分行，视野边缘换侧。屏外目标不额外泄露位置。
pub(super) fn caption_slot(p: Vec2, r: f32, labels: &[Vec2], pinned: bool) -> Option<Vec2> {
    let b = crate::viewport::bounds();
    if !b.overlaps(&Rect::new(p.x - r, p.y - r, 2. * r, 2. * r)) {
        return None;
    }
    let mut used = reserved(b, labels);
    if pinned {
        used.push(Rect::new(430., 70., 420., 84.));
    }
    for row in [0., 36., 72.] {
        for sign in [1., -1.] {
            let c = vec2(
                p.x.clamp(b.x + 110., b.right() - 110.),
                p.y + sign * (r + 23. + row),
            );
            let rect = frame(c, 212.);
            if rect.y >= b.y
                && rect.bottom() <= b.bottom()
                && !used.iter().any(|v| v.overlaps(&rect))
            {
                return Some(c);
            }
        }
    }
    None
}

pub(super) fn draw(
    d: &Island,
    o: Vec2,
    scale: f32,
    u: &Ui,
    warnings: &[Vec2],
    pinned: Option<&Beast>,
) {
    let b = crate::viewport::bounds();
    let area = region(d.player);
    let mut targets: Vec<_> = d
        .wild
        .animals
        .iter()
        .filter(|a| {
            let q = o + a.p * scale;
            hostile(a.kind)
                && !swarm::small(a.kind)
                && region(a.p) == area
                && q.x >= b.x
                && q.x <= b.right()
                && q.y >= b.y
                && q.y - a.size() * scale * 0.65 <= b.bottom()
        })
        .collect();
    if targets.is_empty() {
        return;
    }
    let detailed = |a: &Beast| {
        let s = a.size() * scale;
        let body = o + a.p * scale - Vec2::Y * s * 0.46;
        a.rank == 2
            || a.hp < a.max_hp() - 0.01
            || a.p.distance_squared(d.player) < 135. * 135.
            || u.cursor.distance_squared(body) < (s * 0.55).powi(2)
    };
    // 先安放交战对象，远处的等级标记只使用头顶空位，不用跨屏引线。
    targets.sort_by_key(|a| std::cmp::Reverse((detailed(a), a.rank)));
    let mut used = reserved(b, warnings);
    if pinned.is_some() {
        used.push(Rect::new(430., 70., 420., 84.));
    }
    for a in &targets {
        let q = o + a.p * scale;
        let s = a.size() * scale;
        used.push(Rect::new(
            q.x - s * 0.34,
            q.y - s * 0.86,
            s * 0.68,
            s * 0.86,
        ));
    }
    let mut plates = Vec::new();
    for a in targets {
        if pinned.is_some_and(|b| std::ptr::eq(a, b)) {
            continue;
        }
        let boss = a.rank == 2;
        let col = [0xffdeb1, 0xd694ff, 0xffae46][a.rank as usize];
        let head = o + a.p * scale - Vec2::Y * (a.size() * scale * 0.92);
        if !detailed(a) {
            let p = head - Vec2::Y * 12.;
            let rect = Rect::new(p.x - 22., p.y - 10., 44., 20.);
            if rect.x >= b.x
                && rect.right() <= b.right()
                && rect.y >= b.y
                && rect.bottom() <= b.bottom()
                && !used.iter().any(|r| r.overlaps(&rect))
            {
                used.push(rect);
                u.boxy(rect, 0x182c3d);
                u.text(&format!("LV{}", a.display_level()), p, 14, col, 38.);
            }
            continue;
        }
        let w = if boss { 168. } else { 132. };
        let anchor = head - Vec2::Y * 17.;
        let Some(p) = place(anchor, b, &used, boss) else {
            continue;
        };
        used.push(frame(p, w));
        // 引线先于文字绘制，不穿过其他名牌。
        if p.distance_squared(anchor) > 16. * 16. {
            let end = anchor + Vec2::Y * 17.;
            draw_line(p.x, p.y, end.x, end.y, 3., Color::from_hex(0x102437));
            draw_line(p.x, p.y, end.x, end.y, 1.5, Color::from_hex(col));
        }
        plates.push((a, p, w, col));
    }
    for (a, p, w, col) in plates {
        let rank = match a.rank {
            2 => "Boss ",
            1 => u.tr("精英 ", "Elite "),
            _ => "",
        };
        let left = p.x - w * 0.5;
        u.boxy(Rect::new(left, p.y - 15., w, 30.), 0x182c3d);
        u.text(
            &format!("{}{} LV{}", rank, a.name(d.en), a.display_level()),
            p - Vec2::Y * 3.,
            if a.rank == 2 { 17 } else { 15 },
            col,
            w - 9.,
        );
        draw_rectangle(left + 5., p.y + 8., w - 10., 4., Color::from_hex(0x071924));
        draw_rectangle(
            left + 5.,
            p.y + 8.,
            (w - 10.) * (a.hp / a.max_hp()).clamp(0., 1.),
            4.,
            Color::from_hex(col),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn captions_stack_outside_warning_and_skip_hidden_casts() {
        let c = vec2(640., 375.);
        let a = caption_slot(c, 90., &[], true).unwrap();
        let b = caption_slot(c, 90., &[a], true).unwrap();
        assert!(!frame(a, 212.).overlaps(&frame(b, 212.)));
        assert!(a.distance(c) > 104. && b.distance(c) > 104.);
        assert!(caption_slot(vec2(-200., 300.), 90., &[], false).is_none());
    }

    #[test]
    fn pack_around_boss_respects_cast_and_player() {
        let b = crate::viewport::bounds();
        let mut used = reserved(b, &[vec2(562., 468.)]);
        used.push(Rect::new(505., 500., 112., 108.));
        for i in 0..6 {
            let boss = i == 0;
            let p = place(vec2(563., 470.), b, &used, boss).unwrap();
            let r = frame(p, if boss { 168. } else { 132. });
            assert!(!used.iter().any(|s| s.overlaps(&r)));
            used.push(r);
        }
    }
    #[test]
    fn boss_avoids_hud_at_corners_and_ultrawide_edges() {
        for size in [vec2(1280., 720.), vec2(2560., 1080.), vec2(3840., 2160.)] {
            let b = crate::viewport::centered(size);
            let used = reserved(b, &[]);
            for x in [b.x, 640., b.right()] {
                for y in [b.y - 100., b.bottom()] {
                    let p = place(vec2(x, y), b, &used, true).unwrap();
                    let r = frame(p, 168.);
                    assert!(
                        r.x >= b.x
                            && r.right() <= b.right()
                            && r.y >= b.y
                            && r.bottom() <= b.bottom()
                    );
                    assert!(!used.iter().any(|s| s.overlaps(&r)));
                }
            }
        }
    }
}
