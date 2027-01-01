//! Original non-musical feedback for successful ordinary campus activities.
//! Reads existing completion state; no activity, reward or route logic.
use super::{RATE, roaming_foley};
use crate::{Game, PlayMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cue {
    Photo,
    Leaf,
    Meal,
    Parcel,
    Stamp,
}

impl Cue {
    fn count(self) -> usize {
        // All are already supported by the dedicated roaming PCM bridge.
        match self {
            Self::Photo => 2400,
            Self::Leaf => 2880,
            Self::Meal => 3600,
            Self::Parcel => 6000,
            Self::Stamp => 3000,
        }
    }
}

#[derive(Clone, Copy)]
struct Snapshot {
    mode: PlayMode,
    time: f32,
    photo: u32,
    leaves: u8,
    dishes: u8,
    parcels: u8,
    stamps: u32,
}

impl Snapshot {
    fn from_game(g: &Game) -> Self {
        let (photo, leaves) = g.journal.observation_foley_state();
        Self {
            mode: g.mode,
            time: g.time,
            photo,
            leaves,
            dishes: g.journal.dishes,
            parcels: g.deliveries.delivered,
            stamps: g.stamps,
        }
    }
}

#[derive(Default)]
pub(super) struct Tracker {
    prev: Option<Snapshot>,
}

impl Tracker {
    pub(super) fn observe(&mut self, g: &Game, audible: bool) -> Option<Cue> {
        self.step(
            roaming_foley::roaming(g).then(|| Snapshot::from_game(g)),
            audible && !g.map,
        )
    }

    fn step(&mut self, state: Option<Snapshot>, audible: bool) -> Option<Cue> {
        let old = std::mem::replace(&mut self.prev, state)?;
        let now = state?;
        // Read the new baseline even while muted or paused. A round/time
        // reset or a long stall is never an audible completion edge.
        if !audible
            || now.mode != old.mode
            || !now.time.is_finite()
            || !old.time.is_finite()
            || now.time < old.time
            || now.time - old.time > 0.35
        {
            return None;
        }
        // At most one cue. All state is consumed, even if several completions
        // appear in the same update; there is no delayed playback queue.
        if now.photo == old.photo.wrapping_add(1) {
            Some(Cue::Photo)
        } else if now.leaves & !old.leaves != 0 {
            Some(Cue::Leaf)
        } else if now.dishes & !old.dishes != 0 {
            Some(Cue::Meal)
        } else if now.parcels & !old.parcels != 0 {
            Some(Cue::Parcel)
        } else if now.stamps & !old.stamps != 0 {
            Some(Cue::Stamp)
        } else {
            None
        }
    }
}

fn pulse(u: f32, center: f32, half: f32) -> f32 {
    (1. - (u - center).abs() / half).max(0.).powi(2)
}

fn build_template(cue: Cue) -> Vec<f32> {
    let count = cue.count();
    let mut seed: u32 = match cue {
        Cue::Photo => 0x14f2_13a7,
        Cue::Leaf => 0x32b9_44c1,
        Cue::Meal => 0x993b_1d81,
        Cue::Parcel => 0x2468_b0df,
        Cue::Stamp => 0x7529_e80b,
    };
    let mut low = 0_f32;
    let mut slower = 0_f32;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = (seed >> 8) as f32 / 8_388_608. - 1.;
        low += (noise - low) * 0.15;
        slower += (low - slower) * 0.035;
        let t = i as f32 / RATE as f32;
        let u = i as f32 / (count - 1) as f32;
        let hi = noise - low;
        let signal = match cue {
            // Mechanical shutter leaf and return latch.
            Cue::Photo => {
                hi * (0.11 * pulse(u, 0.16, 0.10) + 0.078 * pulse(u, 0.56, 0.13))
                    + low * 0.035 * pulse(u, 0.20, 0.19)
            }
            // Brief field-note rustle, distinct from the ambient wind bed.
            Cue::Leaf => {
                hi * (0.055 * pulse(u, 0.27, 0.24) + 0.039 * pulse(u, 0.68, 0.21))
                    + (low - slower) * 0.047 * pulse(u, 0.46, 0.42)
            }
            // A ceramic utensil touch, one inharmonic decaying impact (not a tune).
            Cue::Meal => {
                let ring = (std::f32::consts::TAU * 1763. * t).sin()
                    + 0.42 * (std::f32::consts::TAU * 2819. * t).sin();
                ring * 0.04 * (-t * 34.).exp() + hi * 0.045 * pulse(u, 0.09, 0.09)
            }
            // Cardboard friction and soft placement contact.
            Cue::Parcel => {
                (low - slower) * 0.066 * pulse(u, 0.34, 0.32)
                    + hi * 0.026 * pulse(u, 0.35, 0.30)
                    + slower * 0.18 * pulse(u, 0.71, 0.14)
            }
            // Rubber stamp press followed by a short paper release.
            Cue::Stamp => {
                low * 0.105 * pulse(u, 0.22, 0.16)
                    + hi * (0.04 * pulse(u, 0.18, 0.10) + 0.028 * pulse(u, 0.68, 0.17))
            }
        };
        let edge = (u * 16.).min((1. - u) * 16.).clamp(0., 1.);
        out.push(signal.clamp(-0.11, 0.11) * edge);
    }
    out
}

// Five original fixed waveforms, initialized only when actually used.
// Retain the pre-gain prefix (never the user's volume or activity state).
fn template(cue: Cue) -> &'static [f32] {
    static CACHE: [std::sync::OnceLock<Vec<f32>>; 5] = [const { std::sync::OnceLock::new() }; 5];
    CACHE[cue as usize].get_or_init(|| build_template(cue))
}

pub(super) fn samples(cue: Cue, gain: f32) -> Vec<f32> {
    let gain = if gain.is_finite() {
        gain.clamp(0., 0.36)
    } else {
        0.
    };
    template(cue).iter().map(|&value| value * gain).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_samples(cue: Cue, gain: f32) -> Vec<f32> {
        let count = cue.count();
        let mut seed: u32 = match cue {
            Cue::Photo => 0x14f2_13a7,
            Cue::Leaf => 0x32b9_44c1,
            Cue::Meal => 0x993b_1d81,
            Cue::Parcel => 0x2468_b0df,
            Cue::Stamp => 0x7529_e80b,
        };
        let gain = if gain.is_finite() {
            gain.clamp(0., 0.36)
        } else {
            0.
        };
        let mut low = 0_f32;
        let mut slower = 0_f32;
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed >> 8) as f32 / 8_388_608. - 1.;
            low += (noise - low) * 0.15;
            slower += (low - slower) * 0.035;
            let t = i as f32 / RATE as f32;
            let u = i as f32 / (count - 1) as f32;
            let hi = noise - low;
            let signal = match cue {
                // Mechanical shutter leaf and return latch.
                Cue::Photo => {
                    hi * (0.11 * pulse(u, 0.16, 0.10) + 0.078 * pulse(u, 0.56, 0.13))
                        + low * 0.035 * pulse(u, 0.20, 0.19)
                }
                // Brief field-note rustle, distinct from the ambient wind bed.
                Cue::Leaf => {
                    hi * (0.055 * pulse(u, 0.27, 0.24) + 0.039 * pulse(u, 0.68, 0.21))
                        + (low - slower) * 0.047 * pulse(u, 0.46, 0.42)
                }
                // A ceramic utensil touch, one inharmonic decaying impact (not a tune).
                Cue::Meal => {
                    let ring = (std::f32::consts::TAU * 1763. * t).sin()
                        + 0.42 * (std::f32::consts::TAU * 2819. * t).sin();
                    ring * 0.04 * (-t * 34.).exp() + hi * 0.045 * pulse(u, 0.09, 0.09)
                }
                // Cardboard friction and soft placement contact.
                Cue::Parcel => {
                    (low - slower) * 0.066 * pulse(u, 0.34, 0.32)
                        + hi * 0.026 * pulse(u, 0.35, 0.30)
                        + slower * 0.18 * pulse(u, 0.71, 0.14)
                }
                // Rubber stamp press followed by a short paper release.
                Cue::Stamp => {
                    low * 0.105 * pulse(u, 0.22, 0.16)
                        + hi * (0.04 * pulse(u, 0.18, 0.10) + 0.028 * pulse(u, 0.68, 0.17))
                }
            };
            let edge = (u * 16.).min((1. - u) * 16.).clamp(0., 1.);
            out.push(signal.clamp(-0.11, 0.11) * edge * gain);
        }
        out
    }

    #[test]
    fn five_life_templates_reuse_exact_pcm_without_storing_gain() {
        let mut count = 0;
        for cue in [Cue::Photo, Cue::Leaf, Cue::Meal, Cue::Parcel, Cue::Stamp] {
            let a = template(cue);
            assert!(std::ptr::eq(a, template(cue)));
            count += a.len();
            for gain in [
                -1.,
                -0.,
                0.,
                0.001,
                0.12,
                0.36,
                0.54,
                2.,
                f32::INFINITY,
                f32::NAN,
            ] {
                let expected = old_samples(cue, gain);
                let actual = samples(cue, gain);
                assert_eq!(expected.len(), actual.len());
                assert!(
                    actual
                        .iter()
                        .zip(&expected)
                        .all(|(a, b)| a.to_bits() == b.to_bits())
                );
            }
        }
        assert_eq!(count * std::mem::size_of::<f32>(), 71_520);
    }

    fn initial() -> Snapshot {
        Snapshot {
            mode: PlayMode::Sightseeing,
            time: 5.,
            photo: 0,
            leaves: 0,
            dishes: 0,
            parcels: 0,
            stamps: 0,
        }
    }
    fn advance(s: Snapshot) -> Snapshot {
        Snapshot {
            time: s.time + 0.016,
            ..s
        }
    }

    fn one_change(change: impl FnOnce(&mut Snapshot), cue: Cue) {
        let first = initial();
        let mut tracker = Tracker::default();
        assert_eq!(tracker.step(Some(first), true), None);
        let mut after = advance(first);
        change(&mut after);
        assert_eq!(tracker.step(Some(after), true), Some(cue));
        assert_eq!(tracker.step(Some(advance(after)), true), None);
        let a = samples(cue, 0.36);
        assert_eq!(a.len(), cue.count());
        assert_eq!((a[0], a[a.len() - 1]), (0., 0.));
        assert!(a.iter().all(|x| x.is_finite() && x.abs() <= 0.039601));
        assert!(a.iter().any(|x| x.abs() > 0.001));
        assert_eq!(a, samples(cue, 0.36));
        assert!(samples(cue, 0.).iter().all(|x| *x == 0.));
    }
    #[test]
    fn photo_success_only() {
        one_change(|s| s.photo = 1, Cue::Photo);
    }
    #[test]
    fn first_field_observation_only() {
        one_change(|s| s.leaves = 1, Cue::Leaf);
    }
    #[test]
    fn first_signature_meal_only() {
        one_change(|s| s.dishes = 2, Cue::Meal);
    }
    #[test]
    fn delivered_parcel_only() {
        one_change(|s| s.parcels = 1, Cue::Parcel);
    }
    #[test]
    fn new_shop_stamp_only() {
        one_change(|s| s.stamps = 8, Cue::Stamp);
    }
    #[test]
    fn consumes_silent_edges_and_resets_without_queue() {
        let mut t = Tracker::default();
        let first = initial();
        t.step(Some(first), true);
        let silent = Snapshot {
            photo: 1,
            leaves: 1,
            time: 5.016,
            ..first
        };
        assert_eq!(t.step(Some(silent), false), None);
        assert_eq!(t.step(Some(advance(silent)), true), None);
        let reset = Snapshot {
            time: 0.,
            ..initial()
        };
        assert_eq!(t.step(Some(reset), true), None);
        t.step(None, false);
        assert_eq!(t.step(Some(silent), true), None);
        let both = Snapshot {
            time: 5.032,
            photo: 2,
            parcels: 1,
            ..silent
        };
        assert_eq!(t.step(Some(both), true), Some(Cue::Photo));
        assert_eq!(t.step(Some(advance(both)), true), None);
        let different = Snapshot {
            mode: PlayMode::Daily,
            time: 5.1,
            stamps: 2,
            ..both
        };
        assert_eq!(t.step(Some(different), true), None);
        let stall = Snapshot {
            time: 10.,
            dishes: 2,
            ..different
        };
        assert_eq!(t.step(Some(stall), true), None);
    }
}
