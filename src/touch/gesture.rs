//! 单指判定与双指海图手势。输出的是一次性的按下沿或连续的按钮状态，而非合成系统鼠标事件。
use super::*;
const SLOP: f32 = 13.;
const LONG: f64 = 0.45;
const PAGE: f32 = 56.;
const CHART: Rect = Rect::new(83., 111., 782., 518.);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Area {
    World,
    Hud,
    Cells,
    Pages,
    Chart,
    Place,
    Sample,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Wait,
    Drag,
    Pan,
    Scroll,
    Secondary,
    Ignore,
}
#[derive(Clone, Copy)]
enum Action {
    Hover,
    Tap,
    Down,
    Hold,
    Right,
    Place,
    Follow,
    Pan,
    Panning,
    Sample,
    Wheel(f32),
}
#[derive(Clone, Copy)]
pub(super) struct Output {
    pub(super) p: Vec2,
    action: Action,
    boost: bool,
}
impl Output {
    pub(super) fn placement(self) -> bool {
        matches!(self.action, Action::Place)
    }

    pub(super) fn apply(self, c: &mut Controls) {
        use Action::*;
        c.pointer = self.p;
        c.shift |= self.boost;
        match self.action {
            Hover => (),
            Tap => c.pressed = true,
            Down => {
                c.pressed = true;
                c.held = true;
            }
            Hold => c.held = true,
            Right | Place => {
                c.right = true;
                c.right_held = true;
            }
            Follow => c.right_held = true,
            Pan => {
                c.middle_pressed = true;
                c.middle_down = true;
            }
            Panning => c.middle_down = true,
            Sample => c.middle_pressed = true,
            Wheel(d) => c.wheel = d,
        }
    }
}

pub(super) struct Gesture {
    id: u64,
    start: Vec2,
    p: Vec2,
    since: f64,
    area: Area,
    state: State,
    second: Option<(u64, Vec2)>,
    distance: f32,
}
impl Gesture {
    pub(super) fn placement(&self) -> Option<Vec2> {
        (self.area == Area::Place).then_some(self.p)
    }

    pub(super) fn new(
        screen: Screen,
        id: u64,
        p: Vec2,
        since: f64,
        place: bool,
        sample: bool,
    ) -> Self {
        // 海图的按钮必须由单指点按触发，不进入长按编辑或平移。
        let is_button = |p: Vec2| crate::maps::CLOSE.contains(p) || crate::maps::HOME.contains(p) || crate::maps::LOCATE.contains(p);
        // 对背包仅格子启用拖动，目录滑动不能顺带合成物品；箱子右栏同样是格子。
        let area =
            match screen {
                Screen::Bag(_) if sample => Area::Sample,
                Screen::Bag(mode)
                    if (matches!(
                        mode,
                        Mode::Bag | Mode::Chest(_) | Mode::Bench | Mode::Furnace(_)
                    ) && (Rect::new(204., 141., 464., 464.).contains(p)
                        || Rect::new(46., 141., 66., 462.).contains(p)
                        || crate::inventory::TRASH.contains(p)))
                        || (matches!(mode, Mode::Chest(_))
                            && Rect::new(713., 117., 510., 510.).contains(p)) =>
                {
                    Area::Cells
                }
                Screen::Map if CHART.contains(p) => Area::Chart,
                Screen::Bag(_) => Area::Pages,
                Screen::Menu => Area::Pages,
                Screen::Map if is_button(p) || crate::maps::pins::is_button(p) || crate::maps::hunts::is_button(p) || crate::maps::gates::is_button(p) => Area::Pages,
                Screen::Map => Area::Sample,
                Screen::Play { .. } if (0..8).any(|i| crate::hud::cell(i).contains(p)) => {
                    if sample { Area::Sample } else { Area::Hud }
                }
                Screen::Play { .. }
                    if crate::maps::MINI.contains(p - crate::viewport::corner())
                        || p.y <= crate::viewport::bounds().y + 64. =>
                {
                    Area::Hud
                }
                Screen::Play { .. } if sample => Area::Sample,
                Screen::Play { .. } if place => Area::Place,
                Screen::Play { .. } => Area::World,
            };
        Self {
            id,
            start: p,
            p,
            since,
            area,
            state: State::Wait,
            second: None,
            distance: 0.,
        }
    }
    pub(super) fn owns(&self, id: u64) -> bool {
        self.id == id || self.second.is_some_and(|(s, _)| s == id)
    }
    fn out(&self, p: Vec2, action: Action) -> Output {
        Output {
            p,
            action,
            boost: self.second.is_some() && self.area != Area::Chart,
        }
    }
    pub(super) fn join(&mut self, screen: Screen, id: u64, p: Vec2, q: &mut VecDeque<Output>) {
        if self.second.is_some() || self.state == State::Secondary {
            return;
        }
        if self.area == Area::Chart && CHART.contains(p) {
            self.distance = self.p.distance(p).max(22.);
            self.state = State::Pan;
            q.push_back(self.out((self.p + p) * 0.5, Action::Pan));
        } else if !matches!(screen, Screen::Bag(_)) {
            return;
        }
        self.second = Some((id, p));
    }
    pub(super) fn event(
        &mut self,
        t: &Touch,
        bad: bool,
        now: f64,
        q: &mut VecDeque<Output>,
    ) -> bool {
        if !self.owns(t.id) {
            return false;
        }
        let ending = t.phase == TouchPhase::Ended;
        if bad {
            // 系统取消触摸（如切后台）不执行轻点，也不把正在拖的堆叠投到新格子。
            if self.state == State::Drag {
                q.push_back(self.out(self.start, Action::Hover));
            }
            return true;
        }
        if let Some((id, ref mut other)) = self.second {
            if id == t.id {
                *other = t.position;
            } else {
                self.p = t.position;
            }
            if self.area == Area::Chart {
                if ending {
                    // 一帧内完成的捏合也要先结算缩放，再拆分双指状态。
                    let remaining = *other;
                    self.tick(now, q);
                    // 剩余一指接着平移，重设锚点，不能变成标记、传送或关闭。
                    if t.id == self.id {
                        self.id = id;
                        self.p = remaining;
                    }
                    self.second = None;
                    q.push_back(self.out(self.p, Action::Pan));
                }
                return false;
            }
            if t.id == id {
                if ending {
                    self.second = None;
                }
                return false;
            }
        }
        self.p = t.position;
        let delta = self.p - self.start;
        if self.state == State::Wait && delta.length() > SLOP {
            match self.area {
                Area::World | Area::Cells => {
                    self.state = State::Drag;
                    q.push_back(self.out(self.start, Action::Down));
                }
                Area::Chart => {
                    self.state = State::Pan;
                    q.push_back(self.out(self.start, Action::Pan));
                }
                Area::Pages => self.state = State::Scroll,
                Area::Hud => self.state = State::Ignore,
                Area::Sample | Area::Place => (),
            }
        }
        if self.state == State::Scroll && delta.abs().max_element() >= PAGE {
            let d = if delta.x.abs() > delta.y.abs() {
                delta.x
            } else {
                delta.y
            };
            q.push_back(self.out(self.start, Action::Wheel(d.signum())));
            self.start = self.p;
        }
        if ending {
            self.tick(now, q);
            let action = match self.state {
                State::Wait => match self.area {
                    Area::Sample => Action::Sample,
                    Area::Place => Action::Place,
                    _ => Action::Tap,
                },
                State::Drag => Action::Hover,
                State::Pan => Action::Panning,
                _ => return true,
            };
            q.push_back(self.out(self.p, action));
        }
        ending
    }
    pub(super) fn tick(&mut self, now: f64, q: &mut VecDeque<Output>) {
        if let Some((_, p)) = self.second
            && self.area == Area::Chart
        {
            // 地图每次固定乘除 1.34。以两指中点为锚，累计跨档才缩放，滤掉指尖微颤。
            let distance = p.distance(self.p).max(22.);
            let ratio = distance / self.distance;
            if ratio >= 1.25 || ratio <= 0.8 {
                let d = if ratio > 1. { 1. } else { -1. };
                self.distance *= 1.34_f32.powf(d);
                let mut out = self.out((p + self.p) * 0.5, Action::Wheel(d));
                // 下一帧重设平移锚点，避免单帧内既平移又放大造成跳变。
                out.boost = false;
                q.push_back(out);
                q.push_back(self.out((p + self.p) * 0.5, Action::Pan));
            }
        } else if self.state == State::Wait && now - self.since >= LONG && self.long_allowed() {
            self.state = State::Secondary;
            q.push_back(self.out(self.p, Action::Right));
        }
    }
    fn long_allowed(&self) -> bool {
        matches!(
            self.area,
            Area::World | Area::Chart | Area::Cells | Area::Pages
        )
    }
    pub(super) fn progress(&self, now: f64) -> Option<(Vec2, f32)> {
        (self.state == State::Wait && self.long_allowed())
            .then_some((self.p, ((now - self.since) / LONG).clamp(0., 1.) as f32))
    }
    pub(super) fn current(&self) -> Output {
        let p = if let Some((_, p)) = self.second
            && self.area == Area::Chart
        {
            (p + self.p) * 0.5
        } else {
            self.p
        };
        self.out(
            p,
            match self.state {
                State::Drag => Action::Hold,
                State::Pan => Action::Panning,
                State::Secondary => Action::Follow,
                _ => Action::Hover,
            },
        )
    }
}
