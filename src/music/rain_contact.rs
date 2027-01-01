//! Original quiet rain-film foley for existing ordinary walking/landing edges.
//! No new movement state, route, collision, or shared footstep changes.
use super::RATE;
use crate::PlayMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cue {
    Step,
    Landing,
}

impl Cue {
    fn count(self) -> usize {
        match self {
            Self::Step => RATE as usize * 80 / 1000,
            Self::Landing => RATE as usize * 110 / 1000,
        }
    }
}

fn contact_kind(count: usize) -> Option<Cue> {
    // Existing 115ms synthesized landing; five fixed playback rates of
    // the existing 5040/6480-frame concrete/tile contacts. Unknown sizes
    // fail closed; no timing or movement is generated here.
    match count {
        2760 => Some(Cue::Landing),
        5196 | 5117 | 5040 | 4966 | 4893 | 6680 | 6579 | 6480 | 6384 | 6291 => Some(Cue::Step),
        _ => None,
    }
}

pub(super) fn select(
    mode: PlayMode,
    audible: bool,
    rain: bool,
    indoors: bool,
    water: f32,
    contact: usize,
) -> Option<Cue> {
    if !matches!(mode, PlayMode::Sightseeing | PlayMode::Daily)
        || !audible
        || !rain
        || indoors
        || !(0. ..=0.04).contains(&water)
    {
        return None;
    }
    contact_kind(contact)
}

fn template(cue: Cue) -> &'static [f32] {
    static CACHE: [std::sync::OnceLock<Vec<f32>>; 2] = [const { std::sync::OnceLock::new() }; 2];
    CACHE[cue as usize].get_or_init(|| {
        let count = cue.count();
        let mut state = match cue {
            Cue::Step => 0x6f5c_d38a_u32,
            Cue::Landing => 0x23a9_b4f1_u32,
        };
        let (mut low, mut smear) = (0., 0.);
        (0..count)
            .map(|i| {
                let u = i as f32 / (count - 1) as f32;
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (state >> 8) as f32 / 8_388_608. - 1.;
                low += (noise - low) * 0.19;
                smear += (low - smear) * 0.052;
                let impulse =
                    |center: f32, width: f32| (1. - (u - center).abs() / width).max(0.).powi(2);
                let contact = match cue {
                    Cue::Step => {
                        (noise - low) * 0.022 * impulse(0.19, 0.19)
                            + (low - smear) * 0.031 * impulse(0.38, 0.38)
                    }
                    Cue::Landing => {
                        (noise - low) * 0.034 * impulse(0.15, 0.15)
                            + (low - smear) * 0.045 * impulse(0.33, 0.33)
                    }
                };
                if i == 0 || i + 1 == count {
                    0.
                } else {
                    contact * ((u * 20.).min(1.) * ((1. - u) * 12.).min(1.))
                }
            })
            .collect()
    })
}

pub(super) fn samples(cue: Cue, gain: f32) -> Vec<f32> {
    let gain = if gain.is_finite() {
        gain.clamp(0., 0.36)
    } else {
        0.
    };
    template(cue).iter().map(|&v| v * gain).collect()
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn prune(slot: &mut Option<rodio::Sink>) {
    if slot.as_ref().is_some_and(rodio::Sink::empty) {
        *slot = None;
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn available(slot: &mut Option<rodio::Sink>) -> bool {
    prune(slot);
    slot.is_none()
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn stop(slot: &mut Option<rodio::Sink>) {
    if let Some(sink) = slot.take() {
        sink.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_existing_ordinary_rain_contacts_admit_new_foley() {
        for mode in [PlayMode::Sightseeing, PlayMode::Daily] {
            assert_eq!(
                select(mode, true, true, false, 0., 2760),
                Some(Cue::Landing)
            );
            assert_eq!(select(mode, true, true, false, 0., 5040), Some(Cue::Step));
            assert_eq!(select(mode, false, true, false, 0., 5040), None);
            assert_eq!(select(mode, true, false, false, 0., 5040), None);
            assert_eq!(select(mode, true, true, true, 0., 5040), None);
            assert_eq!(select(mode, true, true, false, 0.05, 5040), None);
            assert_eq!(select(mode, true, true, false, f32::NAN, 5040), None);
            assert_eq!(select(mode, true, true, false, 0., 9999), None);
        }
        assert_eq!(
            select(PlayMode::Invasion, true, true, false, 0., 5040),
            None
        );
    }

    #[test]
    fn actual_contact_asset_lengths_do_not_alias_landing() {
        let files = &[
            include_bytes!("../../assets/foley/step-concrete-1.pcm").len(),
            include_bytes!("../../assets/foley/step-concrete-2.pcm").len(),
            include_bytes!("../../assets/foley/step-concrete-3.pcm").len(),
            include_bytes!("../../assets/foley/step-concrete-4.pcm").len(),
            include_bytes!("../../assets/foley/step-tile-1.pcm").len(),
            include_bytes!("../../assets/foley/step-tile-2.pcm").len(),
            include_bytes!("../../assets/foley/step-tile-3.pcm").len(),
            include_bytes!("../../assets/foley/step-tile-4.pcm").len(),
        ];
        for &bytes in files {
            for i in 0..5 {
                let rate = 0.97 + 0.015 * i as f32;
                let count = ((bytes / 2) as f32 / rate).round() as usize;
                assert_eq!(
                    contact_kind(count),
                    Some(Cue::Step),
                    "{bytes} {rate} {count}"
                );
            }
        }
        assert_eq!(contact_kind(RATE as usize * 115 / 1000), Some(Cue::Landing));
    }

    #[test]
    fn rain_contact_fits_short_quiet_non_musical_fixed_cache() {
        for cue in [Cue::Step, Cue::Landing] {
            let a = samples(cue, 0.36);
            assert_eq!(a.len(), cue.count());
            assert_eq!((a[0], a[a.len() - 1]), (0., 0.));
            assert!(a.iter().all(|v| v.is_finite() && v.abs() <= 0.025));
            assert!(a.iter().any(|v| v.abs() > 0.001));
            assert_eq!(a, samples(cue, 0.36));
            assert!(samples(cue, 0.).iter().all(|v| *v == 0.));
            assert!(std::ptr::eq(template(cue), template(cue)));
        }
        assert_eq!(
            (template(Cue::Step).len() + template(Cue::Landing).len()) * std::mem::size_of::<f32>(),
            18_240
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn rain_only_slot_never_evicts_or_stops_an_unrelated_sink() {
        let (ordinary, _ordinary_queue) = rodio::Sink::new_idle();
        ordinary.append(rodio::buffer::SamplesBuffer::new(1, RATE, vec![0.1; 32]));
        let (rain, _rain_queue) = rodio::Sink::new_idle();
        rain.append(rodio::buffer::SamplesBuffer::new(1, RATE, vec![0.1; 32]));
        let mut slot = Some(rain);
        assert!(!available(&mut slot));
        assert!(slot.is_some());
        stop(&mut slot);
        assert!(slot.is_none());
        assert!(!ordinary.empty());
        assert!(available(&mut slot));
        let (finished, _finished_queue) = rodio::Sink::new_idle();
        slot = Some(finished);
        prune(&mut slot);
        assert!(slot.is_none());
        assert!(!ordinary.empty());
    }
}
