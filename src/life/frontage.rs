//! Hall envelopes in the existing local frame. Leave the playable ground
//! floor, food counters and approach lanes in their original positions.
use super::*;

pub(super) fn roof(s: &mut Scene, i: usize, w: f32, d: f32, y: f32) {
    match i {
        12 => {
            s.floor(0., 0., w - 0.7, d - 0.7, y + 0.21, 0x665f55);
            // A narrow raised strip interrupts the dark main roof.
            s.cube(-2., y + 0.59, 0., 42., 0.82, 6.6, 0x888277);
            s.cube(-2., y + 1.03, 0., 42.4, 0.14, 5.7, 0xb1aa99);
            s.cube(-2., y + 1.16, 0., 41., 0.13, 1.18, 0xd9d5ca);
            for x in [-27., -18., -9., 13., 23.] {
                s.cube(x, y + 0.61, d * 0.5 - 2., 5.9, 0.85, 2.8, 0xded9cb);
                s.cube(x, y + 1.06, d * 0.5 - 2., 6.15, 0.11, 3., CREAM);
            }
        }
        32 => {
            s.floor(0., 0., w - 0.7, d - 0.7, y + 0.21, 0xebe4d7);
            for j in -12..=12 {
                s.cube(
                    j as f32 * 1.94,
                    y + 0.23,
                    0.,
                    0.063,
                    0.07,
                    d - 0.78,
                    0xcac4b8,
                );
            }
        }
        33 => west(s, w, d, y),
        _ => unreachable!(),
    }
}
fn west(s: &mut Scene, w: f32, d: f32, y: f32) {
    let x = -w * 0.5;
    let f = d * 0.5;
    // Light stucco above the dark shop windows, with a recessed red bay.
    s.cube(x - 0.11, 2.43, 0., 0.23, 3.96, d - 1., 0x244860);
    for j in -18..=18 {
        s.cube(x - 0.27, 2.44, j as f32 * 2.04, 0.14, 4.08, 0.12, IRON);
    }
    s.cube(x - 0.28, 3.47, 0., 0.17, 0.13, d - 1., IRON);
    s.cube(x - 0.43, 4.44, 0., 1.14, 0.22, d, 0xa56a49);
    s.cube(x - 0.14, 6.67, -11., 0.31, 4.13, 54.8, 0xe2c598);
    s.cube(x - 0.25, 6.65, -31.5, 0.43, 3.31, 10.2, 0x36637a);
    for j in 0..6 {
        s.cube(
            x - 0.51,
            6.65,
            -36.5 + j as f32 * 2.,
            0.14,
            3.38,
            0.12,
            IRON,
        );
    }
    for j in 0..11 {
        let z = -22. + 3.59 * j as f32;
        s.cube(x - 0.35, 6.79, z, 0.14, 2.62, 0.91, 0x633f30);
        s.cube(x - 0.43, 6.78, z, 0.06, 2.39, 0.69, 0x254452);
        s.cube(x - 0.47, 6.17, z, 0.04, 0.06, 0.74, IRON);
    }
    s.cube(x - 0.17, 6.73, 26.9, 0.35, 4.24, 22.4, 0x92412e);
    for j in 0..9 {
        s.cube(
            x - 0.42,
            6.55,
            17. + 2.37 * j as f32,
            0.16,
            3.95,
            0.17,
            0x773c2d,
        );
    }
    for z in [15.9, f - 0.44] {
        s.cube(x - 0.67, 6.58, z, 1.4, 12.89, 0.89, CREAM);
    }
    s.cube(x, 8.91, 0., 2.69, 0.27, d + 0.44, CREAM);
    s.cube(x + 2.23, 10.62, 0., 0.29, 3.21, d - 0.9, GLASS);
    for j in -18..=18 {
        let z = j as f32 * 2.04;
        s.cube(x + 2., 10.65, z, 0.28, 3.5, 0.19, CREAM);
        s.cube(x - 0.91, 9.53, z, 0.086, 1.12, 0.086, IRON);
    }
    for j in 0..4 {
        s.cube(
            x - 0.91,
            9.37 + j as f32 * 0.23,
            0.,
            0.072,
            0.07,
            d - 1.,
            IRON,
        );
    }
    s.cube(x, y, 0., 3.3, 0.44, d + 1., CREAM);
    for j in -7..=7 {
        s.cube(x, 12., j as f32 * 5.2, 3.2, 0.22, 0.27, CREAM);
    }
}
