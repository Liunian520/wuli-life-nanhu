//! Each catalogue entry has a playback pitch, body and decay. A different
//! take supplies the leading transient on each successive round.
use super::{RATE, TAU, foley, sniper};
use crate::armory::GUNS;

const BODY: [f32; GUNS.len()] = [
    175., 162., 151., 186., 149., 196., 167., 208., 103., 87., 183., 211., 159., 173., 126., 197.,
    143., 69., 86., 78., 63., 108., 123., 97., 131., 119., 151., 114., 141., 106., 0., 0., 85.,
    101., 0.,
];

fn ms(n: usize) -> usize {
    RATE as usize * n / 1000
}

fn noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed as f32 / 2147483648. - 1.
}

fn finish(mut dry: Vec<f32>, gain: f32, indoors: bool, level: f32, send: f32) -> Vec<f32> {
    let end = dry.len() - 1;
    for (i, v) in dry.iter_mut().enumerate() {
        *v *= (i as f32 / 7.).min(1.) * ((end - i) as f32 / ms(9) as f32).min(1.);
    }
    // Match the atrium's early reflections. Only the low-passed dry
    // signal feeds the taps, so automatic bursts never accumulate feedback.
    let taps = if indoors {
        [(13, 0.32), (22, -0.22), (37, 0.19), (66, -0.14), (94, 0.09)]
    } else {
        [(59, 0.21), (98, -0.11), (156, 0.064), (0, 0.), (0, 0.)]
    };
    let mut out = vec![0.; dry.len() + if indoors { ms(94) } else { ms(156) }];
    let mut reflected = 0.;
    for (i, x) in dry.into_iter().enumerate() {
        out[i] += x;
        reflected += (x - reflected) * 0.46;
        for (delay, weight) in taps {
            out[i + ms(delay)] += reflected * send * weight;
        }
    }
    let peak = out.iter().fold(0.001_f32, |m, x| m.max(x.abs()));
    let gain = gain.clamp(0., 0.54);
    let scale = level * (1.5 * gain / (0.27 + gain)) / peak;
    for x in &mut out {
        *x *= scale;
    }
    out
}

fn discharge(seed: &mut u32) -> Vec<f32> {
    // Intermittent arcs break up a short descending electronic chirp.
    (0..ms(210))
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let arc = (t * 86.).fract();
            let pulse = (-arc * 7.).exp();
            let chirp = (TAU * t * (3450. - 6600. * t)).sin();
            let buzz = (TAU * 172. * t).sin();
            ((0.17 + 0.83 * pulse) * (noise(seed) * 1.12 + 0.54 * chirp) + 0.18 * buzz)
                * (-t * 12.).exp()
        })
        .collect()
}

pub(super) fn shot(id: usize, gain: f32, indoors: bool, variant: u16) -> Vec<f32> {
    if matches!(id, 30 | 31) {
        let heavy = sniper::shot(gain, indoors, variant);
        if id == 31 {
            return heavy;
        }
        // A lighter bolt action uses the same recordings with a modest
        // pitch lift. The handling and re-chambering cues stay independent.
        return (0..(heavy.len() - 1) * 8 / 9)
            .map(|i| {
                let p = i * 9;
                let j = p / 8;
                0.87 * (heavy[j] + (heavy[j + 1] - heavy[j]) * (p % 8) as f32 / 8.)
            })
            .collect();
    }
    let mut seed = 0xe708dc0bu32 ^ (id as u32 * 9199) ^ (variant as u32 * 179);
    if id == 34 {
        return finish(discharge(&mut seed), gain, indoors, 0.304, 0.24);
    }
    let muted = matches!(id, 2 | 13 | 25);
    // Window (ms), speed, second layer, mix ceiling and ambience send.
    let (length, rate, weight, peak, send) = match id {
        2 | 13 | 25 => (192, 1.12, 0.13, 0.175, 0.25),
        0..=7 => (283, 1.2, 0.23, 0.322, 0.61),
        8 | 9 => (470, 0.93, 0.74, 0.413, 0.87),
        10..=16 => (207, 1.24, 0.28, 0.278, 0.49),
        17..=20 => (665, 0.99, 0.57, 0.465, 0.73),
        21 | 22 => (267, 0.89, 0.39, 0.32, 0.72),
        23..=29 => (312, 0.98, 0.47, 0.35, 0.8),
        32 | 33 => (452, 0.89, 0.72, 0.423, 0.84),
        _ => unreachable!("catalogue gun"),
    };
    let speed = rate * (0.90 + BODY[id] * 0.0008 + noise(&mut seed) * 0.016);
    let mut dry = vec![0.; ms(length)];
    let rifle = foley::rifle(variant);
    let (lead, support) = match id {
        17..=20 => (foley::SCATTER, rifle),
        8 | 9 | 32 | 33 => (foley::HEAVY, rifle),
        _ => (rifle, foley::SCATTER),
    };
    foley::mix(&mut dry, lead, speed, 1.);
    foley::mix(&mut dry[ms(3)..], support, speed * 0.91, weight);
    let mut low = 0.;
    let mut decay = 1.;
    let fade = (-2.1 / ms(length) as f32).exp();
    for v in &mut dry {
        low += (*v - low) * if muted { 0.12 } else { 0.28 };
        let shaped = if muted {
            0.053 * *v + low
        } else {
            *v + 0.34 * low
        };
        *v = shaped * decay;
        decay *= fade;
    }
    finish(dry, gain, indoors, peak, send)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(pcm: &[f32]) -> f32 {
        pcm.iter().fold(0_f32, |m, x| m.max(x.abs()))
    }

    #[test]
    fn catalogue_has_distinct_bounded_cues_and_respects_mute() {
        let mut sounds = Vec::new();
        for id in 0..GUNS.len() {
            let pcm = shot(id, 0.54, false, 17);
            assert!(pcm.iter().all(|s| s.is_finite()));
            assert!((0.15..0.535).contains(&peak(&pcm)));
            assert_eq!(pcm[0], 0.);
            assert!(pcm.last().unwrap().abs() < 0.001);
            assert!(sounds.iter().all(|prev| prev != &pcm));
            assert_ne!(pcm, shot(id, 0.54, true, 17));
            assert_ne!(pcm, shot(id, 0.54, false, 18));
            assert_eq!(peak(&shot(id, 0., false, 17)), 0.);
            sounds.push(pcm);
        }
        assert_eq!(sounds[31], sniper::shot(0.54, false, 17));
        assert!(sounds[30].len() < sounds[31].len());
        for (quiet, regular) in [(2, 1), (13, 12), (25, 24)] {
            assert!(peak(&sounds[quiet]) < peak(&sounds[regular]) * 0.7);
        }
    }

    #[test]
    fn automatic_bursts_leave_headroom_for_music_and_feedback() {
        for (id, gun) in GUNS.iter().enumerate().filter(|(_, g)| g.interval < 0.3) {
            let spacing = (gun.interval * RATE as f32).round() as usize;
            for indoors in [false, true] {
                let mut mixed = vec![0.; RATE as usize * 4];
                for number in 0..8 {
                    let pcm = shot(id, 0.54, indoors, number);
                    for (y, x) in mixed[number as usize * spacing..].iter_mut().zip(pcm) {
                        *y += x;
                    }
                }
                assert!(peak(&mixed) < 0.61, "{} peak {}", gun.name, peak(&mixed));
            }
        }
    }
}
