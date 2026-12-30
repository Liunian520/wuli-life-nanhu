//! Raised library base, Houde Square and its avenue frontage.
use super::*;
mod details;
mod inscription;
pub(super) mod north;

const STONE: u32 = 0xe8e7e2;
const PALE: u32 = 0xdcdcd5;
const JOINT: u32 = 0xa09e97;
const EDGE: u32 = 0xbdbeba;
pub(super) const TOP_X: f32 = 52.5;
pub(super) const PLANTER: f32 = 14.1;
pub(super) const COURT: f32 = 20.65;
const SCRIM: u32 = 0x4b652f;
const STEP_COUNT: usize = 36;
pub(crate) const STREET_Z: f32 = 79.8;
pub(crate) const SCULPTURE_SCALE: f32 = 0.72;

pub(crate) fn sculpture_pos(side: f32) -> Vec2 {
    pt(CENTER.x + side * 32.4, 78.5)
}

pub(crate) const LANTERN_LEVELS: std::ops::RangeInclusive<usize> = 1..=3;

pub(crate) fn lamp_glow(x: f32, k: f32) -> Vec3 {
    vec3(x + k * 1.02, 5.88, STREET_Z)
}

// Shared by the fixed posts and night-time halos. Local to the library.
pub(crate) fn stair_posts(side: f32) -> impl Iterator<Item = Vec3> {
    (0..5).map(move |j| {
        let distance = (j as f32 + 0.45) * 3.;
        let step = (distance * STEP_COUNT as f32 / (STAIR_END - APRON)).ceil();
        vec3(
            side * 10.57,
            step * DECK / STEP_COUNT as f32,
            STAIR_END - distance,
        )
    })
}

fn paving(s: &mut Scene, x: f32, z: f32, w: f32, d: f32, y: f32, col: u32) {
    let o = vec3(x, y, z);
    let a = Vec3::X * w * 0.5;
    let b = Vec3::Z * d * 0.5;
    s.quad([o - a - b, o + a - b, o + a + b, o - a + b], c(col), 24.);
}

fn stair(s: &mut Scene, k: f32) {
    let run = (STAIR_END - APRON) / STEP_COUNT as f32;
    let rise = DECK / STEP_COUNT as f32;
    for i in 0..STEP_COUNT {
        let z = k * (STAIR_END - run * (i as f32 + 0.5));
        let top = rise * (i + 1) as f32;
        s.cube(0., top * 0.5, z, 2. * STAIR_X, top, run, STONE);
        s.floor(
            0.,
            z + k * (run * 0.5 - 0.05),
            2. * STAIR_X,
            0.052,
            top + 0.005,
            0x9d9d97,
        );
        // Thin shadow below each stone nosing breaks up the risers at eye level.
        let q = vec3(0., top - 0.023, z + k * (run * 0.5 + 0.003));
        let u = Vec3::X * (STAIR_X * k);
        let v = Vec3::Y * 0.014;
        s.face([q - u - v, q + u - v, q + u + v, q - u + v], c(0xaaa9a3));
        if i % 6 == 0 {
            s.floor(0., z - k * 0.087, 2. * STAIR_X, 0.12, top + 0.008, 0xcacbc7);
        }
    }
    for side in [-1., 1.] {
        // Six separate stone boxes step down along each cheek of the stair.
        let w = PLANTER - STAIR_X;
        let x = side * (STAIR_X + w * 0.5);
        for n in 0..6 {
            let d = run * 6.;
            let z = k * (STAIR_END - (n as f32 + 0.5) * d);
            let h = rise * (n + 1) as f32 * 6. + 0.48;
            s.cube(x, h * 0.5, z, w, h, d, STONE);
            s.cube(x, h + 0.043, z, w + 0.035, 0.086, d + 0.03, IVORY);
            s.floor(x, z, w - 0.39, d - 0.42, h + 0.092, 0x605741);
            s.cube(x, h + 0.2, z, w - 0.61, 0.29, d - 0.65, SCRIM);
            for j in [-1., 0., 1.] {
                s.ball(
                    vec3(x + j * 0.64, h + 0.32, z),
                    vec3(0.46, 0.26, 0.81),
                    0x587033,
                );
            }
        }
        // The timber light posts stand outside the clear width used by
        // the climbing practice route at x = -10.
        for post in stair_posts(side) {
            let (x, base, z) = (post.x, post.y, post.z);
            s.cube(x, base + 2.94, k * z, 0.22, 5.88, 0.24, 0x795443);
            s.cube(x, base + 5.1, k * z, 0.235, 1.04, 0.25, 0x433a34);
            s.cube(
                x - side * 0.121,
                base + 5.1,
                k * z,
                0.032,
                0.88,
                0.15,
                LIGHT,
            );
            s.cube(x, base + 0.21, k * z, 0.29, 0.42, 0.27, FRAME);
            // Narrow metal frame on the face seen from the square.
            s.cube(x, base + 5.1, k * (z + 0.13), 0.134, 0.92, 0.016, LIGHT);
            s.cube(x, base + 5.66, k * z, 0.26, 0.055, 0.27, 0x956951);
        }
        for z in [39., 46.4] {
            s.cube(side * 13.8, DECK + 2.84, k * z, 0.23, 5.68, 0.23, 0x795443);
            s.cube(side * 13.8, DECK + 5.3, k * z, 0.24, 0.49, 0.24, LIGHT);
        }
    }
}

// Short recessed entrances separate the long runs of planted terraces.
// They terminate in fixed glazing below the public floor.
// Closed leaves on the ground floor. Only the reading lobby has a playable interior.
fn leaves(s: &mut Scene, at: Vec2, out: Vec2, pitch: f32) {
    let across = out.perp();
    let beam = |s: &mut Scene, u: f32, y: f32, w: f32, h: f32, d: f32, n| {
        let p = at + across * u + out * d;
        let dims = across.abs() * w + out.abs() * 0.064;
        s.cube(p.x, y, p.y, dims.x, h, dims.y, n);
    };
    beam(s, 0., 2.63, pitch * 4., 0.11, 0., FRAME);
    for side in [-1., 1.] {
        beam(
            s,
            side * pitch * 0.5,
            1.32,
            pitch - 0.1,
            2.52,
            0.012,
            0x395667,
        );
        beam(
            s,
            side * pitch * 0.5,
            1.51,
            pitch - 0.1,
            0.073,
            0.05,
            0x9fb6b9,
        );
        beam(s, side * 0.16, 1.17, 0.051, 0.88, 0.097, 0xd3d2c9);
    }
}

fn lower_door(s: &mut Scene, side: f32, z: f32) {
    let x = side * (TOP_X + 0.15);
    s.cube(x, 1.86, z, 0.3, 3.72, 4.16, 0x244860);
    for u in [-2.03, -1., 0., 1., 2.03] {
        s.cube(x + side * 0.18, 1.83, z + u, 0.088, 3.66, 0.077, FRAME);
    }
    leaves(s, pt(x + side * 0.225, z), Vec2::X * side, 1.);
    s.cube(x + side * 1.52, 3.87, z, 3.53, 0.21, 4.48, IVORY);
    s.cube(x + side * 2.9, 3.74, z, 0.16, 0.06, 3.72, LIGHT);
    paving(s, side * (TOP_X + 7.), z, 14., 4.6, 0.04, PALE);
}

fn terraces(s: &mut Scene, k: f32) {
    let dx = (BASE_X - TOP_X) / 5.;
    let dz = (STAIR_END - APRON) / 5.;
    for level in 0..5 {
        let r = level as f32;
        let ax = TOP_X + r * dx;
        let az = APRON + r * dz;
        let h = (5. - r) * DECK * 0.2;
        let x = k * (ax + dx * 0.5);
        for (from, to) in [(-az, -22.5), (-17.5, 17.5), (22.5, az)] {
            let z = (from + to) * 0.5;
            let d = to - from;
            s.cube(x, h * 0.5, z, dx, h, d, STONE);
            s.floor(x, z, dx - 0.4, d - 0.47, h + 0.008, 0x69563e);
            s.cube(x, h + 0.12, z, dx - 0.57, 0.26, d - 0.64, SCRIM);
            s.floor(x, z, dx - 0.57, d - 0.64, h + 0.26, 0x8cb451);
            s.cube(x + k * (dx * 0.5 + 0.02), h - 0.13, z, 0.055, 0.11, d, EDGE);
            if level == 4 {
                let count = (d / 5.7).floor() as usize;
                for j in 0..count {
                    let pz = from + d * (j as f32 + 0.5) / count as f32;
                    details::sapling(s, vec3(x, h + 0.25, pz), pz * 1.8 + k);
                }
            }
        }
        // The planting strips across the end of the building occur only
        // on the south. The north has a wall and two lower entrances.
        if k < 0. {
            continue;
        }
        for side in [-1., 1.] {
            let start = COURT;
            let w = ax + dx - start;
            let x = side * (start + w * 0.5);
            let z = k * (az + dz * 0.5);
            s.cube(x, h * 0.5, z, w, h, dz, STONE);
            s.cube(x, h - 0.13, z + k * dz * 0.5, w, 0.12, 0.075, EDGE);
            let w = if LANTERN_LEVELS.contains(&level) {
                details::lantern(s, side * (ax + dx * 0.5), h, z);
                w - dx
            } else {
                w
            };
            let x = side * (start + w * 0.5);
            s.floor(x, z, w - 0.45, dz - 0.38, h + 0.01, 0x655638);
            s.cube(x, h + 0.12, z, w - 0.6, 0.26, dz - 0.6, SCRIM);
            s.floor(x, z, w - 0.6, dz - 0.6, h + 0.26, 0x8cb451);
            if level == 4 {
                for j in 0..6 {
                    let px = side * (start + 3.4 + j as f32 * 6.4);
                    details::sapling(s, vec3(px, h + 0.25, z), px * 1.4);
                }
            }
            for j in 0..((w - 1.) / 3.2) as i32 {
                let px = side * (start + 1.81 + j as f32 * 3.2);
                let v = vec3(px, h + 0.32, z);
                for a in [0., 1.63, 2.65] {
                    let w = xyz(dir(a + j as f32), 0.) * 1.26;
                    let up = vec3(0.08, 0.46, 0.1);
                    s.quad(
                        [v - w - up, v + w - up, v + w + up, v - w + up],
                        shade(0x526f34, 1. + r * 0.038),
                        6.,
                    );
                }
            }
        }
    }
    for z in [-20., 20.] {
        lower_door(s, k, z);
    }
    // A second pair of lower doors flanks the main flight on the south.
    let span = COURT - PLANTER;
    let x = k * (COURT + PLANTER) * 0.5;
    s.cube(x, 1.81, APRON + 0.06, span, 3.62, 0.14, GLASS);
    for j in -3..=3 {
        s.cube(
            x + j as f32 * (span - 0.15) / 6.,
            1.8,
            APRON + 0.16,
            0.08,
            3.6,
            0.13,
            FRAME,
        );
    }
    leaves(s, pt(x, APRON + 0.24), Vec2::Y, (span - 0.15) / 6.);
    s.cube(x, 3.94, APRON + 1.31, span, 0.28, 2.62, STONE);
    s.cube(x, 3.76, APRON + 2.21, 5.55, 0.08, 0.11, LIGHT);
    paving(s, x, 55.8, span, 15.6, 0.047, 0xc7b69d);
    for j in [-1., 1.] {
        paving(s, x + j * (span * 0.5 - 0.6), 56., 0.16, 15., 0.052, JOINT);
    }
}

fn light_wells(s: &mut Scene, k: f32) {
    // Recessed strips under the projecting south walls and along the sides.
    for (x, z, w, d) in [(k * 27.55, 36.2, 26.8, 6.65), (k * 44.2, 0., 7.2, 65.4)] {
        s.floor(x, z, w + 0.54, d + 0.54, DECK + 0.05, 0x827866);
        s.floor(x, z, w, d, DECK + 0.064, 0x344951);
        let side = d > w;
        let n = if side { 44 } else { 18 };
        for i in 0..=n {
            let f = i as f32 / n as f32 - 0.5;
            let (px, pz, span, depth) = if side {
                (x, z + d * f, w, 0.083)
            } else {
                (x + w * f, z, 0.083, d)
            };
            s.floor(px, pz, span, depth, DECK + 0.074, 0x929e96);
            let (px, pz) = if side {
                (x + k * w * 0.5, pz)
            } else {
                (px, z + d * 0.5)
            };
            s.cube(px, DECK + 0.52, pz, 0.079, 1.04, 0.079, 0x786758);
        }
        let (gx, gz) = if side { (0.12, d) } else { (w, 0.12) };
        s.floor(x, z, gx, gz, DECK + 0.077, 0x96a59a);
        for h in [0.27, 0.65, 1.04] {
            if side {
                s.cube(x + k * w * 0.5, DECK + h, z, 0.083, 0.072, d, FRAME);
            } else {
                s.cube(x, DECK + h, z + d * 0.5, w, 0.072, 0.083, FRAME);
            }
        }
    }
}

pub(super) fn podium(s: &mut Scene) {
    s.cube(0., DECK * 0.5, 0., TOP_X * 2., DECK, APRON * 2., STONE);
    paving(s, 0., 0., 2. * TOP_X, 2. * APRON, DECK + 0.012, PALE);
    inscription::build(s);
    stair(s, 1.);
    north::build(s);
    for k in [-1., 1.] {
        terraces(s, k);
        light_wells(s, k);
        for x in [6.6, PLANTER, COURT, 41., 49.4] {
            paving(s, k * x, 0., 0.17, APRON * 2., DECK + 0.023, EDGE);
        }
        for z in [39.7, 44.1, 47.8] {
            paving(s, 0., k * z, TOP_X * 2., 0.15, DECK + 0.027, EDGE);
        }
    }
}

const COURTS: [(f32, f32); 3] = [(-59., -25.), (-16., 14.), (23., 59.)];
fn flank(k: f32) -> f32 {
    if k < 0. { -71.4 } else { 70.75 }
}
pub(crate) fn beds(out: &mut Vec<campus::Bed>) {
    for k in [-1., 1.] {
        for (a, b) in COURTS {
            out.push(campus::Bed::new(
                flank(k),
                (a + b) * 0.5,
                if k < 0. { 3.68 } else { 6.58 },
                b - a + 0.48,
            ));
        }
        out.push(campus::Bed::new(CENTER.x + k * 42.4, 70.25, 43.08, 12.58));
        out.push(campus::Bed::new(k * 36., 106.7, 51.48, 5.38));
    }
}

fn plant(s: &mut Scene, x: f32, z: f32, i: i32, r: f32) {
    s.origin.y = campus::grade(pt(x, z));
    s.scaled_tree(x, z, i, r);
    s.origin.y = 0.;
}

pub fn square(s: &mut Scene) {
    // World coordinates here. The clear central promenade lines up with
    // the library; the outer pavement stops at the existing kerbs.
    let axis = CENTER.x;
    paving(s, 2., 8.5, 151., 145., 0.016, 0xc6c6c0);
    paving(s, axis, 71.55, 41.4, 19.1, 0.024, PALE);
    for u in -4..=4 {
        paving(
            s,
            axis + u as f32 * 4.95,
            71.55,
            if u == 0 { 0.3 } else { 0.155 },
            19.1,
            0.031,
            EDGE,
        );
    }
    for z in [62.35, 66.45, 70.55, 74.65, 78.75, 80.85] {
        paving(s, axis, z, 41.4, 0.145, 0.033, EDGE);
        paving(s, axis, z - 0.2, 41.4, 0.06, 0.035, JOINT);
    }
    for k in [-1., 1.] {
        for x in [STAIR_X, PLANTER, COURT] {
            paving(s, axis + k * x, 71.55, 0.32, 19.1, 0.04, JOINT);
        }
        for z in [62.9, 80.1] {
            paving(s, axis + 5.35 * k, z, 10.55, 0.25, 0.045, JOINT);
        }
        // Side courts leave the four lower entrance axes free.
        let x = flank(k);
        for (a, b) in COURTS {
            for i in 0..4 {
                plant(
                    s,
                    x,
                    a + 4.3 + (b - a - 8.6) * i as f32 / 3.,
                    [4, 6, 0, 1][i],
                    0.82,
                );
            }
        }
        for j in 0..8 {
            let x = axis + k * (23.6 + 5.38 * j as f32);
            for (row, z) in [67.6, 73.].into_iter().enumerate() {
                plant(
                    s,
                    x + row as f32 * k * 0.82,
                    z,
                    [4, 1, 0, 7, 6, 4, 5, 1][(j + row * 3) % 8],
                    if row == 0 { 0.69 } else { 0.78 },
                );
            }
        }
        for j in [0, 1, 2] {
            let x = axis + k * (28. + 14.4 * j as f32);
            s.wall(x, 77., 2.95, 0.76);
            for dx in [-1.17, 1.17] {
                s.cube(x + dx, 0.22, 77., 0.24, 0.44, 0.63, 0x897d6d);
            }
            for dz in [-0.24, 0., 0.24] {
                s.cube(x, 0.46, 77. + dz, 2.95, 0.092, 0.205, 0x795443);
            }
        }
        for j in 0..3 {
            let x = axis + k * (12.6 + j as f32 * 24.);
            details::street_lamp(s, x);
        }
        // Scenery draws the campus art props. Their pedestals now sit by the
        // benches instead of obstructing both recessed south entrances.
        let p = sculpture_pos(k);
        let w = 2.85 * SCULPTURE_SCALE;
        let h = 0.9 * SCULPTURE_SCALE;
        s.wall(p.x, p.y, w, w);
        s.collider(xyz(p, campus::grade(p) + h * 0.5), vec3(w, h, w));
        // Opposite verge along Ligong Avenue, with a break on the axis for
        // players approaching from the lawn.
        for i in 0..8 {
            let x = k * (13.5 + i as f32 * 6.37);
            plant(s, x, 106.7, [6, 4, 1, 4][i % 4], 0.71);
        }
    }
}
