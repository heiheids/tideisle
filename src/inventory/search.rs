//! 创造物品、岛民手册共用。本地搜索文字不进入存档或联机快照。
use super::*;

#[derive(Default, Clone)]
pub(crate) struct Search {
    text: String,
    focused: bool,
}

impl Search {
    pub fn new(text: &str) -> Self {
        let mut s = Self::default();
        s.append(text.chars());
        s
    }
    fn append(&mut self, chars: impl Iterator<Item = char>) {
        let left = 32usize.saturating_sub(self.text.chars().count());
        self.text
            .extend(chars.filter(|c| !c.is_control()).take(left));
    }
    pub(super) fn matcher(&self) -> impl Fn(usize) -> bool {
        let q = self.text.trim().to_ascii_lowercase();
        let number = q.strip_prefix('#').unwrap_or(&q).parse::<usize>().ok();
        move |id| {
            q.is_empty()
                || number == Some(id)
                || (number.is_none()
                    && (items::name(id, false).contains(&q)
                        || items::name(id, true).to_ascii_lowercase().contains(&q)))
        }
    }
    pub fn ids(&self) -> impl Iterator<Item = usize> {
        let matches = self.matcher();
        (0..items::LIMIT).filter(move |&id| !matches!(id, 56 | 71..=74) && matches(id))
    }
    fn clear(r: Rect) -> Rect {
        Rect::new(r.right() - 61., r.y, 61., r.h)
    }
    // 先取出本帧文字，点击聚焦时丢弃积压的打开背包/手册快捷键。
    pub fn input(&mut self, r: Rect, c: &mut Controls) -> bool {
        let text: String = std::iter::from_fn(get_char_pressed).collect();
        let old = self.text.clone();
        let active = self.focused;
        if c.pressed || c.right {
            self.focused = c.pressed && r.contains(c.pointer);
            if self.focused {
                crate::panels::keyboard::refocus();
            }
            if self.focused && Self::clear(r).contains(c.pointer) {
                self.text.clear();
            }
        } else if active {
            if c.back || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                self.focused = false;
            } else if is_key_pressed(KeyCode::Backspace) {
                self.text.pop();
            } else if is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl) {
                if is_key_pressed(KeyCode::V)
                    && let Some(paste) = macroquad::miniquad::window::clipboard_get()
                {
                    self.append(paste.chars());
                }
            } else {
                self.append(text.chars());
            }
        }
        if active || self.focused {
            Self::capture(c);
        }
        self.text != old
    }
    fn capture(c: &mut Controls) {
        *c = Controls {
            pointer: c.pointer,
            viewport: c.viewport,
            pressed: c.pressed,
            held: c.held,
            right: c.right,
            shift: c.shift && (c.pressed || c.right),
            wheel: c.wheel,
            ..Default::default()
        };
    }
    pub fn draw(&self, r: Rect, u: &Ui) {
        if self.focused {
            crate::panels::keyboard::request();
        }
        let field = Rect::new(r.x, r.y, r.w - 66., r.h);
        u.boxy(
            field,
            if self.focused {
                GOLD
            } else if field.contains(u.cursor) {
                MINT
            } else {
                PAPER
            },
        );
        let p = vec2(field.x + 18., field.center().y - 2.);
        let color = Color::from_hex(INK);
        draw_circle_lines(p.x, p.y, 7., 2., color);
        draw_line(p.x + 5., p.y + 5., p.x + 11., p.y + 11., 3., color);
        let label = if self.focused {
            format!("{}|", self.text)
        } else if self.text.is_empty() {
            u.tr("搜索中英文名称 / 编号", "Search name / ID").into()
        } else {
            self.text.clone()
        };
        u.text(
            &label,
            field.center() + vec2(14., 0.),
            17,
            INK,
            field.w - 47.,
        );
        u.button(Self::clear(r), u.tr("清空", "Clear"), false);
    }
}

#[test]
fn bench_search_uses_chest_stock_and_rechecks_guest_selection() {
    let mut d = Island {
        rules: crate::rules::Mode::Survival,
        ..Default::default()
    };
    let p = d.player;
    assert!(d.world.construct(0, p, 0., true));
    assert!(d.world.construct(8, p + vec2(160., 0.), 0., true));
    let mut guest = Inventory {
        bench_at: Some(p),
        ..Default::default()
    };
    let mut host = Inventory {
        bench_at: Some(p),
        ..Default::default()
    };
    let mode = Mode::Bench;
    for query in ["水壶", "CANTEEN", "#428"] {
        guest.search = Search::new(query);
        let list = guest.visible(&d, mode);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].out, items::CANTEEN);
    }
    guest.search = Search::new("#99999");
    assert!(guest.visible(&d, mode).is_empty());
    let mut c = Controls {
        pressed: true,
        pointer: row(0).center(),
        ..Default::default()
    };
    guest.guest_bench(&d, &mut c);
    assert!(!c.pressed);
    guest.search = Search::new("水壶");
    items::add(&mut d.world.built[1].chest, 18, 1);
    assert_eq!(host.visible(&d, mode)[0].out, items::CANTEEN);
    let mut snapshot = Inventory {
        bench_at: Some(p),
        ..Default::default()
    };
    snapshot.keep_catalog(&mut guest);
    c.pressed = true;
    snapshot.guest_bench(&d, &mut c);
    let packet: Controls = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    // 另一位玩家在点击后取走铜锭，第一行变成绳索，不能误制绳索。
    d.world.built[1].chest.fill(Stack::default());
    items::add(&mut d.bag, 7, 3);
    assert_eq!(host.visible(&d, mode)[0].out, 25);
    host.update(&mut d, mode, &packet);
    assert_eq!(items::count(&d.bag, 7), 3);
    assert_eq!(items::count(&d.bag, items::CANTEEN), 0);
    items::add(&mut d.world.built[1].chest, 18, 1);
    host.update(&mut d, mode, &packet);
    assert_eq!(items::count(&d.bag, items::CANTEEN), 1);
    assert_eq!(items::count(&d.world.built[1].chest, 18), 0);
    let mut tab = Controls {
        pressed: true,
        pointer: filter_rect(2).center(),
        ..Default::default()
    };
    snapshot.guest_bench(&d, &mut tab);
    assert!(!snapshot.visible(&d, mode).is_empty());
    assert!(
        snapshot
            .visible(&d, mode)
            .iter()
            .all(|r| category(r.out) == 2)
    );
}

#[test]
fn guest_keeps_clicked_recipe_across_snapshots_until_pointer_leaves() {
    let mut d = Island::default();
    items::add(&mut d.bag, 18, 2);
    let mut guest = Inventory::default();
    let mut host = Inventory::default();
    let mut click = Controls {
        pressed: true,
        pointer: row(0).center(),
        ..Default::default()
    };
    for _ in 0..2 {
        guest.guest_bench(&d, &mut click);
        host.update(&mut d, Mode::Bench, &click);
        let mut snapshot = Inventory::default();
        snapshot.keep_catalog(&mut guest);
        guest = snapshot;
    }
    assert_eq!(items::count(&d.bag, items::CANTEEN), 2);
    items::add(&mut d.bag, 7, 3);
    assert_eq!(guest.visible(&d, Mode::Bench)[0].out, items::CANTEEN);
    guest.guest_bench(&d, &mut click);
    host.update(&mut d, Mode::Bench, &click);
    assert_eq!(items::count(&d.bag, 7), 3);
    guest.guest_bench(
        &d,
        &mut Controls {
            pointer: row(0).center(),
            wheel: -1.,
            ..Default::default()
        },
    );
    assert!(guest.pinned_card.is_none());
    assert_eq!(guest.visible(&d, Mode::Bench)[0].out, 25);
}

#[test]
fn search_guest_click_and_snapshot() {
    let mut guest = Inventory::default();
    let mut host = Inventory::default();
    let mut d = Island {
        rules: crate::rules::Mode::Creative,
        ..Default::default()
    };
    d.bag.fill(Default::default());
    let click = |r: Rect| Controls {
        pressed: true,
        pointer: r.center(),
        ..Default::default()
    };
    guest.preview_search("iron");
    guest.guest_catalog(&d, &mut click(next()));
    assert_eq!(guest.page, 1);
    let id = guest.visible(&d, Mode::Bag)[ROWS].out;
    let mut snapshot: Inventory =
        serde_json::from_str(&serde_json::to_string(&host).unwrap()).unwrap();
    snapshot.keep_catalog(&mut guest);
    let mut c = click(row(0));
    snapshot.guest_catalog(&d, &mut c);
    assert_eq!(c.creative_item, Some(id));
    let packet: Controls = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    host.update(&mut d, Mode::Bag, &packet);
    assert_eq!(items::count(&d.bag, id), 1);
    d.bag.fill(Default::default());
    let mut middle = Controls {
        middle_pressed: true,
        shift: true,
        pointer: row(0).center(),
        ..Default::default()
    };
    snapshot.guest_catalog(&d, &mut middle);
    host.update(&mut d, Mode::Bag, &middle);
    assert_eq!(items::count(&d.bag, id), items::stack_limit(id));
    d.bag.fill(Default::default());
    c.creative_item = Some(items::LIMIT);
    host.update(&mut d, Mode::Bag, &c);
    assert!(d.bag.iter().all(|s| s.n == 0));
    d.rules = crate::rules::Mode::Survival;
    host.update(&mut d, Mode::Bag, &packet);
    assert!(d.bag.iter().all(|s| s.n == 0));
}

#[test]
fn search_names_numbers_and_focus() {
    for q in [" 铁镐 ", "IRON pickAXE", "#35", "35"] {
        assert_eq!(Search::new(q).ids().collect::<Vec<_>>(), [35]);
    }
    assert_eq!(Search::new("0").ids().next(), Some(0));
    assert_eq!(Search::new(" ").ids().count(), items::LIMIT - 5);
    assert_eq!(Search::new("#29292").ids().count(), 0);
    assert_eq!(Search::new(&"鱼\n".repeat(50)).text.chars().count(), 32);
    let mut c = Controls {
        back: true,
        help: true,
        eat: true,
        bag: true,
        hot: Some(2),
        pressed: true,
        wheel: -1.,
        ..Default::default()
    };
    Search::capture(&mut c);
    assert!(!c.back && !c.help && !c.eat && !c.bag && c.hot.is_none());
    assert!(c.pressed && c.wheel < 0.);
}
