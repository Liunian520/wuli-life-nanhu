//! Rescue helicopter, in metres relative to the winch fairlead. The nose
//! faces +Z. The open door, hoist and tail rotor are on the +X side.
use super::*;

const TEAL: u32 = 0x12636b;
const DEEP: u32 = 0x123d46;
const PAINT: u32 = 0xf67b24;
const GOLDEN: u32 = 0xffbd38;
const IVORY: u32 = 0xf6f0d9;
const METAL: u32 = 0x97a7a9;
const BOOT: u32 = 0x233139;
const CANOPY: u32 = 0x153144;
const HOIST: f32 = 1.85;

fn p(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(x - HOIST, y, z)
}

// Flush circular lens, hub or access cover.
fn disc(s: &mut Scene, at: Vec3, normal: Vec3, r: f32, color: u32, kind: f32) {
    let u = normal.any_orthonormal_vector() * r;
    let v = normal.cross(u);
    let edge = |i: i32| {
        let a = i as f32 * TAU / 12.;
        at + u * a.cos() + v * a.sin()
    };
    for i in (0..12).step_by(2) {
        s.quad([at, edge(i), edge(i + 1), edge(i + 2)], c(color), kind);
    }
}

fn plate(s: &mut Scene, corners: [Vec3; 4], half: Vec3, color: u32) {
    s.face(corners.map(|q| q + half), c(color));
    s.face(corners.map(|q| q - half), shade(color, 0.82));
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        s.face([a - half, b - half, b + half, a + half], shade(color, 0.66));
    }
}

fn fuselage(s: &mut Scene) {
    // Station, half-beam, keel and roof. The two flat-sided central
    // sections match the rails and sill of the sliding cabin door.
    let sections = [
        [-3.66, 0.29, -0.66, -0.01],
        [-3.11, 0.61, -1.02, 0.08],
        [-2.44, 0.92, -1.59, 0.19],
        [-1.59, 1.10, -1.90, 0.24],
        [-0.88, 1.14, -1.98, 0.24],
        [0.78, 1.14, -1.98, 0.24],
        [0.91, 1.14, -1.98, 0.24],
        [1.83, 1.11, -1.95, 0.20],
        [1.97, 1.09, -1.91, 0.15],
        [2.43, 1.01, -1.82, -0.03],
        [2.88, 0.86, -1.68, -0.33],
        [3.19, 0.56, -1.49, -0.71],
        [3.36, 0.21, -1.32, -0.98],
        [3.40, 0.04, -1.23, -1.12],
    ];
    for side in [-1., 1.] {
        let section = |[z, w, floor, roof]: [f32; 4]| {
            let at = |x, h| p(x * w * side, floor + (roof - floor) * h, z);
            [
                at(0., 0.),
                at(0.61, 0.013),
                at(0.90, 0.08),
                at(1., 0.17),
                at(1., 0.235),
                at(1., 0.34),
                at(1., 0.385),
                at(1., 0.76),
                at(0.96, 0.91),
                at(0.69, 0.98),
                at(0., 1.),
            ]
        };
        for (i, pair) in sections.windows(2).enumerate() {
            let a = section(pair[0]);
            let b = section(pair[1]);
            for j in 0..10 {
                if side > 0. && i == 4 && (3..8).contains(&j) {
                    continue;
                }
                let side_glass = matches!(i, 4 | 6) && (6..8).contains(&j);
                let windshield = (8..=11).contains(&i) && j >= 6;
                let (color, kind) = if side_glass || windshield {
                    (if j == 6 { CANOPY } else { 0x234256 }, 12.)
                } else {
                    let color = match j {
                        0..=1 => DEEP,
                        2 => {
                            if i > 8 {
                                PAINT
                            } else {
                                DEEP
                            }
                        }
                        4 => PAINT,
                        5 => IVORY,
                        8..=9 if i < 8 => GOLDEN,
                        _ if i > 11 => PAINT,
                        _ => TEAL,
                    };
                    (color, 11.)
                };
                s.quad([a[j], b[j], b[j + 1], a[j + 1]], c(color), kind);
            }
            if (8..=11).contains(&i) {
                // Centre glazing seam and paired swept wipers.
                if side > 0. {
                    s.rod(a[10], b[10], 0.034, 0.034, BOOT, 5);
                }
                s.rod(a[6], b[6], 0.026, 0.026, BOOT, 5);
                if i == 10 {
                    s.rod(
                        b[9] + Vec3::Y * 0.031,
                        a[9] + Vec3::Y * 0.04,
                        0.017,
                        0.017,
                        BOOT,
                        4,
                    );
                }
            }
            if matches!(i, 6 | 8) {
                let mut q = a[3];
                for &corner in &a[4..=8] {
                    s.rod(q, corner, 0.026, 0.026, BOOT, 4);
                    q = corner;
                }
            }
        }
        for i in [0, sections.len() - 1] {
            let end = section(sections[i]);
            let center = end[0].lerp(end[10], 0.5);
            for j in (0..10).step_by(2) {
                s.face([center, end[j], end[j + 1], end[j + 2]], c(DEEP));
            }
        }
        let x = 1.16 * side - HOIST;
        s.cube(x, -1.05, 1.11, 0.065, 0.055, 0.24, BOOT);
        s.cube(x + 0.032 * side, -1.03, 1.11, 0.027, 0.035, 0.17, METAL);
    }
}

fn cabin(s: &mut Scene) {
    // A real recess keeps the doorway legible from the ground as well
    // as in the opening aerial shot.
    s.cube(-HOIST, -1.63, -0.05, 2.30, 0.07, 1.69, BOOT);
    s.cube(-HOIST, 0.056, -0.05, 2.20, 0.055, 1.70, DEEP);
    s.cube(-1.04 - HOIST, -0.78, -0.05, 0.04, 1.65, 1.67, BOOT);
    for z in [-0.88, 0.78] {
        s.cube(-HOIST, -0.78, z, 2.19, 1.65, 0.052, 0x294149);
        s.cube(1.13 - HOIST, -0.79, z, 0.097, 1.69, 0.088, DEEP);
        s.rod(
            p(1.20, -1.37, z),
            p(1.20, -0.59, z),
            0.033,
            0.033,
            GOLDEN,
            6,
        );
        for y in [-1.37, -0.59] {
            s.rod(p(1.12, y, z), p(1.20, y, z), 0.039, 0.039, METAL, 5);
        }
    }
    for z in [-0.45, 0.35] {
        s.cube(-0.62 - HOIST, -1.37, z, 0.40, 0.45, 0.44, DEEP);
        s.cube(-0.53 - HOIST, -1.13, z, 0.63, 0.15, 0.57, 0x405765);
        s.cube(-0.83 - HOIST, -0.77, z, 0.14, 0.78, 0.57, 0x405765);
        s.cube(-0.83 - HOIST, -0.27, z, 0.15, 0.18, 0.34, BOOT);
        for k in [-1., 1.] {
            s.rod(
                p(-0.74, -0.43, z + k * 0.2),
                p(-0.69, -1.03, z),
                0.034,
                0.034,
                PAINT,
                4,
            );
        }
        s.cube(-0.68 - HOIST, -1.01, z, 0.064, 0.10, 0.11, METAL);
    }
    // Door slid aft on two rails, with a bevelled window and rescue insignia.
    for y in [-1.58, 0.035] {
        s.cube(1.16 - HOIST, y, -0.85, 0.13, 0.063, 3.32, METAL);
    }
    let x = 1.235 - HOIST;
    s.cube(x, -0.77, -1.71, 0.087, 1.55, 1.56, TEAL);
    s.cube(x + 0.05, -1.32, -1.71, 0.023, 0.23, 1.56, PAINT);
    s.cube(x + 0.05, -1.16, -1.71, 0.023, 0.068, 1.56, IVORY);
    let center = vec3(x + 0.051, -0.49, -1.71);
    for (w, h, offset, color, kind) in
        [(0.64, 0.40, 0., BOOT, 0.), (0.60, 0.36, 0.012, CANOPY, 12.)]
    {
        let a = center + Vec3::X * offset;
        let v = Vec3::Y * h;
        let u = Vec3::Z * w;
        let rim = [
            a - u + v * 0.75,
            a - u * 0.85 + v,
            a + u * 0.85 + v,
            a + u + v * 0.75,
        ];
        s.quad(rim, c(color), kind);
        s.quad([rim[0], rim[3], a + u - v, a - u - v], c(color), kind);
    }
    disc(s, vec3(x + 0.075, -1.115, -1.71), Vec3::X, 0.31, PAINT, 0.);
    for (w, h) in [(0.136, 0.43), (0.43, 0.136)] {
        s.cube(x + 0.087, -1.115, -1.71, 0.02, h, w, IVORY);
    }
    for z in [-2.38, -1.04] {
        for y in [-1.48, -0.085] {
            s.cube(x + 0.05, y, z, 0.066, 0.105, 0.14, BOOT);
            s.rod(
                vec3(x + 0.093, y - 0.061, z),
                vec3(x + 0.093, y + 0.061, z),
                0.026,
                0.026,
                METAL,
                5,
            );
        }
    }
    s.cube(x + 0.074, -1., -1.08, 0.051, 0.056, 0.22, METAL);
    s.cube(1.22 - HOIST, -1.605, -0.05, 0.19, 0.091, 1.58, GOLDEN);
}

fn gear(s: &mut Scene) {
    for side in [-1., 1.] {
        // Twin fairings with intake screens, heat shields and exhausts.
        let x = side * 0.46;
        for (a, b, r, end, n) in [
            (0.48, -0.04, 0.23, 0.39, TEAL),
            (-0.04, -1.82, 0.39, 0.35, TEAL),
            (-1.82, -2.28, 0.35, 0.24, DEEP),
            (-2.28, -2.55, 0.217, 0.20, METAL),
        ] {
            s.rod(p(x, 0.30, a), p(x, 0.30, b), r, end, n, 10);
        }
        disc(s, p(x, 0.30, 0.481), Vec3::Z, 0.23, BOOT, 0.);
        disc(s, p(x, 0.30, -2.56), -Vec3::Z, 0.19, 0x1b2529, 0.);
        for i in 0..6 {
            s.cube(
                side * 0.827 - HOIST,
                0.356,
                -1.10 - i as f32 * 0.11,
                0.035,
                0.16,
                0.049,
                BOOT,
            );
        }
        // Skid tubes run clear of the cable. The nose bends upwards in
        // two short sections, with a yellow cap and replaceable wear pads.
        let x = side * 1.235;
        for z in [-1.39, 1.19] {
            let ankle = p(x, -2.46, z);
            s.rod(p(side * 0.75, -1.80, z), ankle, 0.089, 0.071, DEEP, 7);
            s.rod(
                p(side * 0.87, -1.85, z - 0.43),
                ankle,
                0.048,
                0.046,
                METAL,
                5,
            );
            s.cube(x - HOIST, -2.485, z, 0.19, 0.16, 0.34, BOOT);
        }
        for (a, b, color) in [
            ((-2.32, -2.46), (-2.05, -2.46), GOLDEN),
            ((-2.05, -2.46), (1.98, -2.46), DEEP),
            ((1.98, -2.46), (2.28, -2.39), DEEP),
            ((2.28, -2.39), (2.49, -2.21), GOLDEN),
        ] {
            s.rod(p(x, a.1, a.0), p(x, b.1, b.0), 0.078, 0.078, color, 7);
        }
    }
    // Gimballed searchlight below the cockpit.
    let lamp = p(0.40, -1.92, 2.34);
    let beam = vec3(0.14, -0.61, 0.78).normalize();
    s.cube(0.40 - HOIST, -1.79, 2.34, 0.25, 0.32, 0.28, METAL);
    s.rod(
        lamp - 0.15 * beam,
        lamp + 0.17 * beam,
        0.15,
        0.215,
        BOOT,
        10,
    );
    disc(s, lamp + 0.172 * beam, beam, 0.198, METAL, 0.);
    disc(s, lamp + 0.182 * beam, beam, 0.163, IVORY, 15.);
    // Hoist support, winding drum, pulley and guide above the rope origin.
    for z in [-0.21, 0.21] {
        s.rod(
            p(0.71, 0.21, z * 2.),
            p(1.69, 0.245, z),
            0.053,
            0.042,
            BOOT,
            6,
        );
        s.rod(
            p(1.04, 0.045, z * 2.),
            p(1.69, 0.245, z),
            0.034,
            0.034,
            METAL,
            5,
        );
    }
    s.rod(
        p(1.61, 0.22, -0.24),
        p(1.61, 0.22, 0.24),
        0.18,
        0.18,
        PAINT,
        10,
    );
    for side in [-1., 1.] {
        let normal = Vec3::Z * side;
        let hub = p(1.61, 0.22, 0.242 * side);
        disc(s, hub, normal, 0.18, GOLDEN, 0.);
        disc(s, hub + normal * 0.01, normal, 0.08, BOOT, 0.);
    }
    s.cube(-0.044, 0.178, 0., 0.20, 0.165, 0.20, BOOT);
    s.rod(Vec3::Y * 0.13, Vec3::ZERO, 0.066, 0.052, METAL, 7);
}

fn tail(s: &mut Scene, time: f32) {
    let root = p(0., -0.32, -3.16);
    let end = p(0., 0.177, -7.83);
    let mut prev = 0.;
    for (next, color) in [
        (0.30, TEAL),
        (0.36, IVORY),
        (0.42, PAINT),
        (0.48, IVORY),
        (0.73, TEAL),
        (0.94, PAINT),
        (1., DEEP),
    ] {
        let radius = |t: f32| 0.42 - 0.268 * t;
        s.rod(
            root.lerp(end, prev),
            root.lerp(end, next),
            radius(prev),
            radius(next),
            color,
            10,
        );
        prev = next;
    }
    let fin = |y: f32, back: bool| {
        let t = (y + 0.58) / 2.25;
        p(
            0.,
            y,
            if back {
                -7.76 - 0.66 * t
            } else {
                -6.87 - 1.02 * t
            },
        )
    };
    for (a, b, color) in [
        (-0.58, 0., DEEP),
        (0., 1.06, TEAL),
        (1.06, 1.23, IVORY),
        (1.23, 1.67, PAINT),
    ] {
        plate(
            s,
            [fin(a, false), fin(a, true), fin(b, true), fin(b, false)],
            Vec3::X * 0.081,
            color,
        );
    }
    for side in [-1., 1.] {
        let wing = |x: f32, rear: bool| {
            p(
                side * x,
                0.019 + x * 0.10,
                if rear {
                    -6.74 - x * 0.05
                } else {
                    -6.04 - x * 0.24
                },
            )
        };
        for (a, b, n) in [(0., 1.36, TEAL), (1.36, 1.53, GOLDEN)] {
            plate(
                s,
                [wing(a, true), wing(a, false), wing(b, false), wing(b, true)],
                Vec3::Y * 0.042,
                n,
            );
        }
        let tip = wing(1.53, true);
        disc(
            s,
            tip,
            Vec3::X * side,
            0.075,
            if side > 0. { 0x57ebb4 } else { 0xff4544 },
            32.,
        );
    }
    let beacon = if (time * 6.).sin() > 0.4 {
        0xff5332
    } else {
        0x811e15
    };
    s.cube(-HOIST, 1.713, -8.20, 0.13, 0.092, 0.14, beacon);
    let hub = p(0.35, 0.38, -7.72);
    s.rod(hub - Vec3::X * 0.35, hub, 0.149, 0.099, BOOT, 8);
    for i in 0..4 {
        let a = i as f32 * TAU / 4. - time * 63.;
        let radial = vec3(0., a.cos(), a.sin());
        let chord = Vec3::X.cross(radial) * 0.067;
        for (a, b, n) in [
            (0.06, 0.64, BOOT),
            (0.64, 0.74, IVORY),
            (0.74, 0.845, PAINT),
        ] {
            let (u, v) = (hub + a * radial, hub + b * radial);
            s.face([u - chord, u + chord, v + chord, v - chord], c(n));
        }
    }
    disc(s, hub + Vec3::X * 0.01, Vec3::X, 0.103, GOLDEN, 0.);
}

fn rotor(s: &mut Scene, time: f32) {
    let hub = p(0., 1.13, -0.25);
    let axis = |h| hub + Vec3::Y * h;
    s.rod(axis(-0.96), axis(-0.49), 0.55, 0.29, DEEP, 10);
    s.rod(axis(-0.50), hub, 0.13, 0.099, METAL, 8);
    s.rod(axis(-0.34), axis(-0.26), 0.29, 0.29, BOOT, 10);
    s.rod(axis(-0.09), axis(0.09), 0.22, 0.163, METAL, 10);
    disc(s, axis(0.09), Vec3::Y, 0.17, GOLDEN, 0.);
    for i in 0..4 {
        let a = time * 27. + i as f32 * TAU / 4.;
        let radial = vec3(a.sin(), 0., a.cos());
        let across = Vec3::Y.cross(radial);
        s.rod(hub, hub + radial * 0.78, 0.086, 0.057, BOOT, 6);
        s.rod(
            axis(-0.29) + radial * 0.22,
            hub + radial * 0.51,
            0.031,
            0.031,
            METAL,
            5,
        );
        // Slight coning and swept tips keep the airfoils readable from below.
        let edge = |r: f32, side: f32| {
            hub + radial * r
                + Vec3::Y * (0.035 * r + side * 0.014)
                + across * (side * 0.15 - (r - 4.62).max(0.) * 0.31)
        };
        for (a, b, n) in [
            (0.62, 0.96, METAL),
            (0.96, 4.62, BOOT),
            (4.62, 4.86, IVORY),
            (4.86, 5.36, GOLDEN),
        ] {
            plate(
                s,
                [edge(a, -1.), edge(b, -1.), edge(b, 1.), edge(a, 1.)],
                Vec3::Y * 0.025,
                n,
            );
        }
    }
}

pub(super) fn draw(s: &mut Scene, hook: Vec3, yaw: f32, time: f32) {
    let previous = (s.origin, s.yaw);
    s.origin = hook;
    s.yaw = yaw;
    fuselage(s);
    cabin(s);
    gear(s);
    tail(s, time);
    rotor(s, time);
    (s.origin, s.yaw) = previous;
}
