//! Render-only details for the existing ordinary library furnishings.
//! These small surface patches do not register solids or new light sources.
use super::*;

const EPS: f32 = 0.0008;
fn unit_ring(sides: i32) -> Vec<Vec3> {
    // Match Scene::rod's existing vertical axis basis and seam exactly.
    let a = Vec3::Y.any_orthonormal_vector();
    let b = Vec3::Y.cross(a);
    geometry::circle(sides)
        .map(|(sin, cos)| a * sin + b * cos)
        .collect()
}

pub(in crate::library) fn planter_surface(s: &mut Scene, x: f32, z: f32) {
    // Both original rods are open meshes. Cover the gaps at their existing
    // upper rings, without expanding the pot's horizontal footprint.
    let rim = unit_ring(9);
    let p = vec3(x, 0.5 + EPS, z);
    for w in rim.windows(2) {
        s.face(
            [
                p + w[0] * 0.315,
                p + w[0] * 0.265,
                p + w[1] * 0.265,
                p + w[1] * 0.315,
            ],
            c(0xe4dfd2),
        );
    }
    let soil = unit_ring(10);
    let p = vec3(x, 0.511 + EPS, z);
    for i in (0..10).step_by(2) {
        // Two fan triangles form one regular quad, rather than emitting a
        // collapsed fourth vertex or a square that protrudes from the pot.
        s.face(
            [
                p,
                p + soil[i + 2] * 0.27,
                p + soil[i + 1] * 0.27,
                p + soil[i] * 0.27,
            ],
            c(0x64503e),
        );
    }
}

fn folded_leaf(p: Vec3, m: Vec3, v: Vec3, tip: Vec3) -> [[Vec3; 4]; 2] {
    let ridge = m + Vec3::Y * 0.022;
    [[p, m - v, tip, ridge], [p, ridge, tip, m + v]]
}

pub(in crate::library) fn leaf(
    s: &mut Scene,
    p: Vec3,
    m: Vec3,
    v: Vec3,
    tip: Vec3,
    color: u32,
    fold: bool,
) {
    if fold {
        let [a, b] = folded_leaf(p, m, v, tip);
        s.face(a, c(color));
        s.face(b, c(dim_hex(color, 0.91)));
    } else {
        s.face([p, m - v, tip, m + v], c(color));
    }
}

fn flat(x: f32, z: f32, w: f32, d: f32, y: f32) -> [Vec3; 4] {
    let (a, b) = (w * 0.5, d * 0.5);
    [
        vec3(x - a, y, z - b),
        vec3(x - a, y, z + b),
        vec3(x + a, y, z + b),
        vec3(x + a, y, z - b),
    ]
}

pub(in crate::library) fn upholstery(s: &mut Scene, x: f32, z: f32, end: f32) {
    // Existing lounge-seat top y=.465 and back inner surface. The narrow
    // lines are flush to these faces; no extra cushions or altered footprint.
    for side in [-1., 1.] {
        let x = x + side * 0.468;
        s.face(flat(x, z, 0.013, 0.954, 0.465 + EPS), c(0xb7b7b1));
        let z = z + end * (0.335 - EPS);
        let mut seam = [
            vec3(x - 0.006, 0.43, z),
            vec3(x + 0.006, 0.43, z),
            vec3(x + 0.006, 0.90, z),
            vec3(x - 0.006, 0.90, z),
        ];
        if end > 0. {
            seam.reverse();
        }
        s.face(seam, c(0x763045));
    }
}

fn edge_band(x: f32, z: f32, w: f32, d: f32, y0: f32, y1: f32) -> [[Vec3; 4]; 4] {
    let (hx, hz) = (w * 0.5, d * 0.5);
    let (l, r, f, b) = (x - hx, x + hx, z - hz, z + hz);
    [
        [
            vec3(l, y0, f - EPS),
            vec3(l, y1, f - EPS),
            vec3(r, y1, f - EPS),
            vec3(r, y0, f - EPS),
        ],
        [
            vec3(r, y0, b + EPS),
            vec3(r, y1, b + EPS),
            vec3(l, y1, b + EPS),
            vec3(l, y0, b + EPS),
        ],
        [
            vec3(l - EPS, y0, b),
            vec3(l - EPS, y1, b),
            vec3(l - EPS, y1, f),
            vec3(l - EPS, y0, f),
        ],
        [
            vec3(r + EPS, y0, f),
            vec3(r + EPS, y1, f),
            vec3(r + EPS, y1, b),
            vec3(r + EPS, y0, b),
        ],
    ]
}

pub(in crate::library) fn tabletop(s: &mut Scene, x: f32, z: f32) {
    // Single veneer layer on the original 1.30 x 2.26 tabletop side faces.
    for q in edge_band(x, z, 1.30, 2.26, 0.752, 0.765) {
        s.face(q, c(0xc0956c));
    }
}

pub(in crate::library) fn diffuser(s: &mut Scene, x: f32, z: f32) {
    // Under the original suspended rectangular fixture, outside its existing
    // luminous aperture. The four neutral strips do not emit light or alter
    // its size, position, brightness or the original geometry LOD.
    let y = 3.927 - EPS;
    for side in [-1., 1.] {
        let mut front = flat(x, z + side * 0.1595, 4.68, 0.041, y);
        let mut end = flat(x + side * 2.305, z, 0.07, 0.274, y);
        front.reverse();
        end.reverse();
        s.face(front, c(0xa0aeac));
        s.face(end, c(0xa0aeac));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Scene {
        Scene {
            solids: Some(Vec::new()),
            ..Scene::default()
        }
    }
    fn quads(s: &Scene) -> Vec<[Vec3; 4]> {
        let mut all = Vec::new();
        for part in &s.parts {
            let (chunks, rest) = part.vertices.as_chunks::<4>();
            assert!(rest.is_empty());
            for q in chunks {
                all.push(q.each_ref().map(|v| v.position));
            }
        }
        assert!(s.walls.is_empty());
        assert!(s.solids.as_ref().unwrap().is_empty());
        assert!(all.iter().flatten().all(|p| p.is_finite()));
        all
    }
    #[test]
    fn existing_open_planter_rims_get_bounded_top_surfaces_only() {
        let mut s = scene();
        planter_surface(&mut s, 0., 0.);
        let q = quads(&s);
        assert_eq!(q.len(), 14);
        for p in q.iter().take(9).flatten() {
            assert!(
                (p.y - (0.5 + EPS)).abs() < 1e-6
                    && p.xz().length() <= 0.315001
                    && p.xz().length() >= 0.264999
            );
        }
        for p in q.iter().skip(9).flatten() {
            assert!((p.y - (0.511 + EPS)).abs() < 1e-6 && p.xz().length() <= 0.270001);
        }
    }
    #[test]
    fn leaf_fold_retains_silhouette_and_bounded_face_count() {
        let p = vec3(0., 0.5, 0.);
        let m = vec3(0.15, 0.9, 0.);
        let v = Vec3::Z * 0.125;
        let tip = vec3(0.31, 1.12, 0.);
        let [a, b] = folded_leaf(p, m, v, tip);
        assert_eq!([a[0], a[1], a[2], b[3]], [p, m - v, tip, m + v]);
        assert_eq!(a[3], b[1]);
        assert!(a[3].y > m.y && a[3].y < tip.y);
        let mut s = scene();
        for j in 0..17 {
            leaf(&mut s, p, m, v, tip, 0x417655, j % 3 == 0);
        }
        assert_eq!(quads(&s).len(), 23);
    }
    #[test]
    fn upholstery_seams_stay_on_existing_mirrored_faces() {
        for end in [-1., 1.] {
            let mut s = scene();
            upholstery(&mut s, 0., 0., end);
            let q = quads(&s);
            assert_eq!(q.len(), 4);
            for p in q.iter().flatten() {
                assert!(p.x.abs() < 1.405 && p.z.abs() < 0.56);
                assert!(
                    (p.y - (0.465 + EPS)).abs() < 1e-6 || (p.z - end * (0.335 - EPS)).abs() < 1e-6
                );
            }
        }
    }
    #[test]
    fn tabletop_veneer_is_flush_inside_the_original_thickness() {
        let mut s = scene();
        tabletop(&mut s, 0., 0.);
        let q = quads(&s);
        assert_eq!(q.len(), 4);
        for p in q.iter().flatten() {
            assert!(p.y >= 0.7415 && p.y <= 0.8185);
            assert!(p.x.abs() <= 0.65 + EPS + 1e-6 && p.z.abs() <= 1.13 + EPS + 1e-6);
            assert!(
                (p.x.abs() - (0.65 + EPS)).abs() < 1e-6 || (p.z.abs() - (1.13 + EPS)).abs() < 1e-6
            );
        }
    }
    #[test]
    fn diffuser_border_uses_four_faces_and_never_overlays_lit_aperture() {
        let mut s = scene();
        diffuser(&mut s, 0., 0.);
        let q = quads(&s);
        assert_eq!(q.len(), 4);
        for p in q.iter().flatten() {
            assert!((p.y - (3.927 - EPS)).abs() < 1e-6);
            assert!(p.x.abs() <= 2.34 + 1e-6 && p.z.abs() <= 0.18 + 1e-6);
            assert!(p.x.abs() >= 2.27 - 1e-6 || p.z.abs() >= 0.137 - 1e-6);
        }
    }
}
