//! 遗迹大地图的悬停路线。只读当前角色状态；不创建海图标记，也不发送移动指令。
use super::*;
use crate::save::Island;
use std::collections::VecDeque;
mod intel;

impl Interior {
    /// 四向 BFS 避免从两个墙角之间斜穿。路径包含首尾格心，单位为副本局部格。
    pub(super) fn trail(&self, from: Vec2, to: Vec2) -> Option<Vec<usize>> {
        let index = |p: Vec2| {
            let v = (p - self.offset) / TILE;
            if !v.is_finite() || v.min_element() < 0. || v.max_element() >= SIDE as f32 {
                return None;
            }
            let k = v.y as usize * SIDE + v.x as usize;
            self.plan.floor[k].then_some(k)
        };
        let first = index(from)?;
        let last = index(to)?;
        let mut prev = [usize::MAX; SIDE * SIDE];
        prev[first] = first;
        let mut queue = VecDeque::from([first]);
        while let Some(k) = queue.pop_front() {
            if k == last {
                let mut path = vec![last];
                let mut at = last;
                while at != first {
                    at = prev[at];
                    path.push(at);
                }
                path.reverse();
                return Some(path);
            }
            for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let Some(x) = (k % SIDE).checked_add_signed(dx).filter(|&x| x < SIDE) else {
                    continue;
                };
                let Some(y) = (k / SIDE).checked_add_signed(dy).filter(|&y| y < SIDE) else {
                    continue;
                };
                let n = y * SIDE + x;
                if prev[n] == usize::MAX && self.plan.floor[n] {
                    prev[n] = k;
                    queue.push_back(n);
                }
            }
        }
        None
    }

    pub(super) fn guide(&self, d: &Island, u: &Ui, start: Vec2, scale: f32) {
        let Some(chief) = self.plan.guards.iter().find(|g| g.rank == 2) else {
            return;
        };
        let project = |p: Vec2| start + (p - self.offset) / TILE * scale;
        let boss = self.offset + chief.p;
        let q = project(boss);
        draw_poly(q.x, q.y, 3, 13., -90., Color::from_hex(0xff8899));
        let (spent, opened) = self.used_facilities(d);
        let vault = crate::loot::vault_rune(self.isle.biome, self.tier() >= 2)
            .map(|r| {
                format!(
                    "{} · {}",
                    u.tr("宝匣", "Vault"),
                    crate::gear::label(r.roll.mods[0], u.en)
                )
            })
            .unwrap_or_else(|| u.tr("宝匣", "Vault").to_owned());
        let bonus = self.vein(&d.world).then(|| self.vein_hint(u.en));
        let site = self.recall_site(d);
        // 与悬停路线使用相同四向格数，不能用直线距离低估绕墙成本。
        let title = |goal, name: &str| {
            if site.is_some()
                && let Some(path) = self.trail(d.player, goal)
            {
                let n = path.len() - 1;
                return if u.en {
                    format!("{name} · {n} tiles")
                } else {
                    format!("{name} · {n} 格")
                };
            }
            name.to_owned()
        };
        let exit = title(self.gate(), u.tr("出口", "Exit"));
        let back = title(self.vault(), u.tr("回程匣", "Return vault"));
        let rows = [
            (
                self.gate(),
                0xffd557,
                exit.as_str(),
                u.gesture("右键石门返回岛屿", "Right-click gate to leave", "长按石门返回岛屿", "Hold gate to leave"),
                false,
            ),
            (
                self.spring(),
                0x64ffd6,
                u.tr("疗愈泉", "Spring"),
                u.tr("二选一 · 生命 +35 或补满水分", "+35 HP or refill water"),
                spent,
            ),
            (
                self.vault(),
                if site.is_some() { 0x86f5ff } else { 0xff9b61 },
                if site.is_some() {
                    back.as_str()
                } else {
                    vault.as_str()
                },
                match site {
                    Some(Ok(())) => u.tr("到匣旁用泉水返回石门", "Spend spring at vault for gate"),
                    Some(Err(msg)) => msg[u.en as usize],
                    None => bonus
                        .as_deref()
                        .unwrap_or(u.tr("引开守卫 · 装备 + 符文", "Lure guards · gear + rune")),
                },
                opened && spent,
            ),
            (
                boss,
                0xff8899,
                u.tr("首领厅 · 悬停看招式", "Boss hall · hover for moves"),
                u.tr(
                    "红色预警时命中可打断大招",
                    "Hit during wind-up to interrupt",
                ),
                false,
            ),
        ];
        u.boxy(Rect::new(938., 118., 308., 414.), 0x122534);
        u.text(
            u.tr("悬停查看路线", "Hover for a route"),
            vec2(1092., 147.),
            21,
            0xffdc90,
            276.,
        );
        let drop = self.recovery(d, u, project);
        let mut route = drop.map(|v| (v.p, 0x83ddff));
        for (i, (goal, color, name, tip, used)) in rows.into_iter().enumerate() {
            let y = 172. + i as f32 * 77.;
            let rect = Rect::new(950., y, 284., 70.);
            let hover = route.is_none()
                && !used
                && (rect.contains(u.cursor) || project(goal).distance(u.cursor) < 16.);
            let c = if used { 0x98acb4 } else { color };
            u.boxy(rect, if hover { 0x315669 } else { 0x193345 });
            u.text(name, vec2(1092., y + 21.), 20, c, 265.);
            u.text(
                if used {
                    u.tr("本轮已使用", "Used this run")
                } else {
                    tip
                },
                vec2(1092., y + 48.),
                16,
                0xe0eef0,
                267.,
            );
            if hover {
                route = Some((goal, c));
            }
        }
        if let Some((goal, c)) = route
            && let Some(path) = self.trail(d.player, goal)
        {
            let cell = |k: usize| {
                start + (vec2((k % SIDE) as f32, (k / SIDE) as f32) + Vec2::splat(0.5)) * scale
            };
            for pair in path.windows(2) {
                let a = cell(pair[0]);
                let b = cell(pair[1]);
                draw_line(a.x, a.y, b.x, b.y, 4., Color::from_hex(c));
            }
            let q = project(goal);
            draw_circle_lines(q.x, q.y, 17., 2., WHITE);
        }
        u.text(
            u.tr("仅显示通路 · 不避开敌人", "Routes do not avoid enemies"),
            vec2(1092., 501.),
            16,
            0xaec9cf,
            277.,
        );
        if route == Some((boss, 0xff8899)) {
            intel::draw(u, chief, self.isle.biome, d.wild.room_boss_level(boss));
        }
        if let Some(v) = drop.filter(|v| crate::gear::equipment(v.item.id)) {
            crate::sheet::appraise(d, u, v.item);
        }
    }
}
