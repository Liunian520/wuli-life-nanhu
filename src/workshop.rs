//! Built-in activities consume observations. Only the host can change the game.
use super::*;

pub(crate) enum PickerAction {
    Stay,
    Back,
    Switch,
    Challenge(usize),
    Start,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Travel {
    Any,
    Walk,
    Ride,
}
impl Travel {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Any => "到达",
            Self::Walk => "步行",
            Self::Ride => "骑行",
        }
    }
}
pub(crate) struct Step {
    pub place: usize,
    pub travel: Travel,
    pub hold: u8,
}
pub(crate) struct Pack {
    pub id: &'static str,
    pub version: &'static str,
    pub author: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub limit: u16,
    pub steps: &'static [Step],
}
// Built-in routes reuse the existing commute and timed-tour rules. Keep
// them out of the JSON pack indices, completion bits and submission format.
pub(crate) const CAMPUS: [(&str, Option<usize>); 3] = [
    ("图书馆自习", Some(1)),
    ("博学楼早八", Some(3)),
    ("环校打卡", None),
];

pub(crate) static PACKS: &[Pack] = include!(concat!(env!("OUT_DIR"), "/workshop.rs"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Guide {
    Play,
    Invite,
    Submit,
}

impl Guide {
    pub fn step(self, forward: bool) -> Self {
        match (self, forward) {
            (Self::Play, true) | (Self::Submit, false) => Self::Invite,
            (Self::Invite, true) | (Self::Play, false) => Self::Submit,
            _ => Self::Play,
        }
    }
}

#[derive(Default)]
pub(crate) struct GuideScroll {
    // UTF-8 byte offset in the unwrapped text. MAX follows the end of the guide.
    pub anchor: std::cell::Cell<usize>,
    pub step: std::cell::Cell<i8>,
    pub layout: std::cell::RefCell<GuideLayout>,
}

// A single set of slices into the guide's static text, released on close/tab change.
#[derive(Default)]
pub(crate) struct GuideLayout {
    pub key: Option<(Guide, f32, f32, f32)>,
    pub lines: Vec<(&'static str, u32)>,
    pub caption: &'static str,
}

#[derive(Default)]
pub(crate) struct Session {
    pub guide: Option<Guide>,
    pub guide_scroll: GuideScroll,
    pub browsing: bool,
    pub campus: Option<usize>,
    pub selected: usize,
    pub preview: usize,
    active: Option<Run>,
    completed: u64,
}
pub(crate) struct Run {
    pub pack: usize,
    pub index: usize,
    pub held: f32,
    pub elapsed: f32,
}
struct Observation {
    dt: f32,
    inside: bool,
    travel: Travel,
}
#[derive(Debug, PartialEq)]
enum Event {
    Next,
    Finished,
    Timeout,
}

impl Session {
    pub fn set_guide(&mut self, page: Option<Guide>) {
        self.guide_scroll = GuideScroll::default();
        self.guide = page;
        #[cfg(target_arch = "wasm32")]
        controls::nanhu_workshop_guide(page.is_some() as i32);
    }
    pub fn back_in_picker(&mut self) -> bool {
        self.close_guide() || self.campus.take().is_some()
    }
    pub fn close_guide(&mut self) -> bool {
        if self.guide.is_none() {
            return false;
        }
        self.set_guide(None);
        true
    }

    pub fn current(&self) -> Option<(&'static Pack, &Run)> {
        self.active.as_ref().map(|run| (&PACKS[run.pack], run))
    }
    pub fn target(&self) -> Option<usize> {
        self.current()
            .map(|(pack, run)| pack.steps[run.index].place)
    }
    pub fn done(&self, i: usize) -> bool {
        self.completed & (1u64 << i) != 0
    }
    pub fn stop(&mut self) {
        self.active = None;
    }
    pub fn select(&mut self, i: usize) {
        self.selected = i % PACKS.len();
        self.preview = 0;
    }
    fn start(&mut self) {
        self.active = Some(Run {
            pack: self.selected,
            index: 0,
            held: 0.,
            elapsed: 0.,
        });
    }
    fn advance(&mut self, o: Observation) -> Option<Event> {
        let run = self.active.as_mut()?;
        let pack = &PACKS[run.pack];
        // No wall clock, no missed steps on resume, and at most one transition per tick.
        run.elapsed += o.dt;
        if pack.limit > 0 && run.elapsed > f32::from(pack.limit) {
            self.stop();
            return Some(Event::Timeout);
        }
        let step = &pack.steps[run.index];
        if !o.inside || (step.travel != Travel::Any && o.travel != step.travel) {
            run.held = 0.;
            return None;
        }
        run.held += o.dt;
        if run.held < f32::from(step.hold) {
            return None;
        }
        run.held = 0.;
        run.index += 1;
        if run.index < pack.steps.len() {
            return Some(Event::Next);
        }
        self.completed |= 1u64 << run.pack;
        self.stop();
        Some(Event::Finished)
    }
}

impl Game {
    pub(crate) fn workshop_allowed(&self) -> bool {
        !self.trial && matches!(self.mode, PlayMode::Sightseeing | PlayMode::Daily)
    }
    pub(crate) fn on_campus_route(&self, i: usize) -> bool {
        self.challenge
            .as_ref()
            .is_some_and(|r| Some(r.destination()) == CAMPUS[i].1)
    }

    pub(crate) fn start_campus_route(&mut self, walls: &[Block], i: usize) {
        self.journal.workshop.campus = None;
        if !self.workshop_allowed() || !self.can_travel() || self.on_campus_route(i) {
            return;
        }
        if let Some(dest) = CAMPUS[i].1 {
            self.start_ride(walls, dest);
        } else {
            self.reset_round(true);
            self.say("环校计时   /   集齐七处地标".into());
        }
    }

    pub(crate) fn start_workshop(&mut self) {
        if !self.workshop_allowed() || !self.can_travel() {
            return;
        }
        self.clear_activity();
        self.wildlife.watching = false;
        self.deliveries.tracking = None;
        self.dorm = None;
        self.path.clear();
        self.journal.workshop.start();
        let pack = &PACKS[self.journal.workshop.selected];
        self.say(format!(
            "{}  /  {}",
            pack.title, STOPS[pack.steps[0].place].0
        ));
    }
    pub(crate) fn step_workshop(&mut self, dt: f32) {
        let Some((pack, run)) = self.journal.workshop.current() else {
            return;
        };
        if !self.workshop_allowed()
            || self.journal.active.is_some()
            || self.challenge.is_some()
            || self.deliveries.tracking.is_some()
            || self.event_active()
            || self.pursuit.is_some()
        {
            self.journal.workshop.stop();
            return;
        }
        let at = stop(pack.steps[run.index].place);
        let inside = !self.bird
            && !self.vehicle_action_active()
            && self.p.distance_squared(at) < 4.5 * 4.5
            && (self.h - traversal::vehicle_ground(self.p)).abs() <= 1.6;
        let travel = if self.driving {
            Travel::Any
        } else if self.bike {
            Travel::Ride
        } else {
            Travel::Walk
        };
        match self
            .journal
            .workshop
            .advance(Observation { dt, inside, travel })
        {
            Some(Event::Next) => {
                if let Some(i) = self.journal.workshop.target() {
                    self.say(format!("下一站  /  {}", STOPS[i].0));
                }
            }
            Some(Event::Finished) => self.say(format!("已完成  /  {}", pack.title)),
            Some(Event::Timeout) => self.say(format!("时间到  /  {}", pack.title)),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_challenges_preserves_pack_selection_and_run() {
        let mut s = Session::default();
        s.select(1);
        s.start();
        let pack = s.selected;
        s.campus = Some(2);
        s.set_guide(Some(Guide::Play));
        assert!(s.back_in_picker());
        assert_eq!(s.campus, Some(2));
        assert!(s.back_in_picker());
        assert_eq!(s.campus, None);
        assert!(!s.back_in_picker());
        assert_eq!(s.selected, pack);
        assert_eq!(s.current().unwrap().1.pack, pack);
    }

    #[test]
    fn workshop_routes_use_existing_challenges_and_keep_records() {
        let s = world();
        for mode in [PlayMode::Sightseeing, PlayMode::Daily] {
            let mut g = Game {
                mode,
                best_trial: Some(83.),
                ..Default::default()
            };
            g.start_workshop();
            for (i, dest) in [(0, 1), (1, 3)] {
                g.start_campus_route(&s.walls, i);
                assert_eq!(g.challenge.as_ref().unwrap().destination(), dest);
                assert!(g.journal.workshop.current().is_none());
                g.start_campus_route(&s.walls, i);
                assert!(g.on_campus_route(i));
                assert_eq!(g.mode, mode);
            }
            g.start_campus_route(&s.walls, 2);
            assert!(g.trial && g.challenge.is_none());
            assert_eq!(g.best_trial, Some(83.));
            assert_eq!(g.mode, mode);
        }
    }

    fn index(id: &str) -> usize {
        PACKS.iter().position(|p| p.id == id).unwrap()
    }
    fn sample(s: &mut Session, dt: f32, inside: bool, travel: Travel) -> Option<Event> {
        s.advance(Observation { dt, inside, travel })
    }

    #[test]
    fn all_packs_play_through_without_mutating_the_catalog() {
        for (i, p) in PACKS.iter().enumerate() {
            let mut s = Session::default();
            s.select(i);
            s.start();
            for (j, step) in p.steps.iter().enumerate() {
                assert_eq!(s.target(), Some(step.place));
                let event = sample(&mut s, f32::from(step.hold).max(0.01), true, step.travel);
                assert_eq!(
                    event,
                    Some(if j + 1 == p.steps.len() {
                        Event::Finished
                    } else {
                        Event::Next
                    }),
                    "{}",
                    p.id
                );
            }
            assert!(s.done(i));
            assert!(s.target().is_none());
            assert_eq!(sample(&mut s, 0.1, true, Travel::Walk), None);
            s.start();
            assert_eq!(s.current().unwrap().1.index, 0);
            s.stop();
            assert!(s.done(i));
        }
    }

    #[test]
    fn guide_navigation_preserves_selection_and_active_progress() {
        let mut s = Session::default();
        s.select(index("liunian520.campus"));
        s.start();
        sample(&mut s, 1., true, Travel::Walk);
        let other = index("liunian520.ride");
        s.select(other);
        s.set_guide(Some(Guide::Play));
        for expected in [Guide::Invite, Guide::Submit, Guide::Play] {
            let page = s.guide.unwrap();
            assert_eq!(page.step(true), expected);
            assert_eq!(expected.step(false), page);
            s.set_guide(Some(expected));
        }
        assert!(s.close_guide());
        assert!(!s.close_guide());
        assert_eq!(s.selected, other);
        assert_eq!(s.current().unwrap().1.held, 1.);
        assert_eq!(sample(&mut s, 1., true, Travel::Walk), Some(Event::Next));
    }

    #[test]
    fn hold_must_be_continuous_and_the_selected_card_does_not_change_the_run() {
        let mut s = Session::default();
        s.select(index("liunian520.campus"));
        s.start();
        s.select(index("liunian520.ride"));
        for (inside, motion) in [
            (false, Travel::Walk),
            (true, Travel::Ride),
            (true, Travel::Any),
        ] {
            assert_eq!(sample(&mut s, 1.5, true, Travel::Walk), None);
            assert_eq!(sample(&mut s, 1., inside, motion), None);
            assert_eq!(s.current().unwrap().1.held, 0.);
        }
        assert_eq!(sample(&mut s, 2., true, Travel::Walk), Some(Event::Next));
        assert_eq!(s.target(), Some(3));
    }

    #[test]
    fn timeout_and_cancellation_never_award_completion() {
        let mut s = Session::default();
        s.select(index("liunian520.ride"));
        s.start();
        assert_eq!(sample(&mut s, 180., true, Travel::Walk), None);
        assert_eq!(
            sample(&mut s, 0.1, true, Travel::Ride),
            Some(Event::Timeout)
        );
        assert_eq!(s.completed, 0);
        s.start();
        assert_eq!(sample(&mut s, 0.1, true, Travel::Ride), Some(Event::Next));
        s.stop();
        assert_eq!(s.completed, 0);
    }

    #[test]
    fn ordinary_host_isolates_badges_navigation_and_resets() {
        let mut g = Game::default();
        g.journal.records.badges = 5;
        g.visited = 127;
        g.journal.workshop.select(index("liunian520.campus"));
        g.start_workshop();
        assert_eq!(g.target_stop(), 2);
        g.navigate(&[]);
        assert!(!g.path.is_empty());
        g.p = stop(2);
        g.h = traversal::vehicle_ground(g.p) + 4.;
        g.step_workshop(3.);
        assert_eq!(g.target_stop(), 2);
        g.h -= 4.;
        g.step_workshop(2.);
        assert_eq!(g.target_stop(), 3);
        g.p = stop(3);
        g.h = traversal::vehicle_ground(g.p);
        g.step_workshop(0.1);
        assert!(g.journal.workshop.done(index("liunian520.campus")));
        assert_eq!(g.journal.records.badges, 5);
        g.start_workshop();
        g.select_stop(2);
        assert!(g.journal.workshop.target().is_none());
        g.reset_round(true);
        g.start_workshop();
        assert!(g.journal.workshop.target().is_none());
        assert_eq!(g.journal.workshop.completed, 0);
        assert_eq!(g.journal.records.badges, 5);
    }
}
