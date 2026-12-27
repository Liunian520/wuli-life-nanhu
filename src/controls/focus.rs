use super::Mode;
use std::time::{Duration, Instant};

// Stop simulation immediately. Only the decision to show the menu is delayed
// while Windows transfers focus, never the release of the captured cursor.
const GRACE: Duration = Duration::from_millis(120);

#[derive(Default)]
pub(super) struct Focus {
    lost: Option<Instant>,
}

#[derive(Debug, PartialEq)]
pub(super) enum Action {
    Input,
    Release,
    Wait,
    Restore,
    Pause,
}

impl Focus {
    pub(super) fn suspended(&self) -> bool {
        self.lost.is_some()
    }

    pub(super) fn sample(&mut self, mode: Mode, active: bool, now: Instant) -> Action {
        if active && self.lost.is_none() {
            return Action::Input;
        }
        let first = self.lost.is_none();
        let elapsed = now.saturating_duration_since(*self.lost.get_or_insert(now));
        // A lesson already suspends play. Never discard its page on Alt+Tab.
        // Check the deadline on return too: minimized windows can stop drawing.
        if !matches!(mode, Mode::Lesson(_)) && (mode != Mode::Playing || elapsed >= GRACE) {
            self.lost = None;
            Action::Pause
        } else if active {
            self.lost = None;
            Action::Restore
        } else if first {
            Action::Release
        } else {
            Action::Wait
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Action::*, *};

    #[test]
    fn lesson_survives_long_focus_loss_and_ignores_the_activating_click() {
        let mut focus = Focus::default();
        let start = Instant::now();
        let later = start + Duration::from_secs(20);
        let page = Mode::Lesson(7);
        assert_eq!(focus.sample(page, false, start), Release);
        assert_eq!(focus.sample(page, false, later), Wait);
        assert!(focus.suspended());
        assert_eq!(focus.sample(page, true, later), Restore);
        assert_eq!(focus.sample(page, true, later), Input);
    }

    #[test]
    fn brief_focus_gap_after_exit_does_not_open_pause_menu() {
        let mut focus = Focus::default();
        let t = Instant::now();
        assert_eq!(focus.sample(Mode::Lesson(1), true, t), Input);
        assert_eq!(focus.sample(Mode::Playing, false, t), Release);
        assert_eq!(focus.sample(Mode::Playing, false, t + GRACE / 2), Wait);
        assert_eq!(focus.sample(Mode::Playing, true, t + GRACE / 2), Restore);
        assert!(!focus.suspended());
        assert_eq!(focus.sample(Mode::Playing, true, t + GRACE), Input);
    }

    #[test]
    fn background_play_pauses_even_if_minimized_between_frames() {
        for active in [false, true] {
            let mut focus = Focus::default();
            let t = Instant::now();
            assert_eq!(focus.sample(Mode::Playing, false, t), Release);
            assert_eq!(focus.sample(Mode::Playing, active, t + GRACE), Pause);
            assert!(!focus.suspended());
        }
    }
}
