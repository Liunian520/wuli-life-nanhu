//! Original, non-musical paper fold foley, synthesized without samples or I/O.
use super::RATE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fold {
    Open,
    Close,
}

#[derive(Default)]
pub(super) struct Tracker(Option<bool>);

impl Tracker {
    /// Remember suppressed edges so resuming or unmuting never replays one.
    pub(super) fn observe(&mut self, open: bool, roaming: bool, audible: bool) -> Option<Fold> {
        if !roaming {
            self.0 = None;
            return None;
        }
        let old = self.0.replace(open)?;
        if old == open || !audible {
            return None;
        }
        Some(if open { Fold::Open } else { Fold::Close })
    }
}

pub(super) fn samples(fold: Fold, gain: f32) -> Vec<f32> {
    // Two broadband noise bursts mimic a page opening and snapping back.
    // No tonal component or pre-existing recording is present. A smooth
    // outer envelope takes the endpoints exactly to zero on both targets.
    let (ms, mut seed, phase, ratio) = match fold {
        Fold::Open => (140, 0x6da2_f537_u32, 0.58, 0.68),
        Fold::Close => (100, 0x974c_ab31_u32, 0.30, 0.86),
    };
    let count = RATE as usize * ms / 1000;
    let gain = gain.clamp(0., 0.54) * 0.40;
    let mut slow = 0.;
    let mut fast = 0.;
    (0..count)
        .map(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let white = seed as i32 as f32 / i32::MAX as f32;
            slow += (white - slow) * 0.12;
            fast += (white - fast) * 0.63;
            let t = i as f32 / (count - 1) as f32;
            let triangular = |center: f32, width: f32| (1. - (t - center).abs() / width).max(0.);
            let rustle = triangular(0.12, 0.18).powi(2) + ratio * triangular(phase, 0.25).powi(2);
            let ramp = (t * 30.).min(1.) * ((1. - t) * 12.).min(1.);
            ((fast - slow) * 0.78 + (white - fast) * 0.22) * gain * rustle * ramp
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_edges_only_sound_once_during_normal_roaming() {
        let mut tracker = Tracker::default();
        assert_eq!(tracker.observe(false, true, true), None);
        assert_eq!(tracker.observe(true, true, true), Some(Fold::Open));
        assert_eq!(tracker.observe(true, true, true), None);
        assert_eq!(tracker.observe(false, true, true), Some(Fold::Close));
        assert_eq!(tracker.observe(true, true, false), None);
        assert_eq!(tracker.observe(true, true, true), None);
        assert_eq!(tracker.observe(false, false, true), None);
        assert_eq!(tracker.observe(true, true, true), None);
    }

    #[test]
    fn paper_noise_is_short_distinct_bounded_and_silent_at_zero_gain() {
        for fold in [Fold::Open, Fold::Close] {
            let pcm = samples(fold, 0.54);
            assert!(pcm.len() <= RATE as usize * 15 / 100);
            assert_eq!(pcm[0], 0.);
            assert_eq!(pcm[pcm.len() - 1], 0.);
            assert!(pcm.iter().all(|x| x.is_finite() && x.abs() <= 0.22));
            assert!(pcm.iter().any(|x| x.abs() > 0.015));
            assert!(samples(fold, 0.).iter().all(|x| *x == 0.));
            assert_eq!(pcm, samples(fold, 0.54));
        }
        assert!(samples(Fold::Open, 0.54).len() > samples(Fold::Close, 0.54).len());
    }
}
