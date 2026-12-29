//! Freestanding 圖書館 lettering at the split in the south stairs.
use super::*;

// Original simplified strokes on a 20-unit grid, with a front, back and
// shallow returns. Group collision by character, never by individual stroke.
type Glyph = &'static [&'static [(u8, u8)]];
const TU: Glyph = &[
    &[(1, 1), (19, 1), (19, 19), (1, 19), (1, 1)],
    &[(7, 4), (13, 4), (13, 7), (7, 7), (7, 4)],
    &[(4, 9), (16, 9)],
    &[(10, 7), (10, 11)],
    &[(5, 11), (15, 11), (15, 16), (5, 16), (5, 11)],
    &[(8, 13), (12, 13), (12, 14), (8, 14), (8, 13)],
];
const SHU: Glyph = &[
    &[(3, 2), (17, 2), (17, 7), (3, 7)],
    &[(1, 4), (19, 4)],
    &[(10, 0), (10, 11)],
    &[(3, 9), (17, 9)],
    &[(1, 11), (19, 11)],
    &[(3, 13), (17, 13), (17, 19), (3, 19), (3, 13)],
    &[(3, 16), (17, 16)],
];
const GUAN: Glyph = &[
    &[(0, 6), (4, 1), (8, 5)],
    &[(4, 5), (5, 7)],
    &[(2, 18), (2, 7), (8, 7), (8, 13), (2, 13)],
    &[(2, 10), (8, 10)],
    &[(1, 19), (7, 17)],
    &[(6, 15), (9, 19)],
    &[(13, 1), (15, 3)],
    &[(10, 6), (10, 3), (20, 3), (20, 6)],
    &[(12, 19), (12, 7), (18, 7), (18, 11), (12, 11)],
    &[(12, 14), (19, 14), (19, 19), (12, 19)],
];

fn letter(s: &mut Scene, center: Vec3, glyph: Glyph) {
    let point = |(a, b): (u8, u8)| center + vec3(a as f32 - 10., 10. - b as f32, 0.) * 0.125;
    s.collider(center, vec3(2.5, 2.5, 0.4));
    for stroke in glyph {
        for pair in stroke.windows(2) {
            let a = point(pair[0]);
            let b = point(pair[1]);
            let u = (b - a).normalize() * 0.091;
            let v = Vec3::Z.cross(u);
            let d = Vec3::Z * 0.2;
            let edge = [a - u - v, b + u - v, b + u + v, a - u + v];
            s.face(edge.map(|p| p + d), c(0xfffdf4));
            s.face(edge.map(|p| p - d), c(0xe3ded4));
            for i in 0..4 {
                let a = edge[i];
                let b = edge[(i + 1) % 4];
                s.face([a + d, a - d, b - d, b + d], c(0xbbafa1));
            }
        }
    }
}

pub(super) fn build(s: &mut Scene) {
    let w = NAME_HALF * 2.;
    let d = NAME_END - APRON;
    let z = APRON + d * 0.5;
    let y = DECK + 0.54;
    // Recess the base under the cap. The planted strip is visible from the doors.
    s.cube(0., DECK * 0.5, z - 0.21, w - 0.42, DECK, d - 0.42, 0xc8c6bf);
    s.cube(0., DECK + 0.11, z, w, 0.86, d, STONE);
    s.cube(
        0.,
        DECK - 0.36,
        z - 0.12,
        w - 0.16,
        0.08,
        d - 0.24,
        0x8d867d,
    );
    s.floor(0., z - 0.47, w - 0.5, d - 1.55, y + 0.01, 0x5f553e);
    s.cube(0., y + 0.09, z - 0.47, w - 0.64, 0.19, d - 1.7, SCRIM);
    s.floor(0., z - 0.47, w - 0.66, d - 1.72, y + 0.19, 0x8cb451);
    for (x, glyph) in [(-3.23, TU), (0., SHU), (3.23, GUAN)] {
        for side in [-1., 1.] {
            s.cube(
                x + side * 0.81,
                y + 0.11,
                NAME_END - 0.61,
                0.16,
                0.22,
                0.33,
                FRAME,
            );
        }
        letter(s, vec3(x, y + 1.42, NAME_END - 0.61), glyph);
    }
}
