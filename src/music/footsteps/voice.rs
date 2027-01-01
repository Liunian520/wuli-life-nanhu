//! One 24 kHz voice per contact. Layer the transients here so the browser
//! and native mixer receive the same timing and only one buffer per beat.
use super::{Action, Floor};
use crate::music::{foley::mix, recording};

macro_rules! clip {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/foley/step-", $name, ".pcm"))
    };
}

pub(super) const CONCRETE: [&[u8]; 4] = [
    clip!("concrete-1"),
    clip!("concrete-2"),
    clip!("concrete-3"),
    clip!("concrete-4"),
];
pub(super) const TILE: [&[u8]; 4] = [
    clip!("tile-1"),
    clip!("tile-2"),
    clip!("tile-3"),
    clip!("tile-4"),
];
const GRASS: [&[u8]; 4] = [
    clip!("grass-1"),
    clip!("grass-2"),
    clip!("grass-3"),
    clip!("grass-4"),
];
const SOLE: [&[u8]; 2] = [clip!("sole-1"), clip!("sole-2")];
const SCUFF: [&[u8]; 2] = [clip!("scuff-1"), clip!("scuff-2")];
const CLOTH: [&[u8]; 2] = [clip!("cloth-1"), clip!("cloth-2")];
const WATER: [&[u8]; 3] = [clip!("splash-1"), clip!("splash-2"), clip!("splash-3")];
const MS: usize = crate::music::RATE as usize / 1000;

pub(super) struct Voice {
    pub floor: Floor,
    pub wet: f32,
    pub depth: f32,
    pub crouch: bool,
    pub serial: u32,
}

// The low-frequency body comes from a real cushioned impact. Reserve the
// tail for two separately timed soles, avoiding an extra allocation on land.
pub(super) fn landing_sound(gain: f32) -> Vec<f32> {
    let mut out = Vec::with_capacity(390 * MS);
    out.resize(115 * MS, 0.);
    mix(&mut out, SOLE[0], 0.78, gain);
    damp(&mut out, 0.061);
    out
}

fn damp(out: &mut [f32], coefficient: f32) {
    let mut low = 0.;
    let end = out.len() - 1;
    for (i, x) in out.iter_mut().enumerate() {
        low += coefficient * (*x - low);
        *x = low * ((end - i) as f32 / 96.).min(1.);
    }
}

impl Voice {
    fn shoe(&self, i: usize) -> &'static [u8] {
        match self.floor {
            Floor::Tile => TILE[i],
            Floor::Grass => GRASS[i],
            Floor::Court => SOLE[i & 1],
            Floor::Asphalt | Floor::Paving => CONCRETE[i],
        }
    }

    pub(super) fn render(&self, action: Action, gain: f32) -> Vec<f32> {
        // Alternate feet, varying the take for each foot independently.
        // No gameplay RNG, time source, filesystem access or looping voices.
        let n = self.serial;
        let bits = n.wrapping_mul(0x9e37_79b9).rotate_left(11) ^ n.wrapping_mul(0x85eb_ca6b);
        let side = (n & 1) as usize;
        // Each block of four uses all four takes. Shuffle the two choices
        // per side separately so even a long sprint avoids an ABAB loop.
        let beat = n.wrapping_sub(1);
        let swaps = (beat / 4).wrapping_mul(0x9e37_79b9);
        let i = side + ((beat ^ (swaps >> (29 + side))) & 2) as usize;
        let rate = 0.971 + (bits & 255) as f32 * 0.00023;
        let delay = (24 + (bits >> 24) as usize % 23) * MS;
        let shoe = self.shoe(i);
        let mut out = match action {
            Action::Splash(k) => {
                return recording(WATER[2], rate * (1.12 - 0.24 * k), gain * (0.34 + 0.5 * k));
            }
            Action::Stroke(pace) => {
                // The hand breaks the surface, then water runs off the arm.
                let mut out = recording(WATER[2], rate * 1.13, gain * (0.06 + 0.12 * pace));
                mix(
                    &mut out[delay..],
                    WATER[side],
                    rate * 0.85,
                    gain * 0.16 * pace,
                );
                damp(&mut out, 0.31);
                return out;
            }
            Action::Step(speed) => {
                let run = ((speed - 4.) / 3.7).clamp(0., 1.);
                let weight = if self.crouch { 0.46 } else { 1. };
                let level = gain
                    * weight
                    * (0.22 + 0.032 * speed.min(8.))
                    * (0.96 + (bits >> 8 & 63) as f32 * 0.001);
                let pitch = rate + 0.014 * run;
                let mut frames = ((shoe.len() / 2) as f32 / pitch).round() as usize;
                if self.floor == Floor::Court {
                    frames = 210 * MS;
                }
                if self.depth > 0.05 {
                    frames = 290 * MS;
                }
                let mut out = vec![0.; frames];
                mix(&mut out, shoe, pitch, level);
                // Soften the heel on resilient ground. A delayed toe scuff
                // adds grit to asphalt and a little movement to short takes.
                let scuff = match self.floor {
                    Floor::Asphalt => 0.19,
                    Floor::Grass => 0.045,
                    Floor::Court => 0.12,
                    _ => 0.075,
                };
                if self.crouch || self.floor == Floor::Asphalt {
                    damp(&mut out, if self.crouch { 0.28 } else { 0.56 });
                }
                if self.floor == Floor::Court {
                    mix(&mut out[8 * MS..], CONCRETE[i], pitch * 1.05, level * 0.35);
                }
                mix(&mut out[delay..], SCUFF[side], rate * 1.12, level * scuff);
                if run > 0. {
                    mix(&mut out, CLOTH[side], rate * 1.19, level * run * 0.155);
                }
                out
            }
            Action::PushOff => {
                // Toe pressure releases quickly. Clothing follows the push
                // into the air instead of a pitched upward sweep.
                let mut out = vec![0.; 245 * MS];
                mix(&mut out[..108 * MS], shoe, rate * 1.11, gain * 0.21);
                mix(&mut out[12 * MS..], SCUFF[side], rate * 0.98, gain * 0.15);
                mix(
                    &mut out[delay..],
                    CLOTH[1 - side],
                    rate * 0.99,
                    gain * 0.265,
                );
                out
            }
            Action::Land(speed) => {
                let force = ((speed - 2.) / 11.).clamp(0., 1.);
                let level = gain * (0.31 + 0.59 * force);
                let pitch = rate * (1.02 - 0.16 * force);
                let mut out = landing_sound(level * (0.27 + 0.65 * force));
                out.resize((300 + (85. * force) as usize) * MS, 0.);
                mix(&mut out, shoe, pitch, level * 0.84);
                mix(
                    &mut out[delay..],
                    self.shoe(i ^ 1),
                    pitch * 1.035,
                    level * (0.26 + 0.23 * force),
                );
                mix(&mut out[delay * 2..], CLOTH[side], pitch, level * 0.22);
                out
            }
        };

        // A thin wet film only adds a short spray. Wading progressively
        // masks the dry transient and lets the splash tail ring out.
        if self.depth > 0.05 {
            let depth = (self.depth / 0.62).min(1.);
            for x in &mut out {
                *x *= 1. - depth;
            }
            out.resize(out.len().max(290 * MS), 0.);
            mix(
                &mut out,
                WATER[side],
                rate * 1.06,
                gain * (0.15 + 0.27 * depth),
            );
        } else if self.wet > 0. {
            let level = if self.crouch { 0.022 } else { 0.055 };
            mix(
                &mut out[..120 * MS],
                WATER[1 + side],
                rate * 1.32,
                gain * level * self.wet,
            );
        }
        out
    }
}
