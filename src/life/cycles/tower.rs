//! Campus rental scooter, forward is local -Z. Keep the contact points used
//! by the rider rig. The moulded leg shield stays fixed under the steering head.
use super::*;
const PEARL: u32 = 0xeff2f3;
const SHELL: u32 = 0xc1d3e1;
const SHADE: u32 = 0x8ea6b9;
const CORAL: u32 = 0xff592d;
const SEAT: u32 = 0x78818a;
const TYRE: u32 = 0x1d2227;
const BLACK: u32 = 0x28313a;
const LENS: u32 = 0xfbf7dc;

pub(super) struct Scooter {
    pub seed: usize,
    pub bars: f32,
    pub parked: bool,
    pub spin: f32,
}

// Horizontal sections with softened corners. Give the face towards the
// footwell a separate finish, continuous from the floor to the steering head.
fn shell(s: &mut Scene, sections: &[(f32, f32, f32, f32)], paint: u32, inner: u32) {
    let section = |(h, a, b, w): (f32, f32, f32, f32)| {
        let r = ((b - a) * 0.22).min(w * 0.32);
        [
            (-w + r, a),
            (w - r, a),
            (w, a + r),
            (w, b - r),
            (w - r, b),
            (-w + r, b),
            (-w, b - r),
            (-w, a + r),
        ]
        .map(|(x, z)| vec3(x, h, z))
    };
    let mut lo = section(sections[0]);
    let cap = |s: &mut Scene, v: [Vec3; 8], color| {
        for i in [1, 3, 5] {
            s.face([v[0], v[i], v[i + 1], v[i + 2]], c(color));
        }
    };
    cap(s, lo, paint);
    for &sizing in &sections[1..] {
        let hi = section(sizing);
        for k in 0..8 {
            let n = (k + 1) % 8;
            let ink = if (3..=5).contains(&k) { inner } else { paint };
            let light = [0.91, 0.88, 0.85, 0.87, 1., 0.93, 0.99, 0.96][k];
            s.face([lo[k], lo[n], hi[n], hi[k]], shade(ink, light));
        }
        lo = hi;
    }
    cap(s, lo, paint);
}

fn wheel(s: &mut Scene, front: bool, spin: f32, detail: bool) {
    let hub = vec3(0., ebike::RADIUS, if front { -0.54 } else { 0.502 });
    let axle = Vec3::X * 0.048;
    let sides = if detail { 20 } else { 10 };
    s.rod(hub - axle, hub + axle, 0.216, 0.216, TYRE, sides);
    for sign in [-1., 1.] {
        let center = hub + axle * sign;
        let mut old = Vec3::Z;
        for (sin, cos) in geometry::circle(sides).skip(1) {
            let q = vec3(0., sin, cos);
            s.face(
                [center, center + old * 0.216, center + q * 0.216, center],
                c(TYRE),
            );
            if detail {
                s.face(
                    [
                        center + old * 0.14 + axle * sign * 0.04,
                        center + old * 0.157 + axle * sign * 0.04,
                        center + q * 0.157 + axle * sign * 0.04,
                        center + q * 0.14 + axle * sign * 0.04,
                    ],
                    c(RACK),
                );
            }
            old = q;
        }
        if detail {
            let out = Vec3::X * sign;
            let p = center + out * 0.005;
            for k in 0..5 {
                let (sn, cs) = (spin + k as f32 * TAU / 5.).sin_cos();
                let u = vec3(0., sn, cs);
                let v = vec3(0., cs, -sn);
                s.face(
                    [
                        p + u * 0.035 - v * 0.019,
                        p + u * 0.035 + v * 0.019,
                        p + u * 0.144 + v * 0.007,
                        p + u * 0.144 - v * 0.018,
                    ],
                    c(0x56616b),
                );
            }
            tube(
                s,
                p - out * 0.006,
                p + out * 0.025,
                if front { 0.038 } else { 0.091 },
                BLACK,
            );
            if front {
                tube(
                    s,
                    p + out * 0.024,
                    vec3(sign * 0.075, 0.583, -0.493),
                    0.025,
                    SHADE,
                );
                tube(
                    s,
                    p + out * 0.024,
                    p + vec3(sign * 0.006, 0.128, 0.016),
                    0.028,
                    SHELL,
                );
                s.cube(sign * 0.105, 0.32, -0.531, 0.012, 0.068, 0.022, 0xf2ac44);
            } else {
                s.rod(
                    p + out * 0.029,
                    vec3(sign * 0.106, 0.283, 0.192),
                    0.052,
                    0.073,
                    SHADE,
                    7,
                );
            }
        }
    }
    // Broad powder-blue fenders wrap the outside of each small wheel.
    let sign = if front { -1. } else { 1. };
    let steps = if detail { 14 } else { 6 };
    let ring = |i| {
        let a: f32 = -1.14 + (if front { 2.34 } else { 2.77 }) * i as f32 / steps as f32;
        let u = vec3(0., a.cos(), sign * a.sin());
        [
            (-0.091, 0.238),
            (-0.082, 0.275),
            (-0.056, 0.293),
            (0.056, 0.293),
            (0.082, 0.275),
            (0.091, 0.238),
        ]
        .map(|(x, r)| hub + Vec3::X * x + u * r)
    };
    let mut prev = ring(0);
    for i in 1..=steps {
        let q = ring(i);
        for k in 0..5 {
            s.face(
                [prev[k], q[k], q[k + 1], prev[k + 1]],
                c([SHADE, SHELL, 0xd0dfeb, SHELL, SHADE][k]),
            );
        }
        prev = q;
    }
    if !front {
        s.cube(0., 0.322, 0.782, 0.088, 0.031, 0.022, 0xac2c23);
    }
}

// Two lines of plain lettering on the battery cover. Each glyph is a
// 3-by-5 mask and neighbouring pixels are merged into horizontal strokes.
fn lettering(s: &mut Scene) {
    let top = [
        [7, 2, 2, 2, 2],
        [0, 7, 5, 5, 7],
        [0, 5, 5, 7, 5],
        [0, 7, 7, 4, 7],
        [0, 7, 4, 4, 4],
    ];
    let bottom = [[7, 4, 5, 5, 7], top[1]];
    for side in [-1., 1.] {
        for (y, line) in [(0.563, &top[..]), (0.483, &bottom[..])] {
            for (i, letter) in line.iter().enumerate() {
                for (row, &pixels) in letter.iter().enumerate() {
                    let mut col = 0;
                    while col < 3 {
                        if pixels & (4 >> col) == 0 {
                            col += 1;
                            continue;
                        }
                        let start = col;
                        while col < 3 && pixels & (4 >> col) != 0 {
                            col += 1;
                        }
                        let point = |j, dy| {
                            vec3(
                                side * 0.1708,
                                y - (row as f32 + dy) * 0.012,
                                0.077
                                    - side
                                        * ((i * 4 + j) as f32 - line.len() as f32 * 2. + 0.5)
                                        * 0.012,
                            )
                        };
                        s.face(
                            [
                                point(start, 0.),
                                point(col, 0.),
                                point(col, 1.),
                                point(start, 1.),
                            ],
                            c(0xed4b21),
                        );
                    }
                }
            }
        }
    }
}

fn rear(s: &mut Scene, seed: usize, detail: bool) {
    shell(
        s,
        &[
            (0.204, -0.18, 0.253, 0.135),
            (0.291, -0.172, 0.274, 0.17),
            (0.589, -0.116, 0.307, 0.17),
            (0.685, -0.116, 0.363, 0.159),
            (0.718, -0.1, 0.367, 0.148),
        ],
        PEARL,
        SHELL,
    );
    shell(
        s,
        &[
            (0.673, -0.105, 0.415, 0.154),
            (0.712, -0.12, 0.451, 0.176),
            (0.759, -0.116, 0.441, 0.177),
            (0.795, -0.098, 0.425, 0.163),
            (0.809, -0.068, 0.393, 0.14),
            (0.815, -0.031, 0.361, 0.113),
        ],
        SEAT,
        SEAT,
    );
    shell(
        s,
        &[
            (0.47, 0.249, 0.371, 0.093),
            (0.584, 0.244, 0.456, 0.121),
            (0.674, 0.285, 0.436, 0.149),
        ],
        SHELL,
        SHELL,
    );
    s.cube(0., 0.635, 0.412, 0.293, 0.078, 0.134, BLACK);
    s.cube(0., 0.639, 0.485, 0.246, 0.053, 0.021, 0x902929);
    s.cube(0., 0.56, 0.461, 0.184, 0.088, 0.018, 0x245294);
    if detail {
        lettering(s);
        for k in [-1., 1.] {
            tube(
                s,
                vec3(k * 0.165, 0.69, 0.195),
                vec3(k * 0.149, 0.683, 0.493),
                0.019,
                SHELL,
            );
            s.cube(k * 0.09, 0.64, 0.497, 0.041, 0.032, 0.008, LENS);
            tube(
                s,
                vec3(k * 0.165, 0.332, -0.088),
                vec3(k * 0.19, 0.332, -0.088),
                0.055,
                CORAL,
            );
            // Cap the crank boss facing outwards.
            let boss = vec3(k * 0.191, 0.332, -0.088);
            for j in 0..6 {
                let point = |a: f32| boss + vec3(0., a.cos(), a.sin()) * 0.055;
                let a = j as f32 * TAU / 6.;
                s.face([boss, point(a), point(a + TAU / 6.), boss], c(CORAL));
            }
            tube(
                s,
                vec3(k * 0.202, 0.332, -0.088),
                vec3(k * 0.196, 0.319, 0.004),
                0.014,
                BLACK,
            );
        }
        tube(
            s,
            vec3(-0.15, 0.683, 0.493),
            vec3(0.15, 0.683, 0.493),
            0.019,
            SHELL,
        );
        // Fictional four-digit local number with an abbreviated prefix.
        let number = 1000 + (seed * 673 + 3011) % 9000;
        const DIGITS: [u8; 10] = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111];
        for i in 0..4 {
            let digit = (number / 10usize.pow(3 - i)) % 10;
            let x = i as f32 * 0.032 - 0.036;
            for (seg, (dx, dy)) in [
                (0., 1.),
                (1., 0.5),
                (1., -0.5),
                (0., -1.),
                (-1., -0.5),
                (-1., 0.5),
                (0., 0.),
            ]
            .into_iter()
            .enumerate()
            {
                if DIGITS[digit] & (1 << seg) == 0 {
                    continue;
                }
                let q = vec3(x + dx * 0.01, 0.56 + dy * 0.024, 0.471);
                let (w, h) = if dx == 0. {
                    (0.011, 0.0026)
                } else {
                    (0.0026, 0.012)
                };
                let a = Vec3::X * w;
                let b = Vec3::Y * h;
                s.face([q - a - b, q + a - b, q + a + b, q - a + b], c(PEARL));
            }
        }
        s.cube(-0.069, 0.56, 0.471, 0.013, 0.013, 0.002, LENS);
    }
}

fn crate_front(s: &mut Scene, detail: bool) {
    if !detail {
        s.cube(0., 0.764, -0.724, 0.351, 0.193, 0.25, SHELL);
        s.cube(0., 0.861, -0.724, 0.308, 0.009, 0.216, BLACK);
        return;
    }
    let point = |x: f32, h: f32, z: f32| {
        vec3(
            x * (0.156 + h * 0.045),
            0.645 + 0.218 * h,
            -0.714 + z * (0.105 + h * 0.048),
        )
    };
    s.cube(0., 0.648, -0.714, 0.31, 0.015, 0.21, BLACK);
    for side in [-1., 1.] {
        for front in [true, false] {
            let q = |t, h| {
                if front {
                    point(t, h, side)
                } else {
                    point(side, h, t)
                }
            };
            let patch = |s: &mut Scene, x1, x2, h1, h2| {
                s.face(
                    [q(x1, h1), q(x2, h1), q(x2, h2), q(x1, h2)],
                    c(if front { SHELL } else { 0xa7c0d4 }),
                )
            };
            for (a, b) in [(0., 0.27), (0.41, 0.58), (0.72, 1.)] {
                patch(s, -1., 1., a, b);
            }
            for (a, b) in [(0.27, 0.41), (0.58, 0.72)] {
                for (l, r) in [(-1., -0.83), (-0.39, -0.21), (0.21, 0.39), (0.83, 1.)] {
                    patch(s, l, r, a, b);
                }
            }
            tube(s, q(-1., 1.), q(1., 1.), 0.012, SHADE);
        }
        tube(
            s,
            point(side, 0., 1.),
            vec3(side * 0.099, 0.608, -0.496),
            0.014,
            SHADE,
        );
    }
    s.cube(0., 0.83, -0.864, 0.102, 0.028, 0.011, 0xf9c160);
}

impl Scooter {
    pub(super) fn draw(self, s: &mut Scene, p: Vec3, yaw: f32, detail: bool, close: bool) {
        s.origin = p;
        s.yaw = yaw;
        wheel(s, false, self.spin, detail);
        rear(s, self.seed, detail);
        shell(
            s,
            &[
                (0.218, -0.508, 0.16, 0.137),
                (0.255, -0.56, 0.148, 0.179),
                (0.309, -0.527, 0.098, 0.18),
            ],
            SHELL,
            SHELL,
        );
        s.cube(0., 0.31, -0.268, 0.335, 0.018, 0.387, CORAL);
        shell(
            s,
            &[
                (0.248, -0.51, -0.301, 0.169),
                (0.328, -0.552, -0.344, 0.176),
                (0.558, -0.54, -0.382, 0.149),
                (0.798, -0.603, -0.422, 0.143),
                (0.976, -0.589, -0.468, 0.116),
            ],
            PEARL,
            CORAL,
        );
        if detail {
            for i in -3..=3 {
                s.cube(i as f32 * 0.037, 0.32, -0.235, 0.008, 0.003, 0.19, 0xe54922);
            }
            s.cube(0., 0.782, -0.41, 0.083, 0.118, 0.027, BLACK);
            s.cube(0., 0.784, -0.392, 0.043, 0.054, 0.012, 0x505762);
            if self.parked {
                tube(
                    s,
                    vec3(-0.102, 0.246, 0.059),
                    vec3(-0.27, 0.013, 0.153),
                    0.014,
                    BLACK,
                );
                s.cube(-0.27, 0.013, 0.153, 0.045, 0.017, 0.087, BLACK);
            }
        }
        let pivot = p.xz() + dir(yaw) * ebike::REACH;
        s.yaw = yaw + self.bars;
        s.origin = xyz(pivot - dir(s.yaw) * ebike::REACH, p.y);
        if !detail {
            tube(
                s,
                vec3(0., 0.25, -0.54),
                vec3(0., 0.634, -0.5),
                0.042,
                SHADE,
            );
        }
        wheel(s, true, self.spin, detail);
        crate_front(s, detail);
        if close {
            return;
        }
        shell(
            s,
            &[
                (0.947, -0.565, -0.459, 0.082),
                (0.98, -0.631, -0.439, 0.121),
                (1.018, -0.677, -0.424, 0.16),
                (1.086, -0.67, -0.412, 0.205),
                (1.122, -0.646, -0.419, 0.192),
                (1.142, -0.593, -0.437, 0.156),
            ],
            PEARL,
            PEARL,
        );
        s.cube(0., 1.068, -0.674, 0.188, 0.056, 0.017, BLACK);
        s.cube(0., 1.071, -0.686, 0.16, 0.034, 0.01, LENS);
        for k in [-1., 1.] {
            let base = vec3(0.167 * k, ebike::GRIP_HEIGHT, -ebike::REACH);
            tube(s, base, base + Vec3::X * k * 0.174, 0.022, BLACK);
            if detail {
                let end = base + Vec3::X * k * 0.174;
                s.ball(end, vec3(0.009, 0.022, 0.022), BLACK);
                tube(s, base, base + vec3(0.145 * k, -0.027, -0.063), 0.009, RACK);
                let mid = vec3(k * 0.207, 0.946, -0.592);
                tube(s, base, mid, 0.005, BLACK);
                tube(s, mid, vec3(k * 0.08, 0.853, -0.565), 0.005, BLACK);
            }
        }
        if detail {
            s.cube(0., 1.042, -0.411, 0.049, 0.033, 0.012, 0x7d8e99);
            s.cube(0., 1.054, -0.402, 0.034, 0.007, 0.007, LENS);
            s.cube(0., 1.144, -0.506, 0.175, 0.01, 0.121, BLACK);
            s.cube(-0.027, 1.151, -0.507, 0.081, 0.007, 0.081, PEARL);
            for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (0., 0.), (1., 0.)] {
                s.cube(
                    -0.027 + 0.023 * x,
                    1.156,
                    -0.507 + 0.023 * z,
                    0.017,
                    0.005,
                    0.017,
                    BLACK,
                );
            }
            for i in 0..3 {
                s.cube(
                    0.045,
                    1.152,
                    -0.536 + i as f32 * 0.026,
                    0.025,
                    0.004,
                    0.012,
                    0x6adea9,
                );
            }
        }
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}
