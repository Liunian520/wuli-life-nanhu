//! Paths and circular planting outlines between the diagonal road and the
//! stepped western edge of the courts. No inferred inscriptions or statues.
use super::*;

// The university map and the older, less shaded image agree on 4 + 2 + 3.
const RINGS: [(f32, f32); 9] = [
    (-349.5, -186.3),
    (-358.6, -169.5),
    (-349.5, -178.),
    (-349.5, -169.5),
    (-349.5, -160.8),
    (-358.6, -160.8),
    (-366.8, -150.7),
    (-366.8, -142.3),
    (-366.8, -133.9),
];
// A light patch and a fine trace to the east walk are visible before and
// after resurfacing. They lie north of both colours. No inferred height or use.
const PATCH: Vec2 = Vec2::new(-268.9, -180.8);
const RADIUS: f32 = 1.35;
const TO_BEND: Vec2 = Vec2::new(-261.9, -179.6);
const TRACE: u32 = 0xb2a482;
const PALE: u32 = 0xd6c5a6;
// The stone strips traverse the pebbles to the pavement. Do not extend
// a continuous paved path underneath their open grass joints.
const CROSSING: (f32, f32) = (-265., -157.);
const SLABS: usize = 14;
const PITCH: f32 = 0.54;
const GRAVEL: u32 = 0xbdb29d;
// Visible in the same view from Sirui Road. These sit by the inside
// kerb, not on the two unresolved colour patches farther into the lawn.
const BENCHES: [(f32, f32); 3] = [(-264.8, -162.4), (-264.35, -169.1), (-264.55, -175.1)];
const LINKS: &[&[(f32, f32)]] = &[
    &[
        (-380., -204.),
        (-368., -193.),
        (-365., -178.),
        (-364., -165.),
        (-372., -155.),
        (-378., -139.),
        (-381., -121.),
        (-381., -115.),
    ],
    &[(-381., -175.), (-373., -168.), (-364., -165.)],
    &[(-365., -178.), (-354., -181.7), (-345., -181.7)],
    &[
        (-354., -181.7),
        (-354., -165.),
        (-352., -155.),
        (-345., -155.),
    ],
    &[(-364., -165.), (-354., -165.)],
    &[(-386., -154.), (-372., -155.), (-361., -155.)],
    &[(-388., -129.), (-378., -139.), (-371.1, -143.)],
    &[(-378., -139.), (-366.8, -138.1), (-362., -138.1)],
    &[(-345., -181.7), (-345., -170.), (-342., -170.)],
    &[
        (-362., -152.),
        (-362., -135.),
        (-362., -121.),
        (-324., -119.),
        (-324., -122.),
    ],
    &[(-288., -170.), (-279., -170.), (-273., -159.), CROSSING],
    &[(-267., -136.), (-255., -145.)],
    &[(-279., -216.), (-278., -224.)],
];

fn spans(mut draw: impl FnMut(Vec2, Vec2)) {
    for row in LINKS {
        for pair in row.windows(2) {
            draw(pair[0].into(), pair[1].into());
        }
    }
}

fn planter_rays() -> &'static [Vec2; 21] {
    static RAYS: std::sync::OnceLock<[Vec2; 21]> = std::sync::OnceLock::new();
    RAYS.get_or_init(|| std::array::from_fn(|i| Vec2::from_angle(i as f32 * TAU / 20.)))
}

fn planter(s: &mut Scene, p: Vec2, j: usize) {
    let r = 2.45;
    let stone = 0xd9d5bd;
    s.oval(p.x, 0.14, p.y, r, r, 0x70824a);
    // A continuous circular kerb with radial joints, not a square tree box.
    let rays = planter_rays();
    for i in 0..20 {
        let a = rays[i];
        let b = rays[i + 1];
        let rim = |d: Vec2, l, y| xyz(p + d * l, y);
        let col = if i % 3 == 0 { 0xece2c9 } else { stone };
        for face in [
            [
                rim(a, r, 0.),
                rim(b, r, 0.),
                rim(b, r, 0.35),
                rim(a, r, 0.35),
            ],
            [
                rim(a, r, 0.35),
                rim(b, r, 0.35),
                rim(b, r - 0.45, 0.35),
                rim(a, r - 0.45, 0.35),
            ],
            [
                rim(a, r - 0.45, 0.35),
                rim(b, r - 0.45, 0.35),
                rim(b, r - 0.45, 0.14),
                rim(a, r - 0.45, 0.14),
            ],
        ] {
            s.quad(face, c(col), geometry::surface(STONE));
        }
    }
    for k in -2..=2 {
        let z = k as f32 * 0.96;
        let w = 2. * (r * r - z * z).sqrt();
        s.wall(p.x, p.y + z, w, 0.97);
        s.collider(vec3(p.x, 0.17, p.y + z), vec3(w, 0.34, 0.97));
    }
    s.scaled_tree(p.x, p.y, (j as i32 + 3) % 8, 0.81);
    for k in 0..8 {
        let q = p + dir(k as f32 * TAU / 8.) * 1.28;
        s.ball(
            xyz(q, 0.4),
            vec3(0.61, 0.34, 0.63),
            [0x5d763c, 0x758c42, 0x496938][(k + j) % 3],
        );
    }
}

// Stone paving between the baseline and the road. Keep the gate apron
// clear across its full width instead of planting on its centreline.
const STREET_TREES: [f32; 7] = [-356., -347., -338., -330., -317., -306., -295.];
fn baseline(s: &mut Scene) {
    s.floor(-324., -118.1, 72., 7.65, 0.044, 0xc4b9a7);
    for i in 0..=48 {
        let x = -360. + i as f32 * 1.5;
        let (w, t) = if i % 6 == 0 {
            (0.21, 0x9e8270)
        } else {
            (0.018, 0x908979)
        };
        s.floor(x, -118.1, w, 7.64, 0.046, t);
    }
    for j in 1..10 {
        s.floor(
            -324.,
            -121.94 + j as f32 * 0.76,
            72.,
            0.019,
            0.047,
            0x958c7f,
        );
    }
    for (j, x) in STREET_TREES.into_iter().enumerate() {
        let z = -117.58;
        s.floor(x, z, 1.72, 1.72, 0.051, 0x72583f);
        for k in [-0.83, 0.83] {
            s.cube(x + k, 0.077, z, 0.125, 0.13, 1.77, 0xcac5b9);
            s.cube(x, 0.077, z + k, 1.58, 0.13, 0.125, 0xcac5b9);
        }
        s.scaled_tree(x, z, j as i32 + 1, 1.05);
    }
}
pub(super) fn build(s: &mut Scene) {
    baseline(s);
    let side = (TO_BEND - PATCH).normalize().perp() * 0.32;
    s.quad(
        [PATCH - side, TO_BEND - side, TO_BEND + side, PATCH + side].map(|p| xyz(p, 0.019)),
        c(TRACE),
        geometry::surface(STONE),
    );
    s.oval(PATCH.x, 0.024, PATCH.y, RADIUS, RADIUS, PALE);
    spans(|a, b| {
        let d = (b - a).normalize();
        let offset = d.perp();
        for (width, y, color) in [(1.09, 0.031, 0xc8b99a), (0.93, 0.036, 0xe5d6b6)] {
            let u = offset * width;
            s.quad(
                [a - u, b - u, b + u, a + u].map(|p| xyz(p, y)),
                c(color),
                geometry::surface(STONE),
            );
            for i in 0..6 {
                let edge = |j| b + dir(j as f32 * TAU / 12.) * width;
                let j = 2 * i;
                s.quad(
                    [b, edge(j), edge(j + 1), edge(j + 2)].map(|p| xyz(p, y)),
                    c(color),
                    geometry::surface(STONE),
                );
            }
        }
    });
    for (j, &p) in RINGS.iter().enumerate() {
        planter(s, p.into(), j);
    }
    for (i, (x, z)) in [
        (-365., -202.),
        (-354., -203.),
        (-360., -194.),
        (-351., -192.),
        (-371., -183.),
        (-377., -179.),
        (-378., -163.),
        (-382., -148.),
        (-369., -160.),
        (-373., -134.),
        (-365., -125.),
        (-387., -122.),
        (-279., -191.),
        (-283., -185.),
        (-277., -180.),
        (-278., -175.),
        (-283., -157.),
        (-279., -149.),
        (-282., -139.),
        (-275., -122.),
        (-378., -115.),
        (-366., -115.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = pt(x, z);
        let mut on_path = false;
        spans(|a, b| {
            let d = b - a;
            let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
            on_path |= p.distance(a + d * t) < 1.6;
        });
        if !on_path && clear(&s.walls, p, 1.5) && grade(p) < 0.01 {
            s.scaled_tree(x, z, (i % 9) as i32, 0.91);
        }
    }
    // Photo from Sirui Road: a pale, pebbled middle between the two edges.
    // Reuse the same mitres for all three strips and their map projection.
    bend(|a, b, u, v| {
        let (u, v) = (u * 1.3, v * 1.3);
        s.quad(
            [a - u, b - v, b + v, a + u].map(|p| xyz(p, 0.021)),
            c(GRAVEL),
            geometry::surface(STONE),
        );
        // Small flat chips, with a repeatable distribution and no colliders.
        let n = (a.distance(b) * 2.9).ceil() as usize;
        for i in 0..n {
            for j in 0..7 {
                let k = (i * 31 + j * 17 + i * j * 5) % 47;
                let t = (i as f32 + 0.2 + 0.012 * k as f32) / n as f32;
                let offset = (j as f32 - 3.) * 0.34 + 0.004 * (k as f32 - 23.);
                let p = a.lerp(b, t) + u.lerp(v, t) * offset;
                let e = Vec2::from_angle(k as f32 * 1.83) * (0.079 + k as f32 * 0.0015);
                let d = e.perp() * 0.72;
                s.face(
                    [p + e, p + d, p - e, p - d].map(|v| xyz(v, 0.026)),
                    c([0xe1d7c3, 0x928675, 0xa59a85, 0xd3c3af][k % 4]),
                );
            }
        }
    });
    let (x, z) = CROSSING;
    for j in 0..SLABS {
        let u = x + PITCH * (j as f32 + 0.5);
        let shift = [0.04, -0.06, 0., -0.027][j % 4];
        // A staggered pair of stones in each course, flush enough to walk.
        let joint = if j % 2 == 0 { 0.18 } else { -0.21 };
        for (a, b) in [(-0.88, joint), (joint, 0.88)] {
            let v = z + shift + (a + b) * 0.5;
            let h = b - a - 0.026;
            // Follow the raised grass verge at the pavement. Flat decals
            // disappear under the crown and leave a gap in the crossing.
            let color = [0xbcbdb4, 0xc9c9c2, 0xb4b5ad][j % 3];
            for (mid, w, d, y, tint) in [
                (u, 0.424, h, 0.042, 0x817d72),
                (u - 0.012, 0.39, h - 0.03, 0.048, color),
            ] {
                let vertex = |f, side| {
                    let p = pt(mid + f * w, v + side * d * 0.5);
                    xyz(p, grade(p) + y)
                };
                let n = if j + 4 >= SLABS { 4 } else { 1 };
                for i in 0..n {
                    let a = i as f32 / n as f32 - 0.5;
                    let b = (i + 1) as f32 / n as f32 - 0.5;
                    s.quad(
                        [vertex(a, -1.), vertex(b, -1.), vertex(b, 1.), vertex(a, 1.)],
                        c(tint),
                        geometry::surface(STONE),
                    );
                }
            }
        }
    }
    for (x, z) in BENCHES {
        s.wall(x, z, 0.53, 1.83);
        for side in [-0.62, 0.62] {
            s.cube(x, 0.19, z + side, 0.41, 0.38, 0.19, 0x888780);
        }
        s.cube(x, 0.425, z, 0.53, 0.12, 1.83, 0xb9b6aa);
    }
    // Young roadside trees either side of the stepping stones, set in
    // the grass beyond the pavement, leaving the tactile strip clear.
    for (i, z) in [-151.8, -161.3].into_iter().enumerate() {
        let p = pt(-258.1, z);
        if clear(&s.walls, p, 0.84) {
            s.scaled_tree(p.x, p.y, i as i32 + 1, 0.58);
        }
    }
    // Keep edging below intersecting paths and slabs.
    bands(|a, b, u, v| {
        s.quad(
            [a - u, b - v, b + v, a + u].map(|p| xyz(p, 0.023)),
            c(0xe2d2b5),
            geometry::surface(STONE),
        );
    });
}

// Use the same joint at both ends of adjoining segments, including on the map.
fn bands(mut draw: impl FnMut(Vec2, Vec2, Vec2, Vec2)) {
    bend(|a, b, u, v| {
        for side in [-1., 1.] {
            draw(
                a + u * (side * 1.425),
                b + v * (side * 1.425),
                u * 0.125,
                v * 0.125,
            );
        }
    });
}
fn bend(mut draw: impl FnMut(Vec2, Vec2, Vec2, Vec2)) {
    let point = |i: usize| Vec2::from(EAST[i]);
    let normal = |i: usize| (point(i + 1) - point(i)).normalize().perp();
    let joint = |i: usize| {
        let a = normal(i.saturating_sub(1));
        let b = normal(i.min(EAST.len() - 2));
        (a + b) / (1. + a.dot(b))
    };
    for i in 0..EAST.len() - 1 {
        draw(point(i), point(i + 1), joint(i), joint(i + 1));
    }
}
// Fan out from the roundabout, bow towards Sirui Road, then sweep
// back towards the canteen. The two curved edges are one walk.
pub(super) const EAST: &[(f32, f32)] = &[
    (-277., -123.),
    (-272., -129.),
    (-267., -136.),
    (-262., -146.),
    (-261.6, -157.),
    (-261.25, -166.),
    (-261.25, -175.),
    (-262.4, -184.),
    (-266., -193.),
    (-272., -202.),
    (-277., -210.),
    (-279., -216.),
];
pub(super) fn map(mid: Vec2, k: f32) {
    let a = mid + PATCH * k;
    let b = mid + TO_BEND * k;
    draw_line(a.x, a.y, b.x, b.y, 0.64 * k, c(TRACE));
    draw_circle(a.x, a.y, RADIUS * k, c(PALE));
    bend(|p, q, _, _| {
        let (a, b) = (mid + p * k, mid + q * k);
        draw_line(a.x, a.y, b.x, b.y, (2.6 * k).max(0.6), c(GRAVEL));
    });
    bands(|p, q, _, _| {
        let (a, b) = (mid + p * k, mid + q * k);
        draw_line(a.x, a.y, b.x, b.y, (0.25 * k).max(0.35), c(0xe2d2b5));
    });
    let cross = mid + Vec2::from(CROSSING) * k;
    draw_line(
        cross.x,
        cross.y,
        cross.x + SLABS as f32 * PITCH * k,
        cross.y,
        (1.76 * k).max(0.7),
        c(STONE),
    );
    spans(|p, q| {
        let a = mid + p * k;
        let b = mid + q * k;
        draw_line(a.x, a.y, b.x, b.y, (1.9 * k).max(0.7), c(STONE));
    });
    for p in RINGS {
        let q = mid + Vec2::from(p) * k;
        draw_circle(q.x, q.y, 2.45 * k, c(STONE));
        draw_circle(q.x, q.y, 1.68 * k, c(HEDGE));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_planter_rays_include_exact_seam_and_reuse_storage() {
        let rays = planter_rays();
        assert!(std::ptr::eq(rays, planter_rays()));
        for i in 0..20 {
            assert_eq!(
                [rays[i], rays[i + 1]],
                [
                    Vec2::from_angle(i as f32 * TAU / 20.),
                    Vec2::from_angle((i + 1) as f32 * TAU / 20.)
                ]
            );
        }
        assert_eq!(rays.len(), 21);
        assert!(RINGS.len() * 40 > rays.len());
    }

    #[test]
    fn east_lawn_stays_between_the_approach_and_the_bend() {
        let s = world();
        for j in 0..=30 {
            let p = PATCH.lerp(TO_BEND, j as f32 / 30.);
            assert!(clear(&s.walls, p, 0.6));
            assert!(grade(p) < 0.015);
        }
        assert!(EAST.windows(2).any(|pair| {
            let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
            a.distance(TO_BEND) + b.distance(TO_BEND) - a.distance(b) < 0.01
        }));
        // Approximate image tie points, not surveyed objects.
        for p in [
            pt(-270., -174.),
            pt(-269., -170.),
            pt(-270.8, -171.2),
            pt(-269.8, -167.3),
        ] {
            assert!(PATCH.distance(p) > RADIUS + 3.);
            assert!(clear(&s.walls, p, 1.5));
            let check = |a: Vec2, b: Vec2| {
                let d = b - a;
                let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
                assert!(p.distance(a + d * t) > 3.);
            };
            check(PATCH, TO_BEND);
            spans(check);
            bands(|a, b, _, _| check(a, b));
        }
    }
    #[test]
    fn paving_and_tree_pits_leave_the_court_entries_open() {
        let s = world();
        for p in BENCHES {
            assert!(!clear(&s.walls, Vec2::from(p), 0.2));
        }
        // The final courses rise over the verge before meeting the sidewalk.
        let end = Vec2::from(CROSSING) + Vec2::X * (SLABS as f32 * PITCH);
        assert!(grade(end) > 0.08);
        assert!(grade(end - Vec2::X * 0.88) > grade(end));
        for (a, b) in [
            (Vec2::from(CROSSING), pt(-254.9, CROSSING.1)),
            (pt(-378., -139.), pt(-362., -138.1)),
            (pt(-324., -125.), pt(-324., -112.)),
            (pt(-345., -170.), pt(-339., -170.)),
            (pt(-290., -170.), pt(-279., -170.)),
        ] {
            for j in 0..=30 {
                let p = a.lerp(b, j as f32 / 30.);
                assert!(clear(&s.walls, p, 0.54), "entry obstructed at {p:?}");
            }
        }
        for (i, &p) in RINGS.iter().enumerate() {
            let p = Vec2::from(p);
            assert!(!clear(&s.walls, p, 0.12));
            for &q in &RINGS[..i] {
                assert!(p.distance(q.into()) > 4.9);
            }
            spans(|a, b| {
                let d = b - a;
                let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
                assert!(
                    p.distance(a + d * t) > 3.45,
                    "path overlaps planter at {p:?}"
                );
            });
        }
    }
}
