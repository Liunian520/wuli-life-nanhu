//! Small fixed details. Only the solid cores participate in walking collisions.
use super::*;

const BRONZE: u32 = 0x754331;

// A coarse seal pattern, split into four cells as on the illuminated boxes.
// Polylines share a 10 x 10 grid. The strokes are flat, even at close range.
const SEALS: [&[&[(u8, u8)]]; 4] = [
    &[
        &[(0, 10), (0, 0), (10, 0)],
        &[(2, 2), (10, 2), (10, 5), (2, 5), (2, 2)],
        &[(2, 7), (9, 7), (6, 9), (6, 10)],
        &[(2, 9), (10, 9)],
    ],
    &[
        &[(2, 0), (0, 2), (3, 2), (0, 5), (2, 5), (2, 10)],
        &[(4, 1), (10, 1)],
        &[(7, 0), (7, 5)],
        &[(4, 3), (10, 3), (10, 5), (4, 5), (4, 3)],
        &[(4, 7), (10, 7)],
        &[(5, 8), (5, 10), (10, 10), (10, 9)],
    ],
    &[
        &[(0, 3), (3, 3)],
        &[(1, 0), (1, 10)],
        &[(4, 1), (10, 1)],
        &[(7, 0), (7, 6)],
        &[(4, 6), (4, 3), (10, 3), (10, 6)],
        &[(4, 5), (10, 5)],
        &[(3, 7), (10, 7)],
        &[(9, 6), (9, 10), (6, 10)],
    ],
    &[
        &[(2, 0), (0, 0), (0, 3), (2, 3)],
        &[(8, 0), (10, 0), (10, 3), (8, 3)],
        &[(4, 0), (6, 3)],
        &[(6, 0), (4, 3)],
        &[(0, 6), (0, 5), (10, 5), (10, 6)],
        &[(2, 7), (8, 7), (5, 9), (5, 10)],
        &[(1, 9), (9, 9)],
    ],
];

pub(super) fn lantern(s: &mut Scene, x: f32, y: f32, z: f32) {
    let mid = vec3(x, y + 1.15, z);
    s.cube(x, mid.y, z, 2.3, 2.3, 2.3, BRONZE);
    for normal in [Vec3::Z, Vec3::X * x.signum()] {
        let across = Vec3::Y.cross(normal);
        for (i, strokes) in SEALS.iter().enumerate() {
            let p = mid
                + normal * 1.16
                + across * if i % 2 == 0 { -0.51 } else { 0.51 }
                + Vec3::Y * if i < 2 { 0.51 } else { -0.51 };
            let u = across * 0.466;
            let v = Vec3::Y * 0.466;
            s.quad(
                [p - u - v, p + u - v, p + u + v, p - u + v],
                c(LIGHT),
                geometry::surface(LIGHT),
            );
            for line in *strokes {
                for pair in line.windows(2) {
                    let pos = |(a, b): (u8, u8)| {
                        p + normal * 0.013 + across * ((a as f32 - 5.) * 0.076)
                            - Vec3::Y * ((b as f32 - 5.) * 0.076)
                    };
                    let (a, b) = (pos(pair[0]), pos(pair[1]));
                    let t = (b - a).normalize() * 0.031;
                    let w = t.cross(normal);
                    s.face([a - t - w, b + t - w, b + t + w, a - t + w], c(0x593b2e));
                }
            }
        }
    }
}

// Tripod supports and open, narrow crowns on the outer terrace.
pub(super) fn sapling(s: &mut Scene, p: Vec3, phase: f32) {
    let h = 3.6 + phase.sin() * 0.53;
    s.rod(p, p + Vec3::Y * h, 0.078, 0.028, 0x665141, 5);
    for j in 0..3 {
        let angle = phase + j as f32 * TAU / 3.;
        let ray = xyz(dir(angle), 0.);
        s.rod(
            p + ray * 0.81,
            p + Vec3::Y * 1.48,
            0.041,
            0.033,
            0x856644,
            4,
        );
        let tip = p + Vec3::Y * (h - 0.6 + 0.47 * j as f32) + ray * 0.74;
        s.rod(p + Vec3::Y * (h * 0.57), tip, 0.043, 0.018, 0x685342, 4);
        let v = Vec3::Y * 1.18 + ray * 0.21;
        for u in [ray, ray.cross(Vec3::Y)] {
            s.quad(
                [tip - u - v, tip + u - v, tip + u + v, tip - u + v],
                shade(0x6f8c45, 0.83 + j as f32 * 0.13),
                6.,
            );
        }
    }
}

pub(super) fn street_lamp(s: &mut Scene, x: f32) {
    let z = STREET_Z;
    s.wall(x, z, 0.3, 0.3);
    s.rod(vec3(x, 0., z), vec3(x, 5.64, z), 0.104, 0.069, 0xdddacf, 6);
    for k in [-1., 1.] {
        let elbow = vec3(x + k * 0.61, 5.86, z);
        s.rod(vec3(x, 5.23, z), elbow, 0.066, 0.077, 0xe2dfd4, 5);
        s.rod(elbow, vec3(x + k * 1.43, 6.11, z), 0.13, 0.074, 0xf1eee1, 6);
        let glow = lamp_glow(x, k);
        s.cube(glow.x, glow.y, glow.z, 0.52, 0.042, 0.16, LIGHT);
    }
}
