//! Player Foley, shared by desktop and web. See docs/FOOTSTEPS.md.
mod surface;
mod voice;

use crate::{
    Game, PlayMode, Scene,
    traversal::{FootCue, Stance},
};
use std::f32::consts::PI;
use surface::Floor;
#[cfg(test)]
use voice::{CONCRETE, TILE, landing_sound};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    Step(f32),
    PushOff,
    Land(f32),
    Splash(f32),
    Stroke(f32),
}

#[derive(Default)]
pub(super) struct Tracker {
    mode: Option<PlayMode>,
    contact: Option<f32>,
    stroke: Option<bool>,
    sequence: u32,
    recover: Option<f32>,
}

fn blocked(g: &Game) -> bool {
    g.map
        || g.bike
        || g.scooter
        || g.driving
        || g.vehicle_action_active()
        || (g.mode == PlayMode::Invasion && (g.raid.dropping() || g.raid.finished()))
}

pub(super) fn should_open(g: &Game, paused: bool) -> bool {
    let m = &g.motion;
    !paused
        && (!g.map && m.dive.cue.is_some()
            || !blocked(g)
                && (m.foot_cue.is_some()
                    || (m.grounded
                        && !m.climbing()
                        && m.stance != Stance::Crawl
                        && m.step_speed >= 0.3)))
}

impl Tracker {
    fn reset_beats(&mut self) {
        self.contact = None;
        self.stroke = None;
        self.recover = None;
    }

    fn beat(&mut self, g: &Game) -> Option<Action> {
        let m = &g.motion;
        if !m.grounded || m.climbing() || m.stance == Stance::Crawl || g.downed > 0. {
            self.reset_beats();
            return None;
        }
        // Count resolved travel, never commanded speed or a recoil push.
        let speed = m.step_speed.min(g.velocity.length());
        if m.water >= 0.62 {
            self.contact = None;
            // The two wrists in traversal::Pose enter half a stroke apart.
            let arm = m.fx.stroke >= PI;
            let last = self.stroke.replace(arm)?;
            return (arm != last && speed >= 0.3).then_some(Action::Stroke(m.fx.pace));
        }
        self.stroke = None;
        // Fixed onset within the 0.52–0.86 radian sole plant in models::gait.
        // Braking cannot shift a beat backwards and skipped beats never queue.
        let contact = ((g.phase + 0.7) / PI).floor();
        let last = self.contact.replace(contact)?;
        if contact <= last || speed < 0.3 {
            return None;
        }
        if let Some(phase) = self.recover.take()
            && (0. ..1.3).contains(&(g.phase - phase))
        {
            return None;
        }
        Some(Action::Step(speed))
    }

    pub(super) fn step(&mut self, g: &mut Game, scene: &Scene, gain: f32) -> Option<Vec<f32>> {
        // Consume before any return: closing the map or unmuting cannot
        // replay an impact. A landing replaces the stride on that frame.
        let cue = g.motion.foot_cue.take();
        // On the fatal tick the combat result already exists. Play the last
        // exhalation once, even though ordinary strides are now blocked.
        if let Some(cue) = g.motion.dive.cue.take() {
            self.reset_beats();
            if !g.map && gain > 0. {
                self.sequence = self.sequence.wrapping_add(1);
                return Some(voice::breath(cue, gain.min(0.54), self.sequence));
            }
            return None;
        }
        if self.mode != Some(g.mode) {
            self.mode = Some(g.mode);
            self.reset_beats();
        }
        if blocked(g) || gain <= 0. {
            self.reset_beats();
            return None;
        }
        let (mut p, mut h, mut depth) = (g.p, g.h, g.motion.water);
        let action = if let Some(cue) = cue {
            self.reset_beats();
            self.recover = Some(g.phase);
            match cue {
                FootCue::PushOff {
                    p: start,
                    h: ground,
                    water,
                } => {
                    (p, h, depth) = (start, ground, water);
                    Action::PushOff
                }
                FootCue::Land(speed) => Action::Land(speed),
                FootCue::Splash(strength) => Action::Splash(strength),
            }
        } else {
            self.beat(g)?
        };
        let (floor, wet) = if matches!(action, Action::Splash(_) | Action::Stroke(_)) {
            (Floor::Paving, 0.)
        } else {
            surface::probe(scene, p, h, (g.weather_level() - 1.).max(0.))
        };
        self.sequence = self.sequence.wrapping_add(1);
        let mut samples = voice::Voice {
            floor,
            wet,
            depth,
            crouch: g.motion.stance == Stance::Squat,
            serial: self.sequence,
        }
        .render(action, gain.min(0.54));
        if g.motion.dive.submerged() {
            voice::damp(&mut samples, 0.11);
        }
        Some(samples)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Vec2, library};

    fn step(g: &mut Game, tracker: &mut Tracker, gain: f32) -> Option<Vec<f32>> {
        tracker.step(g, &Scene::default(), gain)
    }

    #[test]
    fn footsteps_follow_ground_travel_independently_of_frame_rate() {
        for hz in [30, 60, 144] {
            let mut g = Game::default();
            g.start_extraction();
            g.motion.grounded = true;
            let mut tracker = Tracker::default();
            assert!(step(&mut g, &mut tracker, 0.24).is_none());
            let mut hits = 0;
            for _ in 0..hz * 2 {
                g.velocity = Vec2::X * 4.;
                g.foot_step_with_input(1. / hz as f32, false, false, Vec2::X);
                hits += usize::from(step(&mut g, &mut tracker, 0.24).is_some());
                assert!(step(&mut g, &mut tracker, 0.24).is_none());
            }
            // 8 metres at 4 m/s, with a step length of 1.132 metres.
            assert_eq!(hits, 7, "{hz} Hz");
        }
    }

    #[test]
    fn no_replay_after_jump_pause_map_or_a_stationary_push() {
        let mut g = Game::default();
        g.start_extraction();
        let mut tracker = Tracker::default();
        g.motion.grounded = true;
        g.velocity = Vec2::X * 5.;
        g.motion.step_speed = 5.;
        assert!(step(&mut g, &mut tracker, 0.3).is_none());
        g.phase += PI;
        assert!(step(&mut g, &mut tracker, 0.3).is_some());
        for (grounded, map, gain) in [(false, false, 0.3), (true, false, 0.), (true, true, 0.3)] {
            g.motion.grounded = grounded;
            g.map = map;
            g.phase += PI;
            assert!(step(&mut g, &mut tracker, gain).is_none());
            g.motion.grounded = true;
            g.map = false;
            assert!(step(&mut g, &mut tracker, 0.3).is_none());
        }
        g.velocity = Vec2::ZERO;
        g.phase += PI;
        assert!(step(&mut g, &mut tracker, 0.3).is_none());
        g.velocity = Vec2::X * 5.;
        assert!(step(&mut g, &mut tracker, 0.3).is_none());
    }

    #[test]
    fn solo_contacts_change_at_the_door_and_remain_quiet() {
        let mut g = Game::default();
        let mut tracker = Tracker::default();
        g.deploy_defense(0);
        g.motion.grounded = true;
        g.motion.step_speed = 6.;
        g.velocity = Vec2::X * 6.;
        assert!(step(&mut g, &mut tracker, 0.54).is_none());
        assert!(tracker.contact.is_none());
        g.step_insertion(0., &crate::Scene::stage(), true);
        assert!(step(&mut g, &mut tracker, 0.54).is_none());
        for (position, samples) in [(g.p, &CONCRETE), (library::CENTER, &TILE)] {
            g.p = position;
            for n in 1..=4 {
                g.phase += PI;
                let pcm = step(&mut g, &mut tracker, 0.54).unwrap();
                assert!((pcm.len() as f32 - samples[n % 4].len() as f32 / 2.).abs() <= 300.);
                assert_eq!(pcm.first(), Some(&0.));
                assert_eq!(pcm.last(), Some(&0.));
                let peak = pcm.iter().fold(0_f32, |a, b| a.max(b.abs()));
                assert!((0.1..0.22).contains(&peak));
                assert!(samples[n % 4] != samples[(n + 1) % 4]);
            }
        }
        g.leave_extraction();
        g.phase += PI;
        assert!(step(&mut g, &mut tracker, 0.54).is_none());
        assert!(tracker.contact.is_none());
    }

    #[test]
    fn daily_and_sightseeing_use_the_same_grounded_contacts() {
        for mode in [PlayMode::Daily, PlayMode::Sightseeing] {
            let mut g = Game {
                mode,
                ..Game::default()
            };
            g.motion.grounded = true;
            g.motion.step_speed = 4.;
            g.velocity = Vec2::X * 4.;
            let mut tracker = Tracker::default();
            assert!(step(&mut g, &mut tracker, 0.3).is_none());
            g.phase += PI;
            let pcm = step(&mut g, &mut tracker, 0.3).expect("ground travel should have a contact");
            assert!(pcm.iter().any(|sample| sample.abs() > 0.03));
            assert!(should_open(&g, false));
            assert!(!should_open(&g, true));
        }
    }

    #[test]
    fn landing_cue_is_short_bounded_and_click_free() {
        let cue = landing_sound(0.3);
        assert_eq!(cue.len(), 2_760);
        assert_eq!(cue.first(), Some(&0.));
        assert_eq!(cue.last(), Some(&0.));
        assert!(cue.iter().all(|sample| sample.is_finite()));
        assert!(cue.iter().any(|sample| sample.abs() > 0.03));
        assert!(
            cue.iter()
                .fold(0., |peak: f32, sample| peak.max(sample.abs()))
                < 0.4
        );
    }

    fn energy(samples: &[f32]) -> f32 {
        samples.iter().map(|x| x * x).sum()
    }

    #[test]
    fn only_a_physical_jump_plays_a_push_and_a_single_landing() {
        for hz in [30, 60, 144] {
            let mut g = Game::default();
            let mut tracker = Tracker::default();
            let dt = 1. / hz as f32;
            g.motion.stance = Stance::Squat;
            g.foot_step_with_input(dt, true, false, Vec2::ZERO);
            assert_eq!(g.motion.stance, Stance::Stand);
            assert!(step(&mut g, &mut tracker, 0.24).is_none());
            g.foot_step_with_input(dt, true, true, Vec2::ZERO);
            assert!(!g.motion.grounded && should_open(&g, false));
            assert!(matches!(g.motion.foot_cue, Some(FootCue::PushOff { .. })));
            let push = step(&mut g, &mut tracker, 0.24).unwrap();
            let mut landings = 0;
            for frame in 1..=hz {
                // A second tap in midair must not sound like a double jump.
                g.foot_step_with_input(dt, frame == 3, true, Vec2::ZERO);
                let cue = g.motion.foot_cue;
                if let Some(land) = step(&mut g, &mut tracker, 0.24) {
                    assert!(matches!(cue, Some(FootCue::Land(v)) if (v-5.9).abs()<0.02));
                    assert!(g.motion.grounded && energy(&land) > energy(&push));
                    landings += 1;
                }
                assert!(step(&mut g, &mut tracker, 0.24).is_none());
            }
            assert_eq!(landings, 1, "{hz} Hz");
        }
    }

    #[test]
    fn ledge_falls_have_no_launch_and_a_muted_impact_never_replays() {
        let mut tracker = Tracker::default();
        let mut g = Game {
            h: 2.,
            ..Game::default()
        };
        for _ in 0..60 {
            g.foot_step_with_input(1. / 60., false, false, Vec2::ZERO);
            if !g.motion.grounded {
                assert!(step(&mut g, &mut tracker, 0.24).is_none());
                continue;
            }
            assert!(matches!(g.motion.foot_cue, Some(FootCue::Land(_))));
            assert!(step(&mut g, &mut tracker, 0.).is_none());
            assert!(step(&mut g, &mut tracker, 0.24).is_none());
            return;
        }
        panic!("missing landing");
    }

    #[test]
    fn breath_events_are_consumed_once_even_when_muted_or_on_the_result_frame() {
        use crate::traversal::dive::Breath;
        let mut tracker = Tracker::default();
        let mut g = Game::default();
        g.motion.dive.cue = Some(Breath::Enter);
        assert!(!should_open(&g, true) && should_open(&g, false));
        assert!(step(&mut g, &mut tracker, 0.).is_none());
        assert!(step(&mut g, &mut tracker, 0.26).is_none());
        g.map = true;
        g.motion.dive.cue = Some(Breath::Warning);
        assert!(step(&mut g, &mut tracker, 0.26).is_none());
        g.map = false;
        assert!(step(&mut g, &mut tracker, 0.26).is_none());
        g.start_invasion(0);
        assert!(g.raid.drowning_damage(100.));
        g.motion.dive.cue = Some(Breath::Last);
        assert!(should_open(&g, false));
        assert!(step(&mut g, &mut tracker, 0.26).is_some());
        assert!(step(&mut g, &mut tracker, 0.26).is_none());
    }

    #[test]
    fn water_entry_replaces_the_impact_and_swimming_follows_the_wrists() {
        let mut g = Game {
            p: crate::pt(113., -364.),
            h: 2.,
            ..Game::default()
        };
        let mut tracker = Tracker::default();
        let mut hits = 0;
        for _ in 0..60 {
            g.foot_step_with_input(1. / 60., false, false, Vec2::ZERO);
            let cue = g.motion.foot_cue;
            if step(&mut g, &mut tracker, 0.24).is_some() {
                assert!(matches!(cue,Some(FootCue::Splash(k)) if k==g.motion.fx.ring().w));
                hits += 1;
            }
        }
        assert_eq!(hits, 1);
        assert!(g.motion.water >= 0.62);
        g.motion.step_speed = 1.4;
        g.velocity = Vec2::X * 1.4;
        g.motion.fx.stroke = 0.;
        tracker.reset_beats();
        for (stroke, sound) in [
            (0., false),
            (0.7, false),
            (3.2, true),
            (4., false),
            (0.1, true),
        ] {
            g.phase += PI;
            g.motion.fx.stroke = stroke;
            assert_eq!(step(&mut g, &mut tracker, 0.24).is_some(), sound);
        }
    }

    #[test]
    fn rides_map_and_crawl_cannot_leak_a_footfall() {
        let mut g = Game {
            velocity: Vec2::X * 5.,
            ..Game::default()
        };
        g.motion.grounded = true;
        g.motion.step_speed = 5.;
        let mut tracker = Tracker::default();
        for state in 0..5 {
            g.bike = state == 0;
            g.driving = state == 1;
            g.scooter = state == 2;
            g.map = state == 3;
            if state == 4 {
                g.motion.stance = Stance::Crawl;
            } else {
                g.motion.foot_cue = Some(FootCue::Land(5.9));
            }
            for _ in 0..2 {
                g.phase += PI;
                assert!(step(&mut g, &mut tracker, 0.24).is_none());
            }
            assert!(g.motion.foot_cue.is_none());
        }
        g.motion.stance = Stance::Stand;
        assert!(step(&mut g, &mut tracker, 0.24).is_none());
        g.phase += PI;
        assert!(step(&mut g, &mut tracker, 0.24).is_some());
    }

    #[test]
    fn actual_campus_floors_and_rain_cover() {
        use crate::{landmarks, life, pt};
        let scene = crate::campus::world();
        for (p, floor) in [
            (crate::START, Floor::Paving),
            (pt(82., 240.), Floor::Asphalt),
            (landmarks::track(pt(12., 15.)), Floor::Grass),
            (landmarks::track(pt(41., -15.)), Floor::Court),
            (life::FIELD + Vec2::Y * 3., Floor::Grass),
            (pt(-315., -164.), Floor::Court),
            (library::CENTER, Floor::Tile),
        ] {
            let h = crate::traversal::surface_height(p, 99.);
            assert_eq!(surface::probe(&scene, p, h, 0.).0, floor, "{p:?}");
        }
        let mut bridge = Scene::stage();
        bridge.floor(100., 0., 10., 10., 0., 0x94c876);
        bridge.floor(100., 0., 5., 5., 3., 0x788698);
        bridge.cluster();
        let p = pt(100., 0.);
        assert_eq!(surface::probe(&bridge, p, 0., 1.), (Floor::Grass, 0.));
        assert_eq!(surface::probe(&bridge, p, 3., 1.), (Floor::Asphalt, 1.));
        assert_eq!(
            surface::probe(&bridge, library::CENTER, 5.4, 1.),
            (Floor::Tile, 0.)
        );
    }

    #[test]
    fn footsteps_have_dynamics_and_all_layers_fit_in_one_clean_voice() {
        for floor in [
            Floor::Paving,
            Floor::Asphalt,
            Floor::Grass,
            Floor::Court,
            Floor::Tile,
        ] {
            for serial in 1..=12 {
                let mut v = voice::Voice {
                    floor,
                    wet: 0.,
                    depth: 0.,
                    crouch: false,
                    serial,
                };
                let walk = v.render(Action::Step(3.), 0.54);
                let run = v.render(Action::Step(7.7), 0.54);
                assert!(energy(&run) > energy(&walk));
                v.crouch = true;
                assert!(energy(&v.render(Action::Step(1.92), 0.54)) < energy(&walk) * 0.35);
                v.crouch = false;
                assert!(
                    energy(&v.render(Action::Land(12.), 0.54))
                        > energy(&v.render(Action::Land(3.), 0.54)) * 2.
                );
                v.wet = 1.;
                assert_ne!(walk, v.render(Action::Step(3.), 0.54));
                for depth in [0., 0.4] {
                    v.depth = depth;
                    for action in [
                        Action::PushOff,
                        Action::Land(25.),
                        Action::Step(8.),
                        Action::Splash(1.18),
                        Action::Stroke(1.),
                    ] {
                        let pcm = v.render(action, 0.54);
                        assert_eq!(pcm[0], 0.);
                        assert_eq!(pcm.last(), Some(&0.));
                        assert!(pcm.iter().all(|x| x.is_finite() && x.abs() < 0.8));
                    }
                }
            }
        }
    }
}
