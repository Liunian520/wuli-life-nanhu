//! Plantings at the foot of Bole Hill. Study views and limits in SCIENCE.md.
use super::*;

impl Scene {
    // Solid core for distant silhouettes. The outer leaves follow the
    // ellipsoid instead of intersecting the lawn as upright billboards.
    pub(crate) fn clipped_crown(&mut self, p: Vec3, r: Vec3, tone: u32) {
        self.ball(p, r * 0.95, tone);
        let mut seed = Seed(p.x.to_bits().rotate_left(7) ^ p.z.to_bits());
        for i in 0..36 {
            let k = i as f32 / 22. - 0.63;
            let d = dir(i as f32 * 2.39996);
            let n = xyz(d * (1. - k * k).sqrt(), k);
            let q = p + n * r * 0.91;
            let a = xyz(d.perp(), 0.) * r * 0.4;
            let b = n.cross(xyz(d.perp(), 0.)) * r * 0.39;
            self.quad(
                [q - a - b, q + a - b, q + a + b, q - a + b],
                shade(tone, 0.84 + 0.41 * seed.unit() + k * 0.17),
                6.,
            );
        }
    }
}

pub(super) fn fronds(s: &mut Scene, p: Vec3) {
    for i in 0..23 {
        let d = dir(i as f32 * 2.4);
        let a = xyz(d.perp(), 0.) * 0.14;
        let out = xyz(d, 0.);
        let sweep = (i % 4) as f32 * 0.23;
        let mid = p + out * (0.34 + sweep * 0.54) + Vec3::Y * (0.82 - sweep * 0.32);
        let tip = p + out * (0.63 + sweep) + Vec3::Y * (1.15 - sweep * 1.27);
        for (base, end, u, v) in [(p, mid, a * 0.12, a), (mid, tip, a, a * 0.07)] {
            let tone = shade(0x37652b, 1.03 - sweep * 0.42);
            s.face([base - u, base + u, end + v, end - v], tone);
            for j in 0..5 {
                let t = (j as f32 + 0.5) * 0.2;
                let q = base.lerp(end, t);
                let b = u.lerp(v, t) * 1.55;
                let h = q + (end - base) * 0.19 - Vec3::Y * 0.046;
                s.face([q, h + b, q + (end - base) * 0.09, h - b], tone);
            }
        }
    }
}

pub(crate) fn lamp(s: &mut Scene, p: Vec3) {
    let metal = 0x413d36;
    for (y, top, r, t, col) in [
        (-0.08, 0.32, 0.115, 0.088, metal),
        (0.32, 2.06, 0.056, 0.044, metal),
        (2.06, 2.21, 0.047, 0.102, metal),
        (2.21, 2.62, 0.094, 0.26, 0xe0decb),
        (2.62, 2.67, 0.315, 0.31, metal),
        (2.67, 2.73, 0.31, 0., 0x645f54),
    ] {
        s.rod(p + Vec3::Y * y, p + Vec3::Y * top, r, t, col, 10);
    }
    for d in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
        s.rod(
            p + Vec3::Y * 2.19 + d * 0.106,
            p + Vec3::Y * 2.63 + d * 0.278,
            0.015,
            0.013,
            metal,
            4,
        );
    }
}

/// A clipped bed follows the ground on both edges. The caller supplies
/// local coordinates so this also follows the diagonal stair cheeks.
pub(crate) fn hedge(s: &mut Scene, n: usize, row: impl Fn(usize) -> [Vec3; 2], h: f32, tone: u32) {
    let mut seed = Seed(54371);
    let section = |[a, b]: [Vec3; 2]| {
        let v = Vec3::Y * h;
        let d = (b - a) * 0.11;
        [
            a - Vec3::Y * 0.17,
            a + v * 0.78,
            a + v + d,
            b + v - d,
            b + v * 0.78,
            b - Vec3::Y * 0.17,
        ]
    };
    let mut prev = section(row(0));
    for i in 1..=n {
        let next = section(row(i));
        for (j, k) in [0.68, 0.92, 1., 0.91, 0.71].into_iter().enumerate() {
            s.face(
                [prev[j], prev[j + 1], next[j + 1], next[j]],
                shade(tone, k + seed.signed() * 0.04),
            );
        }
        for j in [1, 2, 4] {
            let u = (next[j] - prev[j]) * (0.78 + seed.unit() * 0.17);
            let p = prev[j].lerp(next[j], 0.5 + seed.signed() * 0.15);
            let (q, v) = if j == 2 {
                let d = (prev[3] - prev[2]) * 0.49;
                (p + d + Vec3::Y * 0.025, d)
            } else {
                (
                    p + (prev[j] - prev[5 - j]).normalize() * 0.038
                        - Vec3::Y * h * (0.18 + seed.signed() * 0.082),
                    Vec3::Y * h * 0.59,
                )
            };
            s.quad(
                [q - u - v, q + u - v, q + u + v, q - u + v],
                shade(tone, 0.98 + seed.signed() * 0.16),
                6.,
            );
        }
        if i == 1 || i == n {
            let end = if i == 1 { prev } else { next };
            s.face([end[0], end[1], end[4], end[5]], shade(tone, 0.74));
            s.face([end[1], end[2], end[3], end[4]], shade(tone, 0.89));
        }
        prev = next;
    }
}

fn roadside(x: f32, offset: f32) -> Vec2 {
    pt(x, -211. + (x - 84.) * 4. / 170. + offset)
}
fn level(q: Vec2) -> f32 {
    height(q).max(campus::grade(q))
}

// Low, linked silver wheel loops in the strip behind the through walk.
// Split the row to leave access to the grass and the stepping stones.
fn racks(s: &mut Scene) {
    for (x, n) in [(161., 25), (171., 20), (184., 16)] {
        let at = |x: f32, d: f32| {
            let q = roadside(x, d);
            xyz(q, level(q) + 0.027)
        };
        let a = at(x, 2.47);
        let b = at(x + 0.38 * n as f32, 2.47);
        s.rod(a, b, 0.023, 0.023, 0x878d91, 5);
        for i in 0..n {
            let base = at(x + 0.38 * (i as f32 + 0.5), 2.47);
            let mut prev = base - Vec3::X * 0.19;
            for j in 1..=6 {
                let (y, x) = (PI * j as f32 / 6.).sin_cos();
                let v = base + vec3(-x * 0.19, y * 0.31, 0.);
                s.rod(prev, v, 0.015, 0.015, 0xc6cbcd, 4);
                prev = v;
            }
        }
        s.yaw = (b.z - a.z).atan2(b.x - a.x);
        s.collider(
            (a + b) * 0.5 + Vec3::Y * 0.14,
            vec3(a.distance(b), 0.28, 0.13),
        );
        s.yaw = 0.;
    }
}

// The plaza-facing walk reaches the grass through a break in the hedge.
// The opposite verge sits behind the raised pavement of the science road.
pub(super) const HEDGES: [(f32, f32, f32, f32); 4] = [
    (95.25, -150.3, -96.7, 0.52),
    (95.25, -88.94, -85., 0.52),
    (242.3, -171., -119.5, 0.79),
    (242.3, -110.5, -102., 0.65),
];

fn side_walks(s: &mut Scene) {
    for (x, a, b, h) in HEDGES {
        let n = ((b - a) * 1.4) as usize;
        hedge(
            s,
            n,
            |i| {
                let z = a + (b - a) * i as f32 / n as f32;
                [x - 0.5, x + 0.5].map(|u| {
                    let q = pt(u, z);
                    xyz(q, level(q))
                })
            },
            h,
            if x < 100. { 0x708838 } else { 0x425b2e },
        );
    }
    // Two wells flank the fork. The long row to the north belongs to the
    // raised verge, where the footway must remain unobstructed.
    for (i, z) in [-99., -87.8].into_iter().enumerate() {
        let p = pt(91.38, z);
        if margin(&s.roads, p, 0.82) && clear(&s.walls, p, 1.3) {
            s.grow_tree(p, [4, 7][i], 1.02, true);
            s.tree_well(p, if z > -90. { 0.038 } else { 0.01 }, 0.);
        }
    }
    // Fill the layer beneath the larger crowns behind the east hedge.
    for (i, (x, z)) in [
        (237., -166.),
        (239., -159.),
        (235., -154.),
        (238., -146.),
        (237., -141.),
        (239., -133.),
        (238., -126.),
        (237., -105.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = pt(x, z);
        if margin(&s.roads, p, 1.95) && clear(&s.walls, p, 1.3) {
            let r = 1.12 + 0.23 * (i % 3) as f32;
            s.clipped_crown(
                xyz(p, level(p) + 0.72 * r),
                vec3(r, 1.16 * r, r),
                [0x475d2c, 0x354e29, 0x627637][i % 3],
            );
        }
    }
}

pub(super) fn verge(s: &mut Scene) {
    side_walks(s);
    racks(s);
    for (x, n) in [(108., 42), (156., 32), (181., 37)] {
        hedge(
            s,
            n,
            |i| {
                [4.54, 5.68].map(|d| {
                    let p = roadside(x + i as f32 * 0.7, d);
                    xyz(p, level(p) * 0.48)
                })
            },
            0.68,
            0x567331,
        );
    }
    // Offset, irregular slabs are flush with the turf. There is no
    // raised path or new road through the middle of this meadow.
    let mut seed = Seed(71513);
    for i in 0..23 {
        let t = i as f32 / 22.;
        let q = roadside(179.6, 3.7).lerp(pt(190.7, -181.92), t)
            + pt(seed.signed() * 0.16, seed.signed() * 0.09);
        let u = pt(0.44, -0.22) * (1. + seed.signed() * 0.26);
        let v = pt(0.123, 0.26);
        s.face(
            [
                q - u - v,
                q + u - v * 0.78,
                q + u * 0.84 + v,
                q - u * 0.87 + v * 0.89,
            ]
            .map(|p| xyz(p, level(p) + 0.038)),
            shade(0xa59e8c, 1. + seed.signed() * 0.12),
        );
    }
    for j in 0..3 {
        hedge(
            s,
            36,
            |i| {
                let t = i as f32 / 36.;
                let x = 204. + t * (22.2 - 1.12 * j as f32);
                let z = -202.1 + 3.15 * j as f32 + (t * 5. + j as f32 * 0.4).sin() * 1.34;
                [0., 1.95].map(|d| {
                    let q = pt(x, z + d);
                    xyz(q, level(q))
                })
            },
            0.69,
            [0x5f3342, 0x9ca63a, 0x673342][j],
        );
    }
    for (x, z, r) in [
        (167., -195., 1.),
        (173., -194., 1.36),
        (175., -193., 1.07),
        (191., -197., 0.83),
        (203., -198., 1.18),
        (207., -194., 1.37),
        (211., -192., 1.14),
        (215., -192., 0.96),
        (219., -194., 1.2),
        (224., -195., 1.29),
    ] {
        let p = pt(x, z);
        if margin(&s.roads, p, r) && clear(&s.walls, p, r * 0.68) {
            s.clipped_crown(xyz(p, height(p) + 0.48 * r), vec3(r, 0.83 * r, r), 0x577732);
        }
    }
}
