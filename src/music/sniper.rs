//! Solo sniper cues. All timings are in the same mono PCM clock as the
//! campus effects. The bolt events are triggered by the weapon animation.
use super::{RATE, TAU, foley, invasion, recording};

fn ms(n: usize) -> usize {
    RATE as usize * n / 1000
}

// Leave headroom for the soundtrack (0.30) and simultaneous cues. Scale
// the entire waveform together so the sharp attack never hard-clips.
fn level(mut pcm: Vec<f32>, gain: f32, ceiling: f32) -> Vec<f32> {
    let fade = ms(6);
    let end = pcm.len() - 1;
    for (i, x) in pcm.iter_mut().enumerate() {
        *x *= (i as f32 / 9.).min(1.) * ((end - i) as f32 / fade as f32).min(1.);
    }
    let peak = pcm.iter().fold(0.001_f32, |p, x| p.max(x.abs()));
    let gain = gain.clamp(0., 0.54);
    let scale = ceiling * (1.5 * gain / (0.27 + gain)) / peak;
    for x in &mut pcm {
        *x *= scale;
    }
    pcm
}

// A pressure front followed by a brief, falling burst of air. Keeping it
// within the first 36 ms separates the crack from the courtyard reflections.
fn crack(t: f32, hiss: f32) -> f32 {
    let u = (t - 0.008) / 0.028;
    if !(0. ..1.).contains(&u) {
        return 0.;
    }
    let v = (u * 20.).min(1.);
    let front = (1. - 2. * v) * (v * 6.).min(1.) * ((1. - v) * 6.).min(1.);
    let sweep = (TAU * 0.028 * u * (3750. - 1190. * u)).sin();
    0.67 * front + (0.68 * hiss + 0.23 * sweep) * v * (1. - u).powi(2)
}

// A recorded heavy report, with a short rifle transient and a long outdoor
// reflection. The brass in the original take is split off for the bolt.
pub(super) fn shot(gain: f32, indoors: bool, variant: u16) -> Vec<f32> {
    let pitch = 1. + ((variant % 5) as f32 - 2.) * 0.009;
    let mut dry = vec![0.; ms(424)];
    foley::mix(&mut dry, foley::HEAVY, 0.94 * pitch, 1.);
    foley::mix(&mut dry, foley::rifle(variant), 1.06 * pitch, 1.21);
    foley::mix(&mut dry[ms(8)..], foley::SCATTER, 0.90 * pitch, 0.76);
    let mut low = 0.;
    for (i, v) in dry.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let tail = ((t - 0.036) * 15.).clamp(0., 1.);
        low += (*v - low) * (0.5 - tail * 0.36);
        let air = *v - low;
        *v = (1.37 * low + (1.14 - 0.93 * tail) * air + 0.63 * crack(t, air))
            * (1. - 0.78 * ((t - 0.17) * 8.).clamp(0., 1.));
    }
    let mut pcm = vec![0.; ms(if indoors { 875 } else { 790 })];
    pcm[..dry.len()].copy_from_slice(&dry);
    // Early, dense stone reflections in the atrium. Outdoors the first
    // distinct return is later, with a pair of widely spaced echoes.
    let taps: &[(usize, f32)] = if indoors {
        &[
            (13, 0.32),
            (22, -0.25),
            (37, 0.21),
            (47, 0.17),
            (66, -0.18),
            (94, 0.11),
            (131, -0.09),
        ]
    } else {
        &[
            (59, 0.31),
            (98, -0.20),
            (156, 0.165),
            (239, -0.097),
            (332, 0.052),
        ]
    };
    let mut reflected = 0.;
    for (i, &v) in dry.iter().enumerate() {
        reflected += (v - reflected) * if indoors { 0.65 } else { 0.31 };
        for &(delay, amplitude) in taps {
            pcm[i + ms(delay)] += reflected * amplitude;
        }
    }
    // Independent, damped delay lines turn the discrete taps into a diffuse
    // tail without generating extra hits or feeding the next shot.
    for delay in [733, 971, 1153, 1459] {
        let mut line = vec![0.; delay];
        let mut h = 0.;
        for (i, y) in pcm.iter_mut().enumerate() {
            let a = &mut line[i % delay];
            h += (*a - h) * 0.41;
            *a = dry.get(i).copied().unwrap_or(0.) - h * if indoors { 0.73 } else { 0.61 };
            *y += h * if indoors { 0.157 } else { 0.075 };
        }
    }
    for x in &mut pcm {
        *x /= 1. + 0.62 * x.abs();
    }
    level(pcm, gain, 0.534)
}

pub(super) fn surface(surface: invasion::ImpactSound, gain: f32) -> Vec<f32> {
    level(foley::impact(surface, 0.25), gain, 0.12)
}

pub(super) fn confirmation(killed: bool, gain: f32) -> Vec<f32> {
    let pcm = foley::hit(killed, 0.48);
    level(pcm, gain, 0.16)
}

pub(super) fn bolt(closing: bool, gain: f32) -> Vec<f32> {
    // The extractor and closing stroke are timed by the existing bolt
    // animation. The ground contact follows independently of the latch.
    let mut pcm = if closing {
        recording(include_bytes!("../../assets/foley/bolt-close.pcm"), 1., 1.)
    } else {
        recording(include_bytes!("../../assets/foley/bolt-open.pcm"), 1., 1.)
    };
    if closing {
        pcm.resize(ms(608), 0.);
        foley::mix(&mut pcm[ms(306)..], foley::TINK, 0.96, 0.31);
    }
    level(pcm, gain, if closing { 0.158 } else { 0.163 })
}

pub(super) fn handling(event: u8, gain: f32) -> Vec<f32> {
    let (bytes, ceiling): (&[u8], _) = match event {
        1 => (include_bytes!("../../assets/foley/bolt-draw.pcm"), 0.054),
        2 => (include_bytes!("../../assets/foley/bolt-mag-out.pcm"), 0.074),
        3 => (include_bytes!("../../assets/foley/bolt-mag-in.pcm"), 0.087),
        _ => return Vec::new(),
    };
    level(recording(bytes, 1., 1.), gain, ceiling)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(pcm: &[f32]) -> f32 {
        pcm.iter().fold(0.0_f32, |p, x| p.max(x.abs()))
    }

    #[test]
    fn sniper_edge_gives_way_to_a_lower_body_before_the_bolt() {
        let energy = |x: &[f32]| {
            let slope = x.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>();
            let power = x.iter().map(|s| s * s).sum::<f32>();
            (slope / power, power / x.len() as f32)
        };
        for variant in [0, 1, 7, 19, 255, u16::MAX] {
            for inside in [true, false] {
                let pcm = shot(0.54, inside, variant);
                let edge = energy(&pcm[..ms(28)]);
                let body = energy(&pcm[ms(75)..ms(155)]);
                let tail = energy(&pcm[ms(270)..ms(330)]);
                assert!(edge.0 > body.0 * 1.8);
                assert!(body.1 > tail.1 * 2. && body.1 > 0.002);
                assert!(peak(&pcm) < 0.535 && pcm.iter().all(|x| x.is_finite()));
            }
        }
    }

    #[test]
    fn sniper_attack_air_crack_and_reflections_end_before_the_next_shot() {
        let pcm = shot(0.54, false, 2);
        assert!(peak(&pcm[..ms(8)]) > 0.2);
        assert_eq!(crack(0.006, 1.), 0.);
        assert!(crack(0.0084, 0.).abs() > 0.1);
        assert_eq!(crack(0.037, 1.), 0.);
        assert!(peak(&pcm[ms(217)..ms(260)]) > 0.005);
        let room = shot(0.54, true, 2);
        assert_ne!(pcm, room);
        assert_ne!(pcm, shot(0.54, false, 1));
        assert!(peak(&pcm[ms(160)..ms(260)]) > 0.038);
        for x in [pcm, room] {
            assert!(x.len() < ms(900));
            assert!(peak(&x[ms(680)..]) < 0.023);
            assert!(peak(&x) <= 0.535);
        }
    }

    #[test]
    fn sniper_bolt_and_hit_patterns_are_distinct() {
        let hit = confirmation(false, 0.54);
        let kill = confirmation(true, 0.54);
        assert!(hit.len() < ms(81) && peak(&kill[ms(81)..]) > 0.05);
        let open = bolt(false, 0.54);
        let close = bolt(true, 0.54);
        assert!(peak(&open[..ms(22)]) > peak(&open[ms(32)..ms(72)]));
        assert!(peak(&close[..ms(22)]) < peak(&close[ms(80)..]));
        assert!(open.len() < ms(440) && close.len() < ms(650) && peak(&close[ms(384)..]) > 0.009);
    }

    #[test]
    fn sniper_overlap_leaves_room_for_music_at_maximum_volume() {
        use invasion::ImpactSound::{Dirt, Masonry};
        let sounds = |gain| {
            [
                shot(gain, false, 2),
                confirmation(false, gain),
                confirmation(true, gain),
                surface(Dirt, gain),
                surface(Masonry, gain),
                bolt(false, gain),
                bolt(true, gain),
            ]
        };
        let full = sounds(0.54);
        for ((loud, soft), muted) in full.iter().zip(sounds(0.24)).zip(sounds(0.)) {
            assert_eq!(loud[0], 0.);
            assert_eq!(loud.last(), Some(&0.));
            assert!(loud.iter().all(|x| x.is_finite()));
            assert!(peak(loud) > peak(&soft) && peak(&soft) > 0.);
            assert_eq!(peak(&muted), 0.);
        }
        // Validate the actual offsets rather than summing independent
        // peaks that occur hundreds of milliseconds apart.
        for room in [true, false] {
            for dt in [0, 12, 91, 162, 281, 590, 742] {
                let mut mix = vec![0.; ms(2200)];
                let bang = shot(0.54, room, 1);
                for base in [0, 900] {
                    for (at, cue) in [(0, &bang), (dt, &full[2]), (280, &full[5]), (535, &full[6])]
                    {
                        for (a, b) in mix[ms(base + at)..].iter_mut().zip(cue) {
                            *a += *b;
                        }
                    }
                }
                assert!(peak(&mix) + 0.30 < 1.);
            }
        }
        for action in 1..=3 {
            assert_eq!(peak(&handling(action, 0.)), 0.);
            assert!(peak(&handling(action, 0.54)) < 0.09);
        }
    }
}
