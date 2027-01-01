use super::MouseButton;
use std::cell::Cell;

pub(super) fn button(control: bool, command: bool) -> MouseButton {
    if control {
        MouseButton::Right
    } else if command {
        MouseButton::Middle
    } else {
        MouseButton::Left
    }
}

// Game menus and the hotbar consume one step per frame. Keep fractional travel,
// but do not queue a burst of future actions after the fingers lift.
#[derive(Default)]
pub(super) struct Scroll(f64);

impl Scroll {
    // Horizontal motion is continuous. Only the vertical hotbar/page
    // gesture needs discrete steps, even when both deltas arrive together.
    pub(super) fn precise(&mut self, dx: f64, dy: f64, began: bool, momentum: bool) -> (f64, f64) {
        let vertical = self.step(dy, began, momentum);
        (if momentum { 0. } else { dx }, vertical)
    }

    fn step(&mut self, dy: f64, began: bool, momentum: bool) -> f64 {
        const STEP: f64 = 32.;
        if began || momentum || dy * self.0 < 0. {
            self.0 = 0.;
        }
        if momentum {
            return 0.;
        }
        self.0 += dy;
        let steps = (self.0 / STEP).trunc();
        self.0 %= STEP;
        steps.clamp(-1., 1.) * 10.
    }
}

thread_local! {
    static PINCH: Cell<f32> = const { Cell::new(0.) };
}

pub(super) fn magnify(amount: f32) {
    if amount.is_finite() {
        PINCH.with(|p| p.set(p.get() + amount));
    }
}

/// Drain once per frame, independently of wheel events and the hotbar.
pub fn take_magnification() -> f32 {
    PINCH.with(|p| p.replace(0.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_click_modifiers() {
        assert_eq!(button(false, false), MouseButton::Left);
        assert_eq!(button(false, true), MouseButton::Middle);
        assert_eq!(button(true, false), MouseButton::Right);
        assert_eq!(button(true, true), MouseButton::Right);
    }

    #[test]
    fn precise_scroll_filters_drift_momentum_and_reversals() {
        let mut s = Scroll::default();
        assert_eq!(s.step(18., true, false), 0.);
        assert_eq!(s.step(16., false, false), 10.);
        assert_eq!(s.step(300., false, true), 0.);
        assert_eq!(s.step(26., true, false), 0.);
        assert_eq!(s.step(-33., false, false), -10.);
        assert_eq!(s.step(-28., false, false), 0.);
        assert_eq!(s.step(-10., true, false), 0.);
    }

    #[test]
    fn horizontal_motion_survives_vertical_filtering() {
        let mut s = Scroll::default();
        assert_eq!(s.precise(5., 0., true, false), (5., 0.));
        assert_eq!(s.precise(-2., 4., false, false), (-2., 0.));
        assert_eq!(s.precise(1., 28., false, false), (1., 10.));
        assert_eq!(s.precise(2., 40., false, true), (0., 0.));
    }

    #[test]
    fn pinch_is_consumed_once() {
        magnify(0.125);
        magnify(0.25);
        assert_eq!(take_magnification(), 0.375);
        assert_eq!(take_magnification(), 0.);
    }
}
