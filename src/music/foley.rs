//! Trimmed mono field recordings. See docs/NANHU_FOLEY.md for provenance.
//! Bytes are embedded for both native and web builds; no file I/O on a shot.
const RIFLES: [&[u8]; 3] = [
    include_bytes!("../../assets/foley/rifle-a.pcm"),
    include_bytes!("../../assets/foley/rifle-b.pcm"),
    include_bytes!("../../assets/foley/rifle-c.pcm"),
];
pub(super) const HEAVY: &[u8] = include_bytes!("../../assets/foley/heavy.pcm");
pub(super) const SCATTER: &[u8] = include_bytes!("../../assets/foley/scatter.pcm");
pub(super) const BRASS: &[u8] = include_bytes!("../../assets/foley/brass.pcm");
pub(super) const TINK: &[u8] = include_bytes!("../../assets/foley/tink.pcm");
pub(super) const SLAP: &[u8] = include_bytes!("../../assets/foley/slap.pcm");
pub(super) const THUMP: &[u8] = include_bytes!("../../assets/foley/thump.pcm");
pub(super) const RUBBLE: &[u8] = include_bytes!("../../assets/foley/rubble.pcm");

pub(super) fn rifle(variant: u16) -> &'static [u8] {
    RIFLES[variant as usize % RIFLES.len()]
}

// Linear sample-rate conversion with little-endian reads. The output mix
// uses 24 kHz everywhere. A short ramp prevents clicks after trimming.
pub(super) fn recording(bytes: &[u8], rate: f32, gain: f32) -> Vec<f32> {
    let (pcm, tail) = bytes.as_chunks::<2>();
    debug_assert!(tail.is_empty() && pcm.len() > 1 && (0.25..=4.).contains(&rate));
    let len = (pcm.len() as f32 / rate).round() as usize;
    let mut out = vec![0.; len];
    if gain > 0. {
        mix(&mut out, bytes, rate, gain);
    }
    out
}
pub(super) fn mix(out: &mut [f32], bytes: &[u8], rate: f32, gain: f32) {
    let frames = bytes.as_chunks::<2>().0;
    let len = out.len().min((frames.len() as f32 / rate).round() as usize);
    for (i, sample) in out.iter_mut().take(len).enumerate() {
        let at = (i as f32 * rate).min((frames.len() - 1) as f32);
        let j = at as usize;
        let a = i16::from_le_bytes(frames[j]) as f32;
        let b = i16::from_le_bytes(frames[(j + 1).min(frames.len() - 1)]) as f32;
        let ramp = (i as f32 / 6.).min(1.) * ((len - 1 - i) as f32 / 96.).min(1.);
        *sample += (a + (b - a) * (at - j as f32)) * (gain / 32768.) * ramp;
    }
}

pub(super) fn impact(surface: super::invasion::ImpactSound, gain: f32) -> Vec<f32> {
    use super::invasion::ImpactSound::*;
    let gain = gain.clamp(0., 0.54);
    match surface {
        Dirt => recording(THUMP, 0.91, 0.29 * gain),
        Masonry => recording(RUBBLE, 1.14, 0.43 * gain),
        Target => recording(SLAP, 0.87, 0.38 * gain),
        Blast => recording(SCATTER, 0.73, 0.78 * gain),
    }
}

// Keep a kill audible over a burst without an electronic bell on every hit.
pub(super) fn hit(killed: bool, gain: f32) -> Vec<f32> {
    let mut pcm = vec![0.; if killed { 5280 } else { 1680 }];
    mix(&mut pcm, THUMP, 1.38, 0.37 * gain);
    mix(&mut pcm, SLAP, 1.15, 0.25 * gain);
    if killed {
        mix(&mut pcm[1040..], BRASS, 1.14, 0.33 * gain);
    }
    pcm
}

#[test]
fn field_clips_do_not_click_or_leak_when_muted() {
    for src in [
        HEAVY,
        SCATTER,
        BRASS,
        TINK,
        SLAP,
        THUMP,
        RUBBLE,
        rifle(0),
        rifle(1),
        rifle(2),
    ] {
        for rate in [0.75, 1., 1.29] {
            let samples = recording(src, rate, 0.48);
            assert_eq!(samples.first(), Some(&0.));
            assert_eq!(samples.last(), Some(&0.));
            assert!(samples.iter().any(|s| s.abs() > 0.16));
            assert!(samples.iter().all(|s| s.abs() <= 0.48));
            assert!(recording(src, rate, 0.).iter().all(|&s| s == 0.));
        }
    }
}
