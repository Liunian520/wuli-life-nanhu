//! Study wings, inspired by the glazed reading room and the wood-clad
//! circular stacks. All furniture is local to the library deck.
use super::*;

const MAPLE: u32 = 0xe8bb83;
const STEEL: u32 = 0xa1b3c1;
const SPINES: [u32; 14] = [
    0xeee7d4, 0xd4dccc, 0x6b95b6, 0xb8543e, 0x527577, 0xe6d5b4, 0xd1b769, 0x40618a, 0xbdd2de,
    0xf6f0dd, 0x867e91, 0x9d4737, 0xd49963, 0x364a60,
];

pub(super) fn build(s: &mut Scene) {
    let mut rng = light::Seed(850);
    for side in [-1., 1.] {
        tower(s, side * 14.7, &mut rng);
        for end in [-1., 1.] {
            for z in [11., 15.] {
                stack(s, side * 14.2, end * z, &mut rng);
            }
            for z in [5.8, 21., 27.] {
                table(s, side * 14.4, end * z, side * end);
            }
            for i in 0..6 {
                for x in [14.25, 17.25] {
                    let x = side * x;
                    let z = end * (2.8 + i as f32 * 5.);
                    s.floor(x, z, 1.26, 1.26, 4.79, 0x969893);
                    for a in -1..=1 {
                        for b in -1..=1 {
                            s.floor(
                                x + a as f32 * 0.4,
                                z + b as f32 * 0.4,
                                0.36,
                                0.36,
                                4.776,
                                LIGHT,
                            );
                        }
                    }
                }
            }
        }
    }
}

fn panel(s: &mut Scene, a: Vec3, b: Vec3, h: f32, color: u32) {
    let up = Vec3::Y * h;
    s.face([a, b, b + up, a + up], c(color));
}

// Only the spines are exposed. One quad per book, with collision handled
// by the shelf rather than by each individual volume.
fn books(s: &mut Scene, a: Vec3, b: Vec3, count: usize, rng: &mut light::Seed) {
    let step = (b - a) / count as f32;
    let mut at = a;
    let mut ink = 0;
    for i in 0..count {
        let next = if i + 1 == count {
            b
        } else {
            a + step * (i as f32 + 1. + rng.signed() * 0.22)
        };
        if i == 0 || rng.unit() > 0.26 {
            ink = SPINES[(rng.unit() * SPINES.len() as f32) as usize];
        }
        panel(s, at, next - step * 0.05, 0.218 + rng.unit() * 0.113, ink);
        at = next;
    }
}

pub(super) fn stack(s: &mut Scene, x: f32, z: f32, rng: &mut light::Seed) {
    s.cube(x, 1.065, z, 5.26, 2.07, 0.54, 0x374454);
    for row in 0..=5 {
        let y = 0.132 + row as f32 * 0.39;
        s.floor(x, z, 5.3, 0.72, y, STEEL);
        for side in [-1., 1.] {
            let edge = |u: f32, dz: f32| vec3(x + u, y, z + side * dz);
            panel(s, edge(-2.65, 0.36), edge(2.65, 0.36), -0.042, STEEL);
            if row < 5 {
                for bay in -2..=2 {
                    let mid = bay as f32 * 1.04;
                    books(s, edge(mid - 0.49, 0.323), edge(mid + 0.49, 0.323), 13, rng);
                }
            }
        }
    }
    for post in [-1.56, -0.52, 0.52, 1.56] {
        for side in [-1., 1.] {
            let p = vec3(x + post, 0.085, z + side * 0.366);
            panel(s, p - Vec3::X * 0.022, p + Vec3::X * 0.022, 2.015, STEEL);
        }
    }
    for end in [-1., 1.] {
        let axis = vec3(x + end * 2.65, 0., z);
        s.rod(
            axis + Vec3::Y * 0.03,
            axis + Vec3::Y * 2.12,
            0.378,
            0.378,
            0x344658,
            16,
        );
        s.oval(axis.x, 2.12, z, 0.378, 0.378, STEEL);
        // Green section card and white shelf index on the curved end cap.
        let p = axis + vec3(end * 0.385, 1.45, 0.);
        let d = Vec3::Z * 0.205;
        panel(s, p - d, p + d, 0.32, 0xede9d8);
        let q = p + vec3(end * 0.005, 0.18, 0.);
        panel(s, q - d, q + d, 0.14, 0x299971);
        for (dy, width) in [(0.089, 0.145), (0.045, 0.102)] {
            let a = p + vec3(end * 0.006, dy, 0.);
            panel(s, a - Vec3::Z * width, a + Vec3::Z * width, 0.018, FRAME);
        }
    }
}

fn tower(s: &mut Scene, x: f32, rng: &mut light::Seed) {
    let at = |y| vec3(x, y, 0.);
    // A reading ledge wraps the column. Overlapping rectangles follow the
    // curved edge while leaving the corners free to walk around.
    s.rod(at(0.025), at(0.73), 1.08, 1.08, OAK, 24);
    for (w, d) in [(3.36, 1.18), (2.56, 2.56), (1.18, 3.36)] {
        s.collider(at(0.75), vec3(w, 0.08, d));
    }
    s.rod(at(0.71), at(0.79), 1.8, 1.8, OAK, 32);
    s.oval(x, 0.79, 0., 1.8, 1.8, MAPLE);
    s.rod(at(0.79), at(2.04), 0.91, 0.91, 0x543523, 24);
    for row in 0..3 {
        let y = 0.82 + row as f32 * 0.39;
        s.rod(at(y - 0.03), at(y), 1.12, 1.12, OAK, 32);
        s.oval(x, y, 0., 1.12, 1.12, MAPLE);
        let point = |i: i32| at(y) + xyz(dir(i as f32 * TAU / 24.), 0.) * 1.045;
        for i in 0..24 {
            books(s, point(i), point(i + 1), 4, rng);
        }
    }
    // Veneer panels above the book band, with a recessed luminous reveal.
    s.oval(x, 1.98, 0., 1.16, 1.16, MAPLE);
    s.rod(at(1.98), at(2.055), 1.16, 1.16, LIGHT, 32);
    s.collider(at(3.39), vec3(2.03, 2.82, 2.03));
    s.rod(at(2.055), at(4.8), 1.13, 1.13, 0x764727, 24);
    for i in 0..24 {
        let p = |u: f32| at(2.07) + xyz(dir((i as f32 + u) * TAU / 24.), 0.) * 1.143;
        let tone = [0xc7854f, 0xc08048, 0xb97746, 0xc88956][i % 4];
        panel(s, p(0.02), p(0.98), 2.73, tone);
    }
    for y in [2.055, 3., 3.93] {
        s.rod(at(y), at(y + 0.032), 1.17, 1.17, OAK, 32);
    }
    let origin = s.origin;
    for i in 0..6 {
        s.yaw = i as f32 * TAU / 6.;
        s.origin = origin + at(0.) - xyz(dir(s.yaw), 0.) * 2.03;
        chair(s, 0., 0., 1.);
    }
    s.origin = origin;
    s.yaw = 0.;
}

pub(super) fn table(s: &mut Scene, x: f32, z: f32, side: f32) {
    s.cube(x, 0.764, z, 4.89, 0.073, 1.34, MAPLE);
    s.cube(x, 0.683, z, 4.57, 0.098, 1.1, OAK);
    for end in [-1., 1.] {
        let edge = x + end * 2.21;
        for k in [-1., 1.] {
            s.cube(edge, 0.38, z + k * 0.484, 0.083, 0.72, 0.083, FRAME);
        }
        for i in -1..=1 {
            chair(s, x + i as f32 * 1.47, z + end * 0.885, end);
        }
        let socket = x + 0.74 * end;
        s.cube(socket, 0.843, z, 0.43, 0.09, 0.145, IVORY);
        for a in [-0.1, 0.1] {
            s.floor(socket + a, z, 0.112, 0.075, 0.893, FRAME);
        }
    }
    let p = x + side * 1.41;
    s.cube(p, 0.822, z + 0.31, 0.38, 0.043, 0.255, BLUE);
    for k in [-1., 1.] {
        let a = vec3(p, 0.846, z + 0.19);
        let b = a + vec3(k * 0.177, 0.019, 0.);
        let d = Vec3::Z * 0.237;
        s.face([a, b, b + d, a + d], c(0xfff5dc));
    }
}

fn chair(s: &mut Scene, x: f32, z: f32, back: f32) {
    s.cube(x, 0.455, z, 0.49, 0.055, 0.456, MAPLE);
    s.cube(x, 0.823, z + back * 0.229, 0.497, 0.229, 0.05, MAPLE);
    for k in [-1., 1.] {
        for end in [-1., 1.] {
            let foot = vec3(x + k * 0.215, 0.025, z + end * 0.202);
            let edge = vec3(x + k * 0.185, 0.45, z + end * 0.169);
            s.rod(foot, edge, 0.023, 0.028, OAK, 4);
            if end == back {
                s.rod(
                    edge,
                    vec3(edge.x, 0.8, z + back * 0.229),
                    0.024,
                    0.024,
                    OAK,
                    4,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_wings_leave_outer_aisles_and_crossings_open() {
        let mut scene = Scene::stage();
        let origin = xyz(CENTER, DECK);
        scene.origin = origin;
        build(&mut scene);
        assert_eq!(scene.origin, origin);
        assert_eq!(scene.yaw, 0.);
        for vertex in scene.parts.iter().flat_map(|m| &m.vertices) {
            let p = vertex.position - origin;
            assert!((10.65..18.68).contains(&p.x.abs()) && p.z.abs() < 30.5);
            assert!(p.y > 0. && p.y <= 4.801);
        }
        let passage = |x, z| {
            let p = CENTER + pt(x, z);
            assert!(
                !scene
                    .contact_candidates(p)
                    .any(|o| o.overlaps(p, 0.4, DECK, DECK + 1.87)),
                "obstruction at {x}, {z}"
            );
        };
        for side in [-1., 1.] {
            for j in -120..=120 {
                passage(side * 17.95, j as f32 * 0.25);
            }
            for j in 0..=28 {
                for z in [3.5, 8.5, 13., 18., 24.] {
                    let x = side * (11. + j as f32 * 0.25);
                    passage(x, z);
                    passage(x, -z);
                }
            }
        }
    }
}
