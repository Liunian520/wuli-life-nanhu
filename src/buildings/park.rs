//! Facing Dachuang Road. Dimensions follow the existing mapped footprints.
//! See the university's 大创园 panorama for colour, screen and glazing rhythm.
use super::*;

pub(super) fn datum(i: usize) -> f32 {
    match i {
        8..=11 | 15 | 30 | 33 | 35 | 36 => campus::terraces::LOWER,
        12..=14 | 27..=29 | 31 => campus::terraces::UPPER,
        _ => 0.,
    }
}

pub(super) fn facade(s: &mut Scene, i: usize, b: Wing) {
    let h = 3.6 * b.floors as f32;
    let x = -b.size.x * 0.5;
    let z = b.size.y * 0.5;
    // The two long white bands on the Lixin west wing are interrupted by
    // ribbon windows. There is a break for the doors below.
    if i == 11 {
        for side in [-1., 1.] {
            let depth = z - 0.8;
            for j in 0..8 {
                let y = 5.94 + j as f32 * 1.51;
                let d = depth - 0.87 * (j % 3) as f32;
                let m = side * (z - depth * 0.5 - 0.1);
                s.cube(
                    x - 1.34,
                    y,
                    m,
                    0.29,
                    0.56,
                    d,
                    if j % 3 == 0 { 0xa6b2b8 } else { 0xd7dad6 },
                );
                s.cube(x - 1.51, y + 0.285, m, 0.28, 0.085, d, 0xe2e4df);
            }
        }
        s.cube(
            x - 1.05,
            h + 0.08,
            0.,
            1.72,
            0.77,
            b.size.y + 0.34,
            0xb7c3c6,
        );
    }
    // The three west-facing ends have deep reveals, metal frames and
    // tilted red-brown fins. Align each blade with the window behind it.
    if matches!(i, 12 | 14 | 27) {
        let low = 5.90;
        let high = h + 0.42;
        let span = high - low;
        let mid = 0.5 * (high + low);
        s.cube(x - 0.79, mid, 0., 0.3, span, b.size.y, 0x24394a);
        for side in [-1., 1.] {
            s.cube(
                x - 1.04,
                mid,
                side * (z - 0.14),
                1.69,
                span + 0.38,
                0.43,
                0x5a6368,
            );
            s.cube(
                x - 1.04,
                mid + side * span * 0.5,
                0.,
                1.73,
                0.4,
                b.size.y + 0.25,
                0x919999,
            );
        }
        let cols = (b.size.y / 1.45).round() as i32;
        let pitch = (b.size.y - 0.97) / cols as f32;
        let rows = if i == 27 { 3 } else { 6 };
        let step = (span - 1.11) / rows as f32;
        for k in 0..=rows {
            let y = low + 0.22 + k as f32 * step;
            s.cube(x - 1.08, y, 0., 0.34, 0.094, b.size.y - 0.64, 0x97a1a6);
            if k == rows {
                break;
            }
            for j in 0..cols {
                let z0 = (j as f32 - cols as f32 * 0.5) * pitch;
                let z1 = z0 + pitch * 0.63;
                let a = vec3(x - 1.05, y, z0);
                let d = vec3(x - 1.64, y, z1);
                let up = Vec3::Y * (step - 0.058);
                s.face(
                    [a, d, d + up, a + up],
                    c([0x87412c, 0xa7593b, 0x864a37][((j + k) % 3) as usize]),
                );
                s.cube(x - 1.64, y + step * 0.5, z1, 0.06, step, 0.081, 0xd0885d);
            }
        }
    }
    if i == 15 {
        // Pale stone with staggered slots on the long face of Lide.
        for side in [-1., 1.] {
            s.cube(
                0.,
                h * 0.5 + 1.94,
                side * (z + 1.02),
                b.size.x + 0.18,
                h - 2.95,
                0.45,
                0xe1dfd4,
            );
            for j in 0..6 {
                for k in 0..9 {
                    if (j + 3 * k) % 5 == 1 {
                        continue;
                    }
                    let length = [1.8, 2.9, 4.4, 4.86][((j + 2 * k) % 4) as usize];
                    s.cube(
                        -21.36 + k as f32 * 5.05 + (j % 2) as f32 * 1.08,
                        4.54 + 1.62 * j as f32,
                        side * (z + 1.271),
                        length,
                        0.53,
                        0.08,
                        0x385569,
                    );
                }
            }
        }
    }
}
