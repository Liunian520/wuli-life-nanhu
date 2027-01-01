//! Original, non-musical paper fold foley, synthesized without samples or I/O.
use super::RATE;

#[cfg(not(target_arch = "wasm32"))]
const MAX_PAPER: usize = 4;

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn prune_paper(sinks: &mut Vec<rodio::Sink>) {
    sinks.retain(|sink| !sink.empty());
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn push_paper(sinks: &mut Vec<rodio::Sink>, sink: rodio::Sink) {
    prune_paper(sinks);
    if sinks.len() >= MAX_PAPER {
        sinks.remove(0).stop();
    }
    sinks.push(sink);
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn stop_paper(sinks: &mut Vec<rodio::Sink>) {
    for sink in sinks.drain(..) {
        sink.stop();
    }
}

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

fn build_template(fold: Fold) -> Vec<[f32; 3]> {
    // Two broadband noise bursts mimic a page opening and snapping back.
    // No tonal component or pre-existing recording is present. A smooth
    // outer envelope takes the endpoints exactly to zero on both targets.
    let (ms, mut seed, phase, ratio) = match fold {
        Fold::Open => (140, 0x6da2_f537_u32, 0.58, 0.68),
        Fold::Close => (100, 0x974c_ab31_u32, 0.30, 0.86),
    };
    let count = RATE as usize * ms / 1000;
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
            [(fast - slow) * 0.78 + (white - fast) * 0.22, rustle, ramp]
        })
        .collect()
}

// Two immutable lazily generated templates; dynamic gain stays in the
// original position in the multiplication chain to preserve exact PCM.
fn template(fold: Fold) -> &'static [[f32; 3]] {
    static CACHE: [std::sync::OnceLock<Vec<[f32; 3]>>; 2] =
        [const { std::sync::OnceLock::new() }; 2];
    let i = match fold {
        Fold::Open => 0,
        Fold::Close => 1,
    };
    CACHE[i].get_or_init(|| build_template(fold))
}

pub(super) fn samples(fold: Fold, gain: f32) -> Vec<f32> {
    let gain = gain.clamp(0., 0.54) * 0.40;
    template(fold)
        .iter()
        .map(|&[texture, rustle, ramp]| texture * gain * rustle * ramp)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_samples(fold: Fold, gain: f32) -> Vec<f32> {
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
                let triangular =
                    |center: f32, width: f32| (1. - (t - center).abs() / width).max(0.);
                let rustle =
                    triangular(0.12, 0.18).powi(2) + ratio * triangular(phase, 0.25).powi(2);
                let ramp = (t * 30.).min(1.) * ((1. - t) * 12.).min(1.);
                ((fast - slow) * 0.78 + (white - fast) * 0.22) * gain * rustle * ramp
            })
            .collect()
    }

    #[test]
    fn paper_templates_are_bounded_reused_and_bit_exact() {
        let mut count = 0;
        for fold in [Fold::Open, Fold::Close] {
            let a = template(fold);
            assert!(std::ptr::eq(a, template(fold)));
            count += a.len();
            for gain in [-1., -0., 0., 0.001, 0.12, 0.36, 0.54, 2., f32::INFINITY] {
                let expected = old_samples(fold, gain);
                let actual = samples(fold, gain);
                assert!(
                    actual
                        .iter()
                        .zip(&expected)
                        .all(|(a, b)| a.to_bits() == b.to_bits())
                );
                assert_eq!(actual.len(), expected.len());
            }
        }
        assert_eq!(count * std::mem::size_of::<[f32; 3]>(), 69_120);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn paper_sinks_are_bounded_and_do_not_stop_an_unrelated_sink() {
        let mut paper = Vec::new();
        let mut queues = Vec::new();
        for _ in 0..9 {
            let (sink, queue) = rodio::Sink::new_idle();
            sink.append(rodio::buffer::SamplesBuffer::new(1, RATE, vec![0.; 2400]));
            push_paper(&mut paper, sink);
            queues.push(queue);
            assert!(paper.len() <= MAX_PAPER);
        }
        assert_eq!(paper.len(), MAX_PAPER);
        let (other, _queue) = rodio::Sink::new_idle();
        other.append(rodio::buffer::SamplesBuffer::new(1, RATE, vec![0.; 2400]));
        stop_paper(&mut paper);
        assert!(paper.is_empty() && !other.empty());
        drop(queues);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn paper_natural_end_is_pruned_without_opening_audio_device() {
        let (sink, mut queue) = rodio::Sink::new_idle();
        sink.append(rodio::buffer::SamplesBuffer::new(1, RATE, vec![0.; 2]));
        let mut paper = Vec::new();
        push_paper(&mut paper, sink);
        for _ in 0..100 {
            let _ = queue.next();
            prune_paper(&mut paper);
            if paper.is_empty() {
                break;
            }
        }
        assert!(paper.is_empty());
    }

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
