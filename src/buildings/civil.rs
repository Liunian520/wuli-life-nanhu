//! Nanhu engineering centre. Roof traces and design references in docs/SURVEY.md.
use super::*;

const SHELL: u32 = 0xe7e5de;
const REVEAL: u32 = 0x858887;
const GLASS: u32 = 0x3e6174;
const BRONZE: u32 = 0xad6743;
const DARK: u32 = 0x3c4143;
const H: f32 = 23.4;

// The long walls use inset groups in a pale concrete grid, with a lower
// spandrel and a fine mullion within each bay.
fn ribbon(s: &mut Scene, span: f32, bays: i32, side: f32) {
    let pitch = (span - 1.96) / bays as f32;
    for floor in 0..6 {
        let y = 2.0 + 3.9 * floor as f32;
        s.cube(0., y, side, span - 1.96, 2.85, 0.1, GLASS);
        s.cube(0., y - 1.19, side + 0.08, span - 1.96, 0.48, 0.13, DARK);
        s.cube(0., y - 1.54, side + 0.18, span - 1.66, 0.22, 0.55, REVEAL);
    }
    for j in 0..=bays {
        let x = (j as f32 - bays as f32 * 0.5) * pitch;
        s.cube(x, H * 0.5, side + 0.15, 0.54, H - 0.65, 0.55, SHELL);
        if j < bays {
            for m in 1..=2 {
                s.cube(
                    x + pitch * m as f32 / 3.,
                    H * 0.5,
                    side + 0.055,
                    0.07,
                    H - 0.8,
                    0.09,
                    REVEAL,
                );
            }
        }
    }
}

// Facing the central lawn. The projecting screen stops above a glazed lobby.
fn west(s: &mut Scene, i: usize, b: Wing) {
    s.yaw = PI * 0.5;
    let z = b.size.x * 0.5;
    let w = b.size.y;
    s.cube(0., 11.7, z + 0.09, w - 2., 21.7, 0.24, GLASS);
    for j in 1..=6 {
        s.cube(0., j as f32 * 3.6, z + 0.24, w - 2., 0.14, 0.16, DARK);
    }
    for j in 1..(w as i32 / 2) {
        s.cube(
            -w * 0.5 + j as f32 * 2.,
            11.7,
            z + 0.23,
            0.095,
            21.7,
            0.18,
            DARK,
        );
    }
    for y in [4.85, 22.45] {
        s.cube(0., y, z + 0.78, w - 0.7, 1.15, 2.04, SHELL);
    }
    if i == 16 {
        s.cube(-w * 0.5 + 1., 13.57, z + 0.82, 1.14, 17.8, 2.08, SHELL);
        // Two depths break the vertical screen into stepped bands.
        for j in 0..30 {
            let x = -w * 0.5 + 1.9 + j as f32 * 0.54;
            for row in 0..5 {
                let depth = if (j + row * 2) % 9 < 4 { 1.17 } else { 0.76 };
                s.cube(
                    x,
                    7.06 + 3.29 * row as f32,
                    z + depth,
                    0.27,
                    3.31,
                    0.53,
                    BRONZE,
                );
            }
        }
        for k in 0..3 {
            for j in 0..5 {
                s.cube(
                    -12.3 + j as f32 * 1.34,
                    0.89 + k as f32 * 1.29,
                    z + 0.33,
                    1.02,
                    1.,
                    0.21,
                    SHELL,
                );
            }
        }
    } else {
        for j in 0..(w as i32) {
            s.cube(
                -w * 0.5 + 0.6 + j as f32,
                21.05,
                z + 1.,
                0.27,
                1.83,
                0.7,
                BRONZE,
            );
        }
        // Deep inclined border on the courtyard wing.
        if i == 17 {
            for x in [-10., 8.] {
                s.rod(
                    vec3(x + 3., 5.35, z + 0.86),
                    vec3(x - 1., 21.8, z + 0.86),
                    0.74,
                    0.74,
                    REVEAL,
                    4,
                );
            }
        }
    }
    s.yaw = 0.;
}

fn hall(s: &mut Scene, long: bool, w: f32, d: f32, h: f32) {
    let (span, run, offset) = if long {
        (w - 10., d - 1.9, 3.3)
    } else {
        (w - 13., d - 21., 0.)
    };
    s.cube(offset, h + 0.42, 0., span, 0.79, run, 0xf4f3e7);
    s.cube(offset, h + 0.87, 0., 0.37, 0.16, run, 0xbcbcb6);
    let panels: &[f32] = if long {
        &[-42., -34., -17., -8., 1., 10., 27., 36., 44.]
    } else {
        &[-12., -4., 4., 12.]
    };
    for &z in panels {
        for sign in [-1., 1.] {
            s.floor(
                offset + sign * span * 0.246,
                z,
                span * 0.405,
                1.45,
                h + 0.84,
                0xb5b9b7,
            );
        }
    }
    for sign in [-1., 1.] {
        let x = sign * (w * 0.5 + 0.08);
        let n = if long { 15 } else { 8 };
        for j in 0..n {
            let t = (j as f32 + 0.5) / n as f32 - 0.5;
            s.cube(x, h - 3.37, t * d, 0.22, 2.64, d / n as f32 - 0.81, GLASS);
            s.cube(x, h - 3.37, t * d, 0.32, 2.64, 0.12, DARK);
        }
        s.cube(x, h - 0.81, 0., 0.31, 0.23, d, REVEAL);
        for j in -2..=2 {
            for k in -1..=1 {
                s.cube(
                    7.35 * j as f32 + 1.46 * k as f32,
                    h - 3.33,
                    sign * (d * 0.5 + 0.09),
                    1.17,
                    2.66,
                    0.2,
                    GLASS,
                );
            }
        }
    }
}

pub(super) fn build(s: &mut Scene, i: usize, b: Wing) {
    let (w, d) = (b.size.x, b.size.y);
    let workshop = matches!(i, 21 | 22);
    let h = if workshop {
        if i == 21 { 16.6 } else { 14.9 }
    } else {
        H
    };
    s.oriented_wall(b.center, 0., w, d);
    s.cube(0., h * 0.5, 0., w, h, d, SHELL);
    let solids = s.solids.take();
    s.floor(0., 0., w - 0.66, d - 0.64, h + 0.026, 0xaba9a0);
    for sign in [-1., 1.] {
        s.cube(0., h + 0.5, sign * (d * 0.5 - 0.12), w, 1., 0.24, SHELL);
        s.cube(
            sign * (w * 0.5 - 0.12),
            h + 0.5,
            0.,
            0.24,
            1.,
            d - 0.48,
            SHELL,
        );
    }
    if workshop {
        hall(s, i == 21, w, d, h);
    } else {
        if matches!(i, 16..=18 | 32) {
            for side in [0., PI] {
                s.yaw = side;
                ribbon(s, w, (w / 5.).round() as i32, d * 0.5 + 0.08);
            }
            s.yaw = 0.;
        }
        if matches!(i, 16..=19) {
            west(s, i, b);
        }
        if i == 18 {
            // South elevation: recessed ground glazing and a deep lintel
            // beneath the light upper screen. Leave the upper slit exposed.
            for y in [9.2, 22.95] {
                s.cube(-13., y, d * 0.5 + 1.08, 54., 0.8, 2.45, SHELL);
            }
            for x in [-39.5, -17., 14.] {
                s.cube(x, 16., d * 0.5 + 1.14, 0.88, 14., 2.26, SHELL);
            }
            for (x, y, width, height) in [(-28., 16., 22., 12.8), (-1.6, 14., 30., 8.8)] {
                s.cube(x, y, d * 0.5 + 1.15, width, height, 0.36, 0xc9cdca);
                for j in 0..(width * 3.) as i32 {
                    s.cube(
                        x - width * 0.5 + 0.19 + j as f32 / 3.,
                        y,
                        d * 0.5 + 1.39,
                        0.127,
                        height,
                        0.11,
                        SHELL,
                    );
                }
            }
        }
        if matches!(i, 17 | 18) {
            s.floor(0., 0., w - 9., d * 0.46, h + 0.06, 0x7d9252);
            for side in [-1., 1.] {
                s.cube(0., h + 2.35, side * (d * 0.5 - 1.), w, 0.42, 0.38, SHELL);
                for j in -5..=5 {
                    s.cube(
                        j as f32 * 7.95,
                        h + 1.23,
                        side * (d * 0.5 - 1.),
                        0.38,
                        2.46,
                        0.38,
                        SHELL,
                    );
                }
                for j in 0..4 {
                    s.cube(
                        side * (w * 0.5 - 0.68 - j as f32 * 2.3),
                        h + 2.35,
                        0.,
                        0.32,
                        0.43,
                        d - 2.,
                        SHELL,
                    );
                }
            }
        }
    }
    s.solids = solids;
}

pub(super) fn approaches(s: &mut Scene) {
    // Phase II's upper gallery spans the west return, leaving daylight below.
    s.cube(110., 13.82, 201., 15.2, 17.7, 6.3, GLASS);
    for j in 0..=5 {
        s.cube(110., 5. + 3.56 * j as f32, 201., 15.64, 0.38, 6.6, SHELL);
    }
    for id in zhiyuan::LABS.into_iter().chain([zhiyuan::CIVIL_SOUTH]) {
        let p = PLACES[id];
        let front = p.center + p.along().perp() * (p.depth * 0.5);
        s.origin = xyz(front, 0.);
        s.yaw = p.angle;
        s.floor(0., 3.6, 12., 7.2, 0.032, 0xd5d7cc);
        let w = if id == zhiyuan::LABS[0] { 10. } else { 7.2 };
        s.cube(0., 2.06, 0.34, w, 4.12, 0.22, GLASS);
        for j in -2..=2 {
            s.cube(w * j as f32 * 0.25, 2.06, 0.48, 0.095, 4.12, 0.16, REVEAL);
        }
        s.cube(0., 4.14, 0.73, w + 0.63, 0.19, 1.66, SHELL);
        s.yaw = 0.;
        s.origin = Vec3::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_phase_alley_and_second_phase_court_are_distinct() {
        let s = world();
        for p in [pt(110., 151.), pt(142., 193.), pt(110., 201.)] {
            assert!(clear(&s.walls, p, 1.2), "{p:?}");
            assert!(
                !s.contact_candidates(p)
                    .any(|v| v.overlaps(p, 0.4, 0.12, 1.85)),
                "{p:?}"
            );
        }
        let under = pt(110., 201.);
        assert!(
            s.contact_candidates(under)
                .any(|v| v.overlaps(under, 0.4, 5.1, 6.))
        );
        for id in zhiyuan::LABS.into_iter().chain([zhiyuan::CIVIL_SOUTH]) {
            let p = PLACES[id];
            assert!(!clear(&s.walls, p.center, 0.15));
            assert!(clear(&s.walls, p.approach(), 1.2));
        }
    }
}
