//! 地牢回收清单。只索引当前视角所属角色的掉落，不改变拾取次序或物品寿命。
use super::*;
use crate::{gear, items, loot::Drop, save::Island};
const ROWS: usize = 6;

impl Interior {
    fn pending<'a>(&self, d: &'a Island) -> Vec<&'a Drop> {
        let mut drops: Vec<_> = d
            .loot
            .iter()
            .filter(|v| v.expires > d.time && self.floor(v.p))
            .collect();
        // 同一时刻掉落的物品优先列出品质更高的，绝不对原始背包或掉落数组排序。
        drops.sort_by(|a, b| {
            a.expires
                .total_cmp(&b.expires)
                .then(b.item.roll.grade.cmp(&a.item.roll.grade))
        });
        drops
    }

    /// 左侧显示最急的六项；超出时仍可悬停地图上的其他落点查看并追踪。
    pub(super) fn recovery(
        &self,
        d: &Island,
        u: &Ui,
        project: impl Fn(Vec2) -> Vec2,
    ) -> Option<Drop> {
        let drops = self.pending(d);
        if drops.is_empty() {
            return None;
        }
        let n = drops.len().min(ROWS);
        let count = drops.len();
        let y = 113. + n as f32 * 74.;
        u.boxy(Rect::new(29., 69., 313., y + 50. - 69.), 0x122534);
        let title = if u.en {
            format!("My drops · {n}/{count}")
        } else {
            format!("我的掉落 · {n}/{count}")
        };
        u.text(&title, vec2(185., 94.), 21, 0xffdc90, 283.);
        u.text(
            u.tr(
                "即将消失的优先 · 悬停寻路",
                "Earliest expiry first · Hover to route",
            ),
            vec2(185., y + 24.),
            16,
            0xaec9cf,
            285.,
        );
        let nearest = drops
            .iter()
            .enumerate()
            .filter_map(|(i, v)| {
                let p = project(v.p);
                let dist = p.distance_squared(u.cursor);
                (dist < 12. * 12.).then_some((i, dist))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0);
        for v in drops.iter().rev() {
            let p = project(v.p);
            draw_circle_lines(
                p.x,
                p.y,
                12.,
                3.,
                Color::from_hex(if v.expires - d.time <= 30. {
                    0xff655e
                } else {
                    0x83ddff
                }),
            );
        }
        let mut goal = None;
        for i in 0..n {
            let j = if i + 1 == n {
                nearest.filter(|&j| j >= n).unwrap_or(i)
            } else {
                i
            };
            let v = drops[j];
            let s = v.item;
            let row = Rect::new(40., 113. + i as f32 * 74., 291., 68.);
            let hover = row.contains(u.cursor) || nearest == Some(j);
            if hover {
                goal = Some(*v);
            }
            u.boxy(row, if hover { 0x315669 } else { 0x193345 });
            let p = row.center();
            u.icon(s.id, vec2(72., p.y), 44.);
            let grade = s.roll.grade as usize;
            let name = items::name(s.id, u.en);
            let label = if s.id == 274 {
                format!("{name} · {}", gear::label(s.roll.mods[0], u.en))
            } else if gear::equipment(s.id) {
                format!("{} · {name}", gear::GRADES[grade][u.en as usize])
            } else {
                format!("{name} ×{}", s.n)
            };
            u.text(&label, vec2(209., p.y - 12.), 17, gear::COLORS[grade], 218.);
            let sec = (v.expires - d.time).ceil() as u32;
            let fits = items::fits(&d.bag, s.id, s.n);
            let status = if fits {
                u.tr("剩余", "Left")
            } else {
                u.tr("背包已满", "Bag full")
            };
            u.text(
                &format!("{status}  {}:{:02}", sec / 60, sec % 60),
                vec2(209., p.y + 13.),
                16,
                if sec <= 30 || !fits {
                    0xff8775
                } else {
                    0x99e4ff
                },
                217.,
            );
        }
        goal
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_only_tracks_live_personal_drops_in_this_interior() {
        let mut d = Island::default();
        let mut gates = d
            .world
            .isles
            .iter()
            .filter_map(|v| enter(&d.world, v.p, v.p));
        let p = gates.next().unwrap();
        let other = gates.next().unwrap();
        let r = at(&d.world, p).unwrap();
        let item = items::Stack {
            id: 280,
            n: 1,
            ..Default::default()
        };
        let make = |point, t| Drop::new(point, item, t);
        d.loot = vec![
            make(p, 5.),
            make(other, 1.),
            make(Vec2::ZERO, 2.),
            make(p, 0.),
            make(r.spring(), 3.),
        ];
        d.others.push(crate::save::Hero {
            loot: vec![make(p, 1.)],
            ..Default::default()
        });
        d.time = 600.;
        assert_eq!(r.pending(&d), vec![&d.loot[4], &d.loot[0]]);
        d.player = p;
        assert_eq!(crate::loot::pickup(&mut d), Some(item));
        assert_eq!(r.pending(&d).len(), 1);
        d.time = 603.;
        assert!(r.pending(&d).is_empty());
    }
}
