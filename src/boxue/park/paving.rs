//! Stone paving and small fixtures visible in the Meiling ground photos.
//! The junction uses the historical aerial outline. Individual stones,
//! flower beds and lamp stations are representative, not surveyed.
use super::*;

// Shared, staggered joints keep the two sides of each slab coincident on
// curves. A dark backing shows through the narrow inset joints.
pub(super) fn course(s: &mut Scene, i: usize, a: [Vec3; 2], b: [Vec3; 2]) {
    const N: usize = 5;
    let point = |edge: [Vec3; 2], row: usize, col: usize| {
        let t = if col == 0 || col == N {
            0.
        } else {
            (((row * 23 + col * 37 + row * col * 3) % 17) as f32 - 8.) * 0.026
        };
        edge[0].lerp(edge[1], (col as f32 + t) / N as f32)
    };
    let colors = if (i - 1) % 9 < 4 {
        [0xd8cba9, 0xe1d7bc, 0xd2c8ac, 0xeee3c8]
    } else {
        [0x77797b, 0x747b80, 0x918e85, 0x827f79]
    };
    // Re-sample at each joint: linear interpolation across the full
    // path width would cut into the convex shoulder of the hill.
    let seat = |v: Vec3| xyz(v.xz(), height(v.xz()) + 0.037);
    for j in 0..N {
        let p = point(a, i - 1, j);
        let q = point(a, i - 1, j + 1);
        let r = point(b, i, j + 1);
        let t = point(b, i, j);
        let side = |col: usize, u: Vec3, v: Vec3| {
            let sign = if (i + col).is_multiple_of(2) { 1. } else { -1. };
            let shift = if col == 0 || col == N {
                0.
            } else {
                0.098 * sign
            };
            u.lerp(v, 0.45 + 0.14 * sign) + (a[1] - a[0]).normalize() * shift
        };
        let l = side(j, p, t);
        let m = side(j + 1, q, r);
        let center = seat((p + q + r + t) * 0.25);
        let col = colors[(j * 7 + i * 5 + i * j) % 4];
        for slab in [[p, q, m, l], [l, m, r, t]] {
            let slab = slab.map(seat);
            s.face(slab, c(0x554f46));
            s.quad(
                slab.map(|v| v.lerp(center, 0.037) + Vec3::Y * 0.009),
                c(col),
                24.4,
            );
        }
    }
}

pub(super) fn apron(s: &mut Scene) {
    // Fan widens to the road side. The walkable deck stays flush with the
    // through path; the only raised edges belong to the two planting beds.
    for j in 0..9 {
        let z = -371.9 + j as f32 * 0.94;
        let edge = |d: f32| pt(248.2 - 0.21 * d, 262.7 - 0.41 * d);
        let row = |v: f32, u: f32| {
            let e = edge(j as f32 + v);
            vec3(e.x + (e.y - e.x) * u / 15., 0.064, z + 0.94 * v)
        };
        s.face(
            [row(0., 0.), row(0., 15.), row(1., 15.), row(1., 0.)],
            c(0x776d63),
        );
        for k in 0..15 {
            let u = k as f32;
            let tone = [0xb9ada0, 0xd0c4b5, 0x9b9791][if k % 5 == 0 { 2 } else { (k + j) % 2 }];
            s.face(
                [
                    row(0.016, u + 0.016),
                    row(0.016, u + 0.984),
                    row(0.984, u + 0.984),
                    row(0.984, u + 0.016),
                ]
                .map(|v| v + Vec3::Y * 0.008),
                c(tone),
            );
        }
    }
    let mut seed = Seed(711);
    for p in [pt(255.3, -370.82), pt(257.4, -364.6)] {
        s.wall(p.x, p.y, 4.24, 1.47);
        s.cube(p.x, 0.235, p.y, 4.14, 0.47, 1.37, 0x908578);
        s.cube(p.x, 0.485, p.y, 4.28, 0.13, 1.51, 0xd7cbb4);
        s.floor(p.x, p.y, 3.85, 1.12, 0.554, 0x674932);
        for j in -3..=3 {
            s.ball(
                xyz(p + pt(j as f32 * 0.49, 0.), 0.69),
                vec3(0.43, 0.29 + seed.unit() * 0.14, 0.48),
                0x4b652f,
            );
        }
    }
}

fn lamp(s: &mut Scene, p: Vec2) {
    let o = xyz(p, height(p));
    s.wall(p.x, p.y, 0.27, 0.27);
    s.collider(o + Vec3::Y * 1.38, vec3(0.22, 2.84, 0.22));
    let at = |y| o + Vec3::Y * y;
    let iron = 0x303636;
    s.rod(at(-0.08), at(0.55), 0.137, 0.093, iron, 8);
    s.rod(at(0.54), at(2.52), 0.083, 0.055, iron, 8);
    s.rod(at(2.48), at(2.97), 0.09, 0.26, 0xf5efdc, 10);
    for j in 0..4 {
        let v = xyz(dir(PI * 0.5 * j as f32), 0.);
        s.rod(
            at(2.43) + v * 0.06,
            at(2.99) + v * 0.286,
            0.027,
            0.023,
            iron,
            4,
        );
    }
    s.rod(at(2.96), at(3.16), 0.384, 0.052, iron, 12);
}

fn boulder(s: &mut Scene, p: Vec2, k: f32) {
    let o = xyz(p, height(p));
    s.wall(p.x, p.y, 1.23 * k, 0.95 * k);
    s.collider(o + Vec3::Y * 0.17 * k, vec3(1.33, 0.46, 0.99) * k);
    let node = |j: usize| {
        let r = [0.91, 1.08, 0.93, 1.07, 0.95, 1.11, 1., 0.96][j % 8];
        let v = xyz(dir((j % 8) as f32 * PI * 0.25 + p.x), 0.) * vec3(0.87, 0., 0.63) * r;
        [
            o + (v - Vec3::Y * 0.29) * k,
            o + (v * 0.99 + Vec3::Y * (0.32 + v.x * 0.046)) * k,
            o + (v * 0.82 + Vec3::Y * 0.44) * k,
        ]
    };
    for j in 0..8 {
        let [a, b, d] = node(j);
        let [e, f, g] = node(j + 1);
        s.quad(
            [a, b, f, e],
            shade(0x888177, 0.78 + (j % 4) as f32 * 0.08),
            29.,
        );
        s.quad([b, d, g, f], c(0x9a9483), 29.);
        let middle = o + Vec3::Y * 0.44 * k;
        s.quad([d, g, middle, middle], c(0xaba591), 29.);
    }
}

pub(super) fn verge(s: &mut Scene) {
    for p in [pt(259.6, -358.4), pt(285.5, -348.66), pt(302.2, -336.15)] {
        if margin(&s.roads, p, 0.45) {
            lamp(s, p);
        }
    }
    for (x, z, k) in [
        (261.2, -357.25, 1.),
        (264.5, -355.0, 0.82),
        (265.8, -354.5, 0.63),
        (290., -345.3, 1.),
        (291.7, -344.2, 0.7),
        (295.5, -341.6, 0.85),
    ] {
        let p = pt(x, z);
        if margin(&s.roads, p, 0.99 * k) {
            boulder(s, p, k);
        }
    }
}
