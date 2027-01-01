//! Study wings, inspired by the glazed reading room and the wood-clad
//! circular stacks. All furniture is local to the library deck.
use super::*;

const MAPLE: u32 = 0xe8bb83;
const STEEL: u32 = 0xa1b3c1;
pub(super) fn zone(x: f32) -> u32 {
    if x < 0. { 0xa55744 } else { 0x30776e }
}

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

// Only the spines are exposed. One quad per book except sparse banded spines,
// with collision handled by the shelf rather than by individual volumes.
fn books(s: &mut Scene, a: Vec3, b: Vec3, count: usize, rng: &mut light::Seed, foil: bool) {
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
        let end = next - step * 0.05;
        let height = 0.218 + rng.unit() * 0.113;
        // Sparse foil band: split the original plane rather than overlap it.
        // Keep RNG order and book silhouette unchanged.
        if foil && i % 11 == 4 {
            panel(s, at, end, 0.025, ink);
            let lo = Vec3::Y * 0.025;
            panel(s, at + lo, end + lo, 0.012, 0xc4aa79);
            let hi = Vec3::Y * 0.037;
            panel(s, at + hi, end + hi, height - 0.037, ink);
        } else {
            panel(s, at, end, height, ink);
        }
        at = next;
    }
}

pub(super) fn stack(s: &mut Scene, x: f32, z: f32, rng: &mut light::Seed) {
    s.cube(x, 1.065, z, 5.26, 2.07, 0.54, 0x374454);
    // Match the wing marker over each shelf with its end card. The thin
    // pelmet sits within the existing posts and carries no new collision.
    for side in [-1., 1.] {
        let top = |u, h| vec3(x + u, h, z + side * 0.368);
        panel(s, top(-2.36, 2.04), top(2.36, 2.04), 0.085, zone(x));
        panel(s, top(-2.36, 2.023), top(2.36, 2.023), 0.017, BRASS);
    }
    for row in 0..=5 {
        let y = 0.132 + row as f32 * 0.39;
        s.floor(x, z, 5.3, 0.72, y, STEEL);
        for side in [-1., 1.] {
            let edge = |u: f32, dz: f32| vec3(x + u, y, z + side * dz);
            panel(s, edge(-2.65, 0.36), edge(2.65, 0.36), -0.042, STEEL);
            if row < 5 {
                for bay in -2..=2 {
                    let mid = bay as f32 * 1.04;
                    books(
                        s,
                        edge(mid - 0.49, 0.323),
                        edge(mid + 0.49, 0.323),
                        13,
                        rng,
                        row == 2,
                    );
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
        // Section card and white shelf index on the curved end cap.
        let p = axis + vec3(end * 0.385, 1.45, 0.);
        let d = Vec3::Z * 0.205;
        panel(s, p - d, p + d, 0.32, 0xede9d8);
        let q = p + vec3(end * 0.005, 0.18, 0.);
        panel(s, q - d, q + d, 0.14, zone(x));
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
            books(s, point(i), point(i + 1), 4, rng, false);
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
        for line in 0..6 {
            let pen = a + Vec3::Y * 0.002 + Vec3::Z * (0.046 + line as f32 * 0.025);
            let stroke = b - a;
            let u = pen + stroke * 0.14;
            let v = pen + stroke * if line == 5 { 0.56 } else { 0.87 };
            let width = Vec3::Z * 0.006;
            s.face([u, v, v + width, u + width], c(0x746b5a));
        }
    }
    notebook_binding(s, p, z);
    if (z.abs() - 21.).abs() < 0.1 || (x.abs() > 30. && z.abs() < 12.) {
        laptop(s, x - side * 1.47, z, side);
    }
}

// Binding and ribbon follow the slope of the original notebook leaves.
fn notebook_binding(s: &mut Scene, x: f32, z: f32) {
    s.floor(x, z + 0.3085, 0.012, 0.235, 0.848, 0x8d7050);
    let page = |u: f32, v: f32| vec3(x + u, 0.849 + u * (0.019 / 0.177), z + v);
    s.face(
        [
            page(0.043, 0.334),
            page(0.059, 0.334),
            page(0.059, 0.423),
            page(0.043, 0.423),
        ],
        c(0xb85243),
    );
}

fn laptop_keyboard(s: &mut Scene, x: f32, hinge: f32, k: f32) {
    // Flat grouped silhouettes and a space bar rather than individual solid keys.
    for j in 0..4 {
        for u in [-0.1425, -0.0475, 0.0475, 0.1425] {
            s.floor(
                x + u,
                hinge + k * (0.031 + j as f32 * 0.031),
                0.086,
                0.022,
                0.808,
                FRAME,
            );
        }
    }
    for (u, width) in [(-0.148, 0.076), (0., 0.198), (0.148, 0.076)] {
        s.floor(x + u, hinge + k * 0.155, width, 0.022, 0.808, FRAME);
    }
}

fn laptop_trackpad(s: &mut Scene, x: f32, hinge: f32, k: f32) {
    s.floor(x, hinge + k * 0.216, 0.136, 0.073, 0.808, FRAME);
    s.floor(x, hinge + k * 0.216, 0.128, 0.065, 0.809, 0x596876);
}

fn laptop(s: &mut Scene, x: f32, z: f32, k: f32) {
    // Flat keys and screen details stay inside the table footprint.
    let hinge = z + k * 0.13;
    s.floor(x, hinge + k * 0.135, 0.42, 0.27, 0.804, 0x8a9599);
    laptop_keyboard(s, x, hinge, k);
    laptop_trackpad(s, x, hinge, k);
    s.cube(x, 0.931, hinge, 0.42, 0.254, 0.026, FRAME);
    let at = |u, v, d| vec3(x + u, 0.931 + v, hinge + d * k);
    panel(
        s,
        at(-0.195, -0.11, 0.015),
        at(0.195, -0.11, 0.015),
        0.22,
        0xc8dee2,
    );
    panel(
        s,
        at(-0.195, 0.075, 0.017),
        at(0.195, 0.075, 0.017),
        0.035,
        zone(x),
    );
    for j in 0..4 {
        let v = 0.043 - j as f32 * 0.033;
        let end = if j == 3 { 0.04 } else { 0.14 };
        panel(s, at(-0.16, v, 0.017), at(end, v, 0.017), 0.008, FRAME);
    }
}

fn chair(s: &mut Scene, x: f32, z: f32, back: f32) {
    s.cube(x, 0.455, z, 0.49, 0.055, 0.456, MAPLE);
    s.cube(x, 0.823, z + back * 0.229, 0.497, 0.229, 0.05, MAPLE);
    chair_back_trim(s, x, z, back);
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

// Two narrow veneer seams, just above the existing outer face.
fn chair_back_trim(s: &mut Scene, x: f32, z: f32, back: f32) {
    let edge = z + back * 0.255;
    for (height, half_width, tint) in [(0.765, 0.208, 0xbc905c), (0.858, 0.185, 0xf0cf9c)] {
        let point = |u| vec3(x + u, height, edge);
        panel(s, point(-half_width), point(half_width), 0.008, tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quads(s: &Scene) -> usize {
        s.parts.iter().map(|m| m.indices.len() / 6).sum()
    }

    fn decorative(s: &Scene, count: usize) {
        assert_eq!(quads(s), count);
        assert!(s.solids.as_ref().is_none_or(Vec::is_empty));
        assert!(s.walls.is_empty());
        assert!(
            s.parts
                .iter()
                .flat_map(|m| &m.vertices)
                .all(|v| v.position.is_finite() && v.normal.is_finite())
        );
    }

    #[test]
    fn book_foil_band_preserves_rng_and_sparse_quad_budget() {
        let mut scene = Scene::stage();
        let mut rng = light::Seed(850);
        let mut legacy = light::Seed(850);
        for i in 0..13 {
            if i + 1 != 13 {
                legacy.signed();
            }
            if i == 0 || legacy.unit() > 0.26 {
                legacy.unit();
            }
            legacy.unit();
        }
        books(&mut scene, Vec3::ZERO, Vec3::X, 13, &mut rng, true);
        assert_eq!(rng.0, legacy.0);
        decorative(&scene, 15);
        assert!(scene.parts.iter().flat_map(|m| &m.vertices).all(|v| {
            (0. ..=1.).contains(&v.position.x)
                && (0. ..=0.3311).contains(&v.position.y)
                && v.position.z == 0.
        }));
    }

    #[test]
    fn notebook_binding_and_ribbon_are_two_leaf_local_faces() {
        let mut scene = Scene::stage();
        notebook_binding(&mut scene, 0., 0.);
        decorative(&scene, 2);
        assert!(
            scene
                .parts
                .iter()
                .flat_map(|m| &m.vertices)
                .all(|v| v.position.x.abs() < 0.177
                    && (0.19..0.428).contains(&v.position.z)
                    && v.position.y <= 0.865)
        );
    }

    #[test]
    fn laptop_grouped_keys_stay_inside_both_deck_orientations() {
        for k in [-1., 1.] {
            let mut scene = Scene::stage();
            laptop_keyboard(&mut scene, 0., 0., k);
            decorative(&scene, 19);
            assert!(scene.parts.iter().flat_map(|m| &m.vertices).all(|v| v.position.x.abs() < 0.19 && (0. ..0.17).contains(&(v.position.z * k))));
        }
    }

    #[test]
    fn laptop_trackpad_border_keeps_original_housing() {
        for k in [-1., 1.] {
            let mut scene = Scene::stage();
            laptop_trackpad(&mut scene, 0., 0., k);
            decorative(&scene, 2);
            assert!(
                scene
                    .parts
                    .iter()
                    .flat_map(|m| &m.vertices)
                    .all(|v| v.position.x.abs() <= 0.068
                        && ((v.position.z * k) - 0.216).abs() <= 0.03651)
            );
        }
    }

    #[test]
    fn chair_seams_fit_original_back_with_one_mm_render_offset() {
        for back in [-1., 1.] {
            let mut scene = Scene::stage();
            chair_back_trim(&mut scene, 0., 0., back);
            decorative(&scene, 2);
            assert!(
                scene
                    .parts
                    .iter()
                    .flat_map(|m| &m.vertices)
                    .all(|v| v.position.x.abs() < 0.2485
                        && (0.7085..0.9375).contains(&v.position.y)
                        && ((v.position.z * back) - 0.255).abs() < 0.00001)
            );
            // The same lightweight render path also supports pre-rotated render-only meshes.
            let mut render = Scene {
                render_only: true,
                yaw: 1.2,
                ..Default::default()
            };
            chair_back_trim(&mut render, 0., 0., back);
            decorative(&render, 2);
        }
    }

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
