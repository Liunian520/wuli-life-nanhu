//! The hooked knives revolve around the index (not the wrist). Motion is in
//! the camera's wrist frame, with an independent angle for the ring joint.
use super::{flourish::Motion, *};
use std::f32::consts::TAU;

pub(super) fn timing(kind: u8) -> (f32, f32) {
    if kind == 7 {
        (0.76, 2.78)
    } else {
        (0.84, 2.56)
    }
}

pub(super) fn cues(kind: u8, draw: bool) -> &'static [(f32, u8)] {
    match (kind, draw) {
        (7, true) => &[(0.19, 10), (0.79, 11)],
        (_, true) => &[(0.16, 12), (0.80, 11)],
        (7, false) => &[
            (0.11, 10),
            (0.304, 10),
            (0.491, 11),
            (0.666, 10),
            (0.88, 11),
        ],
        _ => &[
            (0.112, 12),
            (0.392, 11),
            (0.518, 10),
            (0.680, 10),
            (0.89, 11),
        ],
    }
}

// A short acceleration and coast make consecutive turns readable at 30 fps.
fn roll(t: f32, from: f32, to: f32) -> f32 {
    let u = ((t - from) / (to - from)).clamp(0., 1.);
    let a = 0.22;
    let edge = u.min(1. - u);
    let distance = if edge < a {
        0.5 * edge * edge / a
    } else {
        edge - 0.5 * a
    };
    let d = distance / (1. - a);
    if u < 0.5 { d } else { 1. - d }
}

pub(super) fn motion(kind: u8, flip: f32, inspect: f32) -> Motion {
    if flip <= 0. && inspect <= 0. {
        return Motion::default();
    }
    let draw = flip > 0.;
    let t = 1. - if draw { flip } else { inspect };
    let ease = |a: f32, b: f32| {
        let x = ((t - a) / (b - a)).clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    let beat = |a, b, c| ease(a, b) - ease(b, c);
    let claw = kind == 7;
    let dir = if claw { 1. } else { -1. };
    let (turn, release, show, drift, brake) = if draw {
        (
            dir * roll(t, 0.12, 0.795),
            ease(0., 0.21) - ease(0.709, 0.84),
            ease(0., 0.255) - ease(0.674, 1.),
            beat(0.03, 0.49, 0.92),
            beat(0.736, 0.837, 1.),
        )
    } else if claw {
        (
            2. * roll(t, 0.075, 0.486) - roll(t, 0.62, 0.881),
            ease(0.012, 0.099) - ease(0.447, 0.512) + ease(0.565, 0.654) - ease(0.837, 0.917),
            ease(0., 0.124) - ease(0.849, 1.),
            beat(0., 0.32, 0.554) - 0.37 * beat(0.585, 0.735, 0.925),
            beat(0.448, 0.51, 0.597) + beat(0.857, 0.906, 1.),
        )
    } else {
        (
            -roll(t, 0.077, 0.389) + 2. * roll(t, 0.479, 0.891),
            ease(0.018, 0.118) - ease(0.347, 0.417) + ease(0.423, 0.505) - ease(0.847, 0.924),
            ease(0., 0.142) - ease(0.844, 1.),
            beat(0.005, 0.255, 0.426) + 0.7 * beat(0.45, 0.67, 0.91),
            beat(0.35, 0.407, 0.485) + beat(0.863, 0.917, 1.),
        )
    };
    let turn = turn * TAU;
    let (s, c) = turn.sin_cos();
    let lift = if draw { 1. - ease(0., 0.19) } else { 0. };
    let extra = if claw { 0. } else { 0.06 };
    let bank = -0.05 * show + 0.19 * drift + 0.21 * dir * brake - 0.83 * lift;
    // Settle the wrist as the point rises. Leave room under the compass
    // even on the longer talon, without moving the camera.
    let counter = release * (0.053 * (turn + bank).sin() - 0.019);
    Motion {
        shift: vec3(
            -0.127 * show - 0.049 * drift + 0.016 * s,
            0.101 * show + 0.013 * drift - 0.026 * brake - 0.19 * lift + 0.013 * (1. - c) + counter,
            -(0.022 + extra) * show - 0.069 * release + 0.005 * brake,
        ),
        bank,
        pitch: -0.065 * release + 0.25 * brake,
        yaw: -0.10 * release - 0.32 * dir * brake + 0.13 * s,
        release,
        turn,
        ..Default::default()
    }
}
