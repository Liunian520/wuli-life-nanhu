//! Near Houde Road. The university map shows the plan. The construction
//! photo fixes the silver wrapping and exposed concrete behind the canteen.
use super::*;

const CAST: u32 = 0x96928c;
const EDGE: u32 = 0xc2c7c5;
const WRAP: u32 = 0x37668e;

fn strap(s: &mut Scene, a: Vec3, b: Vec3, across: Vec3) {
    let n = across.normalize() * 0.037;
    s.face([a - n, b - n, b + n, a + n], c(0x727f8b));
}
fn wrap(s: &mut Scene, span: f32, h: f32, mesh: bool) {
    let n = (span / 5.1).round() as i32;
    let rows = (h / 5.8).round() as i32;
    let dx = span / n as f32;
    let dy = h / rows as f32;
    for j in 0..=n {
        let x = dx * j as f32 - span * 0.5;
        s.cube(x, h * 0.5, 0.053, 0.097, h + 0.78, 0.097, EDGE);
        for k in 0..rows {
            if j == n || !mesh && (j + k) % 3 != 0 {
                continue;
            }
            let a = vec3(x, dy * k as f32, 0.068);
            let u = vec3(dx, 0., 0.);
            let v = vec3(0., dy, 0.);
            strap(s, a, a + u + v, u - v);
            if mesh {
                strap(s, a + u, a + v, u + v);
            }
        }
    }
    for k in 1..=rows {
        s.cube(0., k as f32 * dy, 0.075, span + 0.16, 0.088, 0.11, EDGE);
    }
}

fn block(s: &mut Scene, b: Wing, i: usize) {
    let (w, d) = (b.size.x, b.size.y);
    let rise = if i == 0 { 6. } else { 3.28 };
    let h = rise * b.floors as f32;
    let height = if i == 5 { rise * 3. } else { h };
    s.wall(b.center.x, b.center.y, w, d);
    s.origin = xyz(b.center, 0.);
    s.cube(
        0.,
        height * 0.5,
        0.,
        w,
        height,
        d,
        if i == 0 { 0x94a5af } else { WRAP },
    );
    for side in [-1., 1.] {
        s.origin = xyz(b.center + pt(0., side * d * 0.5), 0.);
        s.yaw = if side > 0. { 0. } else { PI };
        wrap(s, w, height, i == 0);
        s.origin = xyz(b.center + pt(side * w * 0.5, 0.), 0.);
        s.yaw = -side * std::f32::consts::FRAC_PI_2;
        wrap(s, d, height, i == 0);
    }
    s.yaw = 0.;
    s.origin = xyz(b.center, 0.);
    if height < h {
        s.cube(
            0.,
            (h + height) * 0.5,
            0.,
            w - 0.8,
            h - height,
            d - 0.6,
            CAST,
        );
        for k in [-1., 1.] {
            for f in 3..b.floors {
                let y = (f as f32 + 0.5) * rise;
                s.cube(0., y + 1.51, k * d * 0.5, w, 0.27, 1.73, EDGE);
                for j in -7..=7 {
                    let x = j as f32 * 3.31;
                    s.cube(x, y, k * (d * 0.5 - 0.33), 2.22, 1.89, 0.2, 0x283642);
                    if j % 3 == 0 {
                        s.cube(x, y, k * d * 0.5, 0.53, rise, 1.57, CAST);
                    }
                }
                for j in -2..=2 {
                    s.cube(
                        k * (w * 0.5 - 0.38),
                        y,
                        j as f32 * 3.7,
                        0.18,
                        1.55,
                        1.94,
                        0x283642,
                    );
                }
            }
        }
    }
    for f in 1..b.floors {
        let y = f as f32 * rise;
        if y <= height && i != 0 {
            s.cube(
                0.,
                y,
                0.,
                w + 0.42,
                0.18,
                d + 0.42,
                if f % 4 == 0 { 0x626870 } else { 0x7093a7 },
            );
        }
    }
    s.cube(0., h - 0.18, 0., w + 0.22, 0.4, d + 0.22, EDGE);
    if i == 0 {
        // Lower service end and unfinished reinforcement along the joint.
        s.floor(0., -10., w - 0.8, d - 21., h + 0.04, 0xa9b2b6);
        s.floor(0., d * 0.5 - 10., w - 1., 19., h + 0.05, 0x978f82);
        for j in -6..=6 {
            for k in -2..=2 {
                s.cube(
                    j as f32 * 4.23 + k as f32 * 0.32,
                    h + 0.88,
                    14.,
                    0.069,
                    1.79,
                    0.069,
                    0x785c46,
                );
            }
        }
        for k in [-1., 1.] {
            s.cube(k * w * 0.5, 10.7, 8., 0.4, 21.4, 3.75, 0x384453);
            s.cube(k * (w * 0.5 + 1.21), 3.4, 8., 3.18, 0.19, 5., 0x699ac3);
        }
    } else {
        for k in [-1., 1.] {
            s.cube(k * (w * 0.5 - 7.), h + 1.12, 0., 5.6, 2.24, 7.73, CAST);
            s.cube(k * (w * 0.5 - 7.), h + 2.35, 0., 5.88, 0.33, 8.11, EDGE);
        }
    }
    s.origin = Vec3::ZERO;
}

fn crane(s: &mut Scene, z: f32) {
    const YELLOW: u32 = 0xe5a633;
    s.origin = vec3(165., 0., z);
    s.wall(165., z, 1.8, 1.8);
    for k in [-1., 1.] {
        for l in [-1., 1.] {
            s.cube(k * 0.85, 23., l * 0.85, 0.17, 46., 0.17, YELLOW);
        }
        for j in 0..20 {
            let y = j as f32 * 2.3;
            let a = if j % 2 == 0 { 0.85 } else { -0.85 };
            s.rod(
                vec3(a, y, k * 0.85),
                vec3(-a, y + 2.3, k * 0.85),
                0.072,
                0.072,
                YELLOW,
                4,
            );
            s.rod(
                vec3(k * 0.85, y, a),
                vec3(k * 0.85, y + 2.3, -a),
                0.072,
                0.072,
                YELLOW,
                4,
            );
        }
        s.cube(15., 46., k * 0.71, 78., 0.21, 0.18, YELLOW);
        for j in 0..39 {
            let x = j as f32 * 2. - 24.;
            s.rod(
                vec3(x, 46., k * 0.71),
                vec3(x + 1., 47.42, 0.),
                0.083,
                0.083,
                YELLOW,
                4,
            );
            s.rod(
                vec3(x + 1., 47.42, 0.),
                vec3(x + 2., 46., k * 0.71),
                0.083,
                0.083,
                YELLOW,
                4,
            );
        }
    }
    s.cube(15., 47.42, 0., 78., 0.21, 0.21, YELLOW);
    for x in [-20., 21., 49.] {
        s.rod(
            vec3(0., 54., 0.),
            vec3(x, 47.42, 0.),
            0.058,
            0.058,
            0x494644,
            5,
        );
    }
    for k in [-1., 1.] {
        s.rod(
            vec3(1.31 * k, 47., 0.),
            vec3(0., 54., 0.),
            0.16,
            0.12,
            YELLOW,
            5,
        );
    }
    s.cube(1.45, 44.73, 0., 2.65, 2.48, 2.22, 0xe8d9b8);
    s.cube(1.82, 44.94, 0., 2.05, 1.56, 2.33, 0x29465b);
    for i in 0..5 {
        s.cube(-23. + i as f32 * 1.19, 45., 0., 1.11, 2.51, 2.44, 0x5d626b);
    }
    for dx in [-0.27, 0.27] {
        s.cube(27. + dx, 43., 0., 0.065, 6., 0.065, 0x494644);
    }
    s.cube(27., 39.65, 0., 0.99, 0.91, 0.61, YELLOW);
    s.origin = Vec3::ZERO;
}

pub(super) fn build(s: &mut Scene) {
    crane(s, 457.);
    crane(s, 600.);
    s.floor(167., 535., 155., 236., 0.022, 0xb9a78d);
    s.floor(168., 535., 15., 234., 0.033, 0x919192);
    for (i, &b) in SITE.iter().enumerate() {
        block(s, b, i);
    }
    for z in [527., 537., 591., 596.] {
        for i in 0..6 {
            s.cube(
                116. + i as f32 * 4.,
                0.71,
                z,
                3.64,
                1.37,
                2.95,
                if i % 3 == 0 { 0x7a949b } else { 0x8f7970 },
            );
        }
    }
    for z in [452., 465., 478., 491.] {
        s.cube(96., 1.43, z, 6., 2.86, 12., 0xd7dbd5);
        s.cube(96., 2.91, z, 6.44, 0.22, 12.27, 0x37668e);
        s.wall(96., z, 6., 12.);
        for d in [-3., 0., 3.] {
            s.cube(92.9, 1.7, z + d, 0.2, 1.32, 1.62, 0x36637a);
        }
    }
}
