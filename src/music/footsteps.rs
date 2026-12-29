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

pub(super) fn step(g: &Game, previous: &mut Option<f32>, gain: f32) -> Option<Vec<f32>> {
    let m = &g.motion;
    if g.mode != PlayMode::Invasion
        || !g.raid.extracting()
        || g.raid.dropping()
        || g.raid.finished()
        || g.map
        || g.bike
        || gain <= 0.
        || !m.grounded
        || m.climbing()
        || m.water > 0.3
        || m.stance == Stance::Crawl
    {
        *previous = None;
        return None;
    }

    // Each foot reaches mid-stance at a multiple of PI. The sole touches
    // down 0.52–0.86 radians earlier in models::gait. Keep the offset
    // fixed so braking cannot move a contact back across the threshold.
    let contact = ((g.phase + 0.7) / PI).floor();
    let last = previous.replace(contact)?;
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
    Some(super::recording(bytes, 1., level))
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
            let mut last = None;
            assert!(step(&g, &mut last, 0.24).is_none());
            let mut hits = 0;
            for _ in 0..hz * 2 {
                g.velocity = Vec2::X * 4.;
                g.foot_step_with_input(1. / hz as f32, false, false, Vec2::X);
                hits += usize::from(step(&g, &mut last, 0.24).is_some());
                assert!(step(&g, &mut last, 0.24).is_none());
            }
            // 8 metres at 4 m/s, with a step length of 1.132 metres.
            assert_eq!(hits, 7, "{hz} Hz");
        }
    }

    #[test]
    fn no_replay_after_jump_pause_map_or_a_stationary_push() {
        let mut g = Game::default();
        g.start_extraction();
        let mut last = None;
        g.motion.grounded = true;
        g.velocity = Vec2::X * 5.;
        g.motion.step_speed = 5.;
        assert!(step(&g, &mut last, 0.3).is_none());
        g.phase += PI;
        assert!(step(&g, &mut last, 0.3).is_some());
        for (grounded, map, gain) in [(false, false, 0.3), (true, false, 0.), (true, true, 0.3)] {
            g.motion.grounded = grounded;
            g.map = map;
            g.phase += PI;
            assert!(step(&g, &mut last, gain).is_none());
            g.motion.grounded = true;
            g.map = false;
            assert!(step(&g, &mut last, 0.3).is_none());
        }
        g.velocity = Vec2::ZERO;
        g.phase += PI;
        assert!(step(&g, &mut last, 0.3).is_none());
        g.velocity = Vec2::X * 5.;
        assert!(step(&g, &mut last, 0.3).is_none());
    }

    #[test]
    fn solo_contacts_change_at_the_door_and_remain_quiet() {
        let mut g = Game::default();
        let mut last = None;
        g.deploy_defense(0);
        g.motion.grounded = true;
        g.motion.step_speed = 6.;
        g.velocity = Vec2::X * 6.;
        assert!(step(&g, &mut last, 0.54).is_none());
        assert!(last.is_none());
        g.step_insertion(0., &crate::Scene::stage(), true);
        assert!(step(&g, &mut last, 0.54).is_none());
        for (position, samples) in [(g.p, &CONCRETE), (library::CENTER, &TILE)] {
            g.p = position;
            for n in 1..=4 {
                g.phase += PI;
                let pcm = step(&g, &mut last, 0.54).unwrap();
                assert!(pcm.len().abs_diff(samples[n % 4].len() / 2) <= 1);
                assert_eq!(pcm.first(), Some(&0.));
                assert_eq!(pcm.last(), Some(&0.));
                let peak = pcm.iter().fold(0_f32, |a, b| a.max(b.abs()));
                assert!((0.1..0.22).contains(&peak));
                assert!(samples[n % 4] != samples[(n + 1) % 4]);
            }
        }
        g.leave_extraction();
        g.phase += PI;
        assert!(step(&g, &mut last, 0.54).is_none());
        assert!(last.is_none());
    }
}
