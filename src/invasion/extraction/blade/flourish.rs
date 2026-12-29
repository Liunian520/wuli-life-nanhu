//! Shared clock for wrists, pivots, fingers and contact sounds.
//! Only the visible equipment moves. Hit timing lives in step_blade.
use super::*;
use std::f32::consts::{PI, TAU};
pub(super) const DRAW: f32 = 0.76;
pub(super) const SHOW: f32 = 2.94;
const DRAW_CUES: &[(f32, u8)] = &[(0.117, 7), (0.303, 6), (0.505, 8), (0.655, 3)];
const SHOW_CUES: &[(f32, u8)] = &[
    (0.137, 7),
    (0.345, 6),
    (0.553, 8),
    (0.868, 7),
    (1.17, 8),
    (1.486, 9),
    (1.695, 7),
    (1.932, 8),
    (2.226, 7),
    (2.438, 6),
    (2.603, 8),
    (2.728, 3),
];

impl Blade {
    pub(super) fn flourish(&mut self, kind: u8, dt: f32, inspect: bool) {
        let (draw, show) = timing(kind);
        if self.duration == 0. && inspect {
            self.inspect = if self.inspect > 0. { 0. } else { 1. };
        }
        let mut remaining = dt;
        if self.flip > 0. {
            let old = draw - self.flip;
            remaining = (dt - self.flip).max(0.);
            self.flip = (self.flip - dt).max(0.);
            self.contacts(kind, true, old, draw - self.flip, draw);
        }
        // Pressing inspect during the draw queues it behind the last beat.
        if self.inspect > 0. && remaining > 0. {
            let old = show * (1. - self.inspect);
            self.inspect = (self.inspect - remaining / show).max(0.);
            self.contacts(kind, false, old, show * (1. - self.inspect), show);
        }
    }

    fn contacts(&mut self, kind: u8, draw: bool, old: f32, new: f32, duration: f32) {
        // The butterfly's hinge contacts use absolute seconds. The rest follow
        // the fraction of the animation to accommodate different blade weights.
        let (keys, scale) = match kind {
            1 => (if draw { DRAW_CUES } else { SHOW_CUES }, 1.),
            7 | 14 => (claw::cues(kind, draw), duration),
            _ => (styles::cues(kind, draw), duration),
        };
        for &(mark, n) in keys {
            let at = mark * scale;
            if old < at && new >= at {
                self.sound = n;
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(in crate::invasion) struct Motion {
    pub shift: Vec3,
    pub bank: f32,
    pub pitch: f32,
    pub yaw: f32,
    pub release: f32,
    pub turn: f32,
    pub leaf: f32,
    pub handle: f32,
}
fn ease_in_out(from: f32, to: f32, t: f32) -> f32 {
    let v = ((t - from) / (to - from)).clamp(0., 1.);
    v * v * (3. - 2. * v)
}
fn arc(t: f32, from: f32, peak: f32, to: f32) -> f32 {
    ease_in_out(from, peak, t) - ease_in_out(peak, to, t)
}
pub(super) fn motion(flip: f32, inspect: f32) -> Motion {
    if flip > 0. {
        let t = (1. - flip) * DRAW;
        let lift = arc(t, 0., 0.19, 0.375);
        let second = arc(t, 0.298, 0.482, 0.689);
        let catch = arc(t, 0.60, 0.666, DRAW);
        // An opening fan, a quick rebound, then an opposed wrist flick.
        let open = 1. - ease_in_out(0.062, 0.302, t);
        let fold = arc(t, 0.314, 0.463, 0.655);
        let tip = 1. - ease_in_out(0.085, 0.292, t) + 0.72 * arc(t, 0.34, 0.484, 0.653);
        return Motion {
            shift: vec3(
                -0.106 * lift - 0.133 * second + 0.012 * catch,
                -0.16 * (1. - ease_in_out(0., 0.158, t))
                    + 0.107 * lift
                    + 0.064 * second
                    + 0.015 * catch,
                -0.058 * lift - 0.08 * second,
            ),
            bank: -0.60 * lift + 0.94 * second - 0.19 * catch,
            pitch: 0.46 * lift + 0.34 * second,
            yaw: 0.38 * lift - 0.63 * second,
            release: 0.40 * lift + 0.53 * second,
            turn: 0.,
            leaf: PI * tip,
            handle: TAU * (open + 0.78 * fold) + 0.16 * arc(t, 0.65, 0.682, 0.741),
        };
    }
    if inspect <= 0. {
        return Motion::default();
    }
    let t = (1. - inspect) * SHOW;
    let show = ease_in_out(0., 0.265, t) - ease_in_out(2.61, SHOW, t);
    let first = arc(t, 0.045, 0.19, 0.345);
    let left = arc(t, 0.24, 0.81, 1.48);
    let change = arc(t, 1.24, 1.56, 1.913);
    let back = arc(t, 1.55, 2.01, 2.48);
    let close = arc(t, 2.406, 2.554, 2.728);
    let catch = arc(t, 2.69, 2.763, SHOW);
    // Two revolutions without a stop in between. A transfer across the
    // palm changes the rotation axis for the counter-rotating third pass.
    let out = ease_in_out(0.285, 1.49, t);
    let inward = ease_in_out(1.60, 2.433, t);
    let turn = TAU * (2. * out - inward);
    let roll = arc(t, 0.24, 0.43, 0.60) + arc(t, 0.62, 0.90, 1.15) + arc(t, 1.18, 1.34, 1.5);
    let loose = (ease_in_out(0.238, 0.438, t) - ease_in_out(1.362, 1.542, t))
        + (ease_in_out(1.53, 1.76, t) - ease_in_out(2.27, 2.45, t));
    let float = (turn * 0.5).sin() * left;
    Motion {
        shift: vec3(
            -0.133 * show - 0.07 * left + 0.024 * back - 0.033 * float - 0.03 * close,
            0.083 * show + 0.045 * left + 0.049 * back - 0.026 * change
                + 0.016 * roll
                + 0.012 * catch,
            -0.091 * show - 0.067 * left - 0.074 * back + 0.033 * change,
        ),
        bank: 0.35 * show - 0.75 * first + 0.53 * change - 0.38 * back - 0.21 * float
            + 0.32 * close
            - 0.17 * catch,
        pitch: 0.41 * show + 0.075 * left + 0.193 * back - 0.064 * roll,
        yaw: -0.29 * left + 0.48 * back - 0.46 * change + 0.44 * first - 0.51 * close,
        release: (loose + 0.57 * first + 0.43 * close).min(1.),
        turn,
        leaf: PI
            * (0.65 * arc(t, 0.066, 0.193, 0.34)
                + 0.16 * roll
                + 0.042 * left
                + 0.035 * arc(t, 1.65, 1.97, 2.41)
                + 0.68 * arc(t, 2.443, 2.575, 2.73)),
        handle: TAU
            * (0.69 * first
                + 0.25 * roll
                + 0.065 * left
                + 0.062 * arc(t, 1.619, 1.894, 2.415)
                + 0.77 * close)
            + 0.14 * arc(t, 2.728, 2.771, 2.859),
    }
}
