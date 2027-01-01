//! Recorded boot contacts for solo sorties. See docs/FOOTSTEPS.md.
use crate::{Game, PlayMode, library, traversal::Stance};
use std::f32::consts::PI;

const CONCRETE: [&[u8]; 4] = [
    include_bytes!("../../assets/foley/step-concrete-1.pcm"),
    include_bytes!("../../assets/foley/step-concrete-2.pcm"),
    include_bytes!("../../assets/foley/step-concrete-3.pcm"),
    include_bytes!("../../assets/foley/step-concrete-4.pcm"),
];
const TILE: [&[u8]; 4] = [
    include_bytes!("../../assets/foley/step-tile-1.pcm"),
    include_bytes!("../../assets/foley/step-tile-2.pcm"),
    include_bytes!("../../assets/foley/step-tile-3.pcm"),
    include_bytes!("../../assets/foley/step-tile-4.pcm"),
];

#[derive(Default)]
pub(super) struct Tracker {
    mode: Option<PlayMode>,
    contact: Option<f32>,
    landing: f32,
}

pub(super) fn should_open(g: &Game, paused: bool) -> bool {
    if paused
        || g.map
        || g.bike
        || g.scooter
        || g.driving
        || !g.motion.grounded
        || g.motion.water > 0.3
        || g.motion.climbing()
        || g.motion.stance == Stance::Crawl
        || (g.motion.step_speed < 0.3 && g.motion.landing_intensity() <= 0.12)
    {
        return false;
    }
    g.mode != PlayMode::Invasion || (!g.raid.dropping() && !g.raid.finished())
}

pub(super) fn step(g: &Game, tracker: &mut Tracker, gain: f32) -> Option<Vec<f32>> {
    let m = &g.motion;
    if tracker.mode != Some(g.mode) {
        tracker.mode = Some(g.mode);
        tracker.contact = None;
        tracker.landing = 0.;
    }
    let landing = m.landing_intensity();
    let landed = landing > tracker.landing + 0.06 && landing > 0.12;
    tracker.landing = landing;
    if g.mode == PlayMode::Invasion && (g.raid.dropping() || g.raid.finished())
        || g.map
        || g.bike
        || g.scooter
        || g.driving
        || gain <= 0.
        || m.climbing()
        || m.water > 0.3
        || m.stance == Stance::Crawl
    {
        tracker.contact = None;
        return None;
    }

    if landed {
        tracker.contact = None;
        let level = gain.min(0.54) * landing.min(1.) * 0.62;
        let indoors = library::inside(g.p - library::CENTER);
        return Some(landing_sound(level, indoors));
    }
    if !m.grounded {
        tracker.contact = None;
        return None;
    }

    // Each foot reaches mid-stance at a multiple of PI. The sole touches
    // down 0.52–0.86 radians earlier in models::gait. Keep the offset
    // fixed so braking cannot move a contact back across the threshold.
    let contact = ((g.phase + 0.7) / PI).floor();
    let last = tracker.contact.replace(contact)?;
    // The phase already measures actual travel after collisions. Ignore
    // pushes from recoil while standing and never replay skipped beats.
    let speed = m.step_speed.min(g.velocity.length());
    if contact <= last || speed < 0.3 {
        return None;
    }
    let clips = if library::inside(g.p - library::CENTER) {
        &TILE
    } else {
        &CONCRETE
    };
    let bytes = clips[contact as usize % clips.len()];
    let weight = if m.stance == Stance::Squat { 0.44 } else { 1. };
    let level = gain.min(0.54) * weight * (0.20 + 0.034 * speed.min(8.));
    // Small, deterministic timing and pitch changes keep repeated contacts
    // from sounding like a four-sample loop while preserving the recordings.
    let rate = 0.97 + (contact as i32).rem_euclid(5) as f32 * 0.015;
    Some(super::recording(bytes, rate, level))
}

fn landing_sound(gain: f32, indoors: bool) -> Vec<f32> {
    const RATE: usize = 24_000;
    let len = RATE * 115 / 1000;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let env = (1. - t / 0.115).max(0.).powf(2.2);
        // A brighter tile transient and softer outdoor contact, both
        // original synthesis under the same bounded body envelope.
        let body_hz = if indoors { 91. } else { 72. };
        let knock_hz = if indoors { 205. } else { 148. };
        let body = (2. * PI * body_hz * t).sin() * 0.65;
        let knock = (2. * PI * knock_hz * t).sin() * (1. - t / 0.035).max(0.).powf(2.);
        out.push(if i + 1 == len {
            0.
        } else {
            (body + knock) * env * gain
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Vec2;

    #[test]
    fn footsteps_follow_ground_travel_independently_of_frame_rate() {
        for hz in [30, 60, 144] {
            let mut g = Game::default();
            g.start_extraction();
            g.motion.grounded = true;
            let mut tracker = Tracker::default();
            assert!(step(&g, &mut tracker, 0.24).is_none());
            let mut hits = 0;
            for _ in 0..hz * 2 {
                g.velocity = Vec2::X * 4.;
                g.foot_step_with_input(1. / hz as f32, false, false, Vec2::X);
                hits += usize::from(step(&g, &mut tracker, 0.24).is_some());
                assert!(step(&g, &mut tracker, 0.24).is_none());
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
        assert!(step(&g, &mut tracker, 0.3).is_none());
        g.phase += PI;
        assert!(step(&g, &mut tracker, 0.3).is_some());
        for (grounded, map, gain) in [(false, false, 0.3), (true, false, 0.), (true, true, 0.3)] {
            g.motion.grounded = grounded;
            g.map = map;
            g.phase += PI;
            assert!(step(&g, &mut tracker, gain).is_none());
            g.motion.grounded = true;
            g.map = false;
            assert!(step(&g, &mut tracker, 0.3).is_none());
        }
        g.velocity = Vec2::ZERO;
        g.phase += PI;
        assert!(step(&g, &mut tracker, 0.3).is_none());
        g.velocity = Vec2::X * 5.;
        assert!(step(&g, &mut tracker, 0.3).is_none());
    }

    #[test]
    fn solo_contacts_change_at_the_door_and_remain_quiet() {
        let mut g = Game::default();
        let mut tracker = Tracker::default();
        g.deploy_defense(0);
        g.motion.grounded = true;
        g.motion.step_speed = 6.;
        g.velocity = Vec2::X * 6.;
        assert!(step(&g, &mut tracker, 0.54).is_none());
        assert!(tracker.contact.is_none());
        g.step_insertion(0., &crate::Scene::stage(), true);
        assert!(step(&g, &mut tracker, 0.54).is_none());
        for (position, samples) in [(g.p, &CONCRETE), (library::CENTER, &TILE)] {
            g.p = position;
            for n in 1..=4 {
                g.phase += PI;
                let pcm = step(&g, &mut tracker, 0.54).unwrap();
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
        assert!(step(&g, &mut tracker, 0.54).is_none());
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
            assert!(step(&g, &mut tracker, 0.3).is_none());
            g.phase += PI;
            let pcm = step(&g, &mut tracker, 0.3).expect("ground travel should have a contact");
            assert!(pcm.iter().any(|sample| sample.abs() > 0.03));
            assert!(should_open(&g, false));
            assert!(!should_open(&g, true));
        }
    }

    #[test]
    fn crawling_never_opens_the_footstep_device() {
        let mut g = Game::default();
        g.motion.grounded = true;
        g.motion.step_speed = 1.;
        g.velocity = Vec2::X;
        g.motion.stance = Stance::Crawl;
        assert!(!should_open(&g, false));
        let mut tracker = Tracker::default();
        assert!(step(&g, &mut tracker, 0.3).is_none());
        g.motion.stance = Stance::Stand;
        assert!(should_open(&g, false));
    }
    #[test]
    fn landing_cue_is_short_bounded_and_click_free() {
        assert_ne!(landing_sound(0.3, false), landing_sound(0.3, true));
        for indoors in [false, true] {
            let cue = landing_sound(0.3, indoors);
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
            assert!(
                landing_sound(0., indoors)
                    .iter()
                    .all(|&sample| sample == 0.)
            );
        }
    }
}
