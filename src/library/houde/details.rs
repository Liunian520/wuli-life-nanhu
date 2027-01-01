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

// Keep the luminous seal panel and its strokes untouched. This narrow
// bronze rim stays in the spare margin outside the original .466 panel.
fn lantern_rim(p: Vec3, normal: Vec3, across: Vec3) -> [[Vec3; 4]; 4] {
    let corners = |r: f32| {
        let p = p + normal * 0.005;
        let u = across * r;
        let v = Vec3::Y * r;
        [p - u - v, p + u - v, p + u + v, p - u + v]
    };
    let outer = corners(0.486);
    let inner = corners(0.470);
    std::array::from_fn(|i| {
        let j = (i + 1) % 4;
        [outer[i], outer[j], inner[j], inner[i]]
    })
}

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
            for rim in lantern_rim(p, normal, across) {
                s.face(rim, c(0x986e4c));
            }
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

// The fabric tie encircles the existing three stake ends. This is a
// short decorative ring, far below the rod collider height threshold.
fn sapling_tie(p: Vec3) -> (Vec3, Vec3, f32) {
    (p + Vec3::Y * 1.40, p + Vec3::Y * 1.54, 0.094)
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
    let (a, b, r) = sapling_tie(p);
    s.rod(a, b, r, r, 0x605746, 8);
}

// The visual base stays inside the pre-existing .30 m square footprint.
// Housing covers only the upper portion of the original light slab.
fn lamp_collar(p: Vec3) -> (Vec3, Vec3, f32) {
    (p, p + Vec3::Y * 0.24, 0.135)
}

fn lamp_housing(glow: Vec3) -> (Vec3, Vec3) {
    (glow + Vec3::Y * 0.040, vec3(0.58, 0.068, 0.21))
}

fn housing_faces(p: Vec3, size: Vec3) -> [[Vec3; 4]; 6] {
    let a = Vec3::X * size.x * 0.5;
    let b = Vec3::Y * size.y * 0.5;
    let e = Vec3::Z * size.z * 0.5;
    [
        (a, e, b),
        (-a, e, b),
        (e, a, b),
        (-e, a, b),
        (b, a, e),
        (-b, a, e),
    ]
    .map(|(o, u, v)| {
        let q = p + o;
        [q - u - v, q + u - v, q + u + v, q - u + v]
    })
}

pub(super) fn street_lamp(s: &mut Scene, x: f32) {
    let z = STREET_Z;
    s.wall(x, z, 0.3, 0.3);
    s.rod(vec3(x, 0., z), vec3(x, 5.64, z), 0.104, 0.069, 0xdddacf, 6);
    let (base, top, r) = lamp_collar(vec3(x, 0., z));
    s.rod(base, top, r, r * 0.91, 0xbebdb3, 8);
    for k in [-1., 1.] {
        let elbow = vec3(x + k * 0.61, 5.86, z);
        s.rod(vec3(x, 5.23, z), elbow, 0.066, 0.077, 0xe2dfd4, 5);
        s.rod(elbow, vec3(x + k * 1.43, 6.11, z), 0.13, 0.074, 0xf1eee1, 6);
        let glow = lamp_glow(x, k);
        s.cube(glow.x, glow.y, glow.z, 0.52, 0.042, 0.16, LIGHT);
        let (p, size) = lamp_housing(glow);
        // Pure visual faces; the original bulb and all light data remain.
        for (i, face) in housing_faces(p, size).into_iter().enumerate() {
            s.face(face, c(if i == 4 { 0xe9e7dd } else { 0xc8c7bd }));
        }
    }
}

#[cfg(test)]
mod fixture_tests {
    use super::*;

    #[test]
    fn lantern_rim_stays_outside_the_original_seal_and_light() {
        for normal in [Vec3::X, -Vec3::X, Vec3::Z] {
            let across = Vec3::Y.cross(normal);
            let p = vec3(3., 2., -1.);
            let bands = lantern_rim(p, normal, across);
            for (i, band) in bands.iter().enumerate() {
                assert!((band[1] - band[0]).cross(band[3] - band[0]).length() > 0.01);
                assert!(band.iter().all(|v| {
                    let d = *v - p;
                    let r = d.dot(across).abs().max(d.y.abs());
                    (0.4699..=0.4861).contains(&r) && (d.dot(normal) - 0.005).abs() < 1e-5
                }));
                let j = (i + 1) % 4;
                assert_eq!(band[1], bands[j][0]);
                assert_eq!(band[2], bands[j][3]);
            }
        }
    }

    #[test]
    fn sapling_tie_encircles_existing_stake_ends() {
        let p = vec3(1., 2., 3.);
        let (a, b, r) = sapling_tie(p);
        assert_eq!(a.xz(), p.xz());
        assert_eq!(b.xz(), p.xz());
        assert!(a.y < p.y + 1.48 && b.y > p.y + 1.48);
        assert!((b.y - a.y) < 0.65);
        assert!(r > 0.078 && r < 0.10);
    }

    #[test]
    fn lamp_collar_is_inside_footprint_and_housing_keeps_light_underside() {
        let p = vec3(2., 0., 3.);
        let (a, b, r) = lamp_collar(p);
        assert_eq!(a, p);
        assert_eq!(b.xz(), p.xz());
        assert!(r <= 0.15 && b.y - a.y < 0.65);
        let glow = vec3(3., 6., -2.);
        let (p, size) = lamp_housing(glow);
        assert_eq!(p.xz(), glow.xz());
        assert!(p.y - size.y * 0.5 > glow.y);
        assert!(p.y - size.y * 0.5 < glow.y + 0.021);
        assert!(size.x >= 0.52 && size.z >= 0.16);
        let faces = housing_faces(p, size);
        assert_eq!(faces.len(), 6);
        for face in faces {
            assert!(face.iter().all(|v| v.is_finite()));
            assert!((face[1] - face[0]).cross(face[3] - face[0]).length() > 0.01);
        }
    }
}
