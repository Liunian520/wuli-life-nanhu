//! Ground-level landmarks traced from public campus photographs. Heights and
//! offsets are visual estimates. See docs/SURVEY.md for the separate sources.
use super::*;
use std::f32::consts::FRAC_PI_2;

const GRANITE: u32 = 0x30303a;
const BRASS: u32 = 0xffcb23;
const SCHOOL: Vec2 = Vec2::new(-187., 68.);
const ARCH: Vec2 = Vec2::new(-157., 68.);
const RISE: Vec2 = Vec2::new(159., 257.);

// Consecutive static scenery quads share a cross-section. Sampling once
// per station keeps the emitted vertices, colors and face order unchanged.
fn adjacent_sections<T: Copy>(
    segments: usize,
    mut sample: impl FnMut(usize) -> T,
) -> impl Iterator<Item = (T, T)> {
    let first = (segments > 0).then(|| sample(0));
    (1..=segments).scan(first, move |previous, i| {
        let next = sample(i);
        Some((previous.replace(next)?, next))
    })
}

fn stone_section(rim: &[(f32, f32)], mid: Vec2, depth: f32, i: usize) -> [Vec3; 4] {
    let p = Vec2::from(rim[i % rim.len()]);
    let d = p - mid;
    let chi = (p.x * 8.3 + p.y * 19.6).sin();
    let q = |scale: f32, z: f32| (mid + d * scale).extend(z * depth);
    [
        q(0.87 + chi * 0.025, 1.),
        q(1., 0.52 + chi * 0.25),
        q(0.98 - chi * 0.05, -0.35),
        q(0.72 + chi * 0.13, -1.),
    ]
}

// An asymmetric sawn face, a chipped shoulder, and a tapering rough back.
// Keep the centre planar so strokes do not float over the bevels.
fn stone(s: &mut Scene, rim: &[(f32, f32)], mid: Vec2, depth: f32, colors: [u32; 4]) {
    let sections = adjacent_sections(rim.len(), |i| stone_section(rim, mid, depth, i));
    stone_faces(s, sections, mid, depth, colors);
}

fn stone_faces(
    s: &mut Scene,
    sections: impl Iterator<Item = ([Vec3; 4], [Vec3; 4])>,
    mid: Vec2,
    depth: f32,
    colors: [u32; 4],
) {
    let mut rng = Seed(613);
    for (a, b) in sections {
        let hub = mid.extend(depth);
        s.face(
            [hub, a[0], b[0], hub],
            shade(colors[0], 0.96 + 0.06 * rng.unit()),
        );
        for k in 0..3 {
            let q = (a[k] + a[k + 1] + b[k] + b[k + 1]) * 0.25;
            let bevel = [a[k], a[k + 1], b[k + 1], b[k]];
            for j in 0..4 {
                s.face(
                    [q, bevel[j], bevel[(j + 1) % 4], q],
                    shade(colors[1 + k], 0.78 + 0.27 * rng.unit()),
                );
            }
        }
        let back = mid.extend(-depth);
        s.face(
            [back, b[3], a[3], back],
            shade(colors[3], 0.85 + rng.unit() * 0.13),
        );
    }
}

fn vein_section(points: &[(f32, f32)], z: f32, width: f32, i: usize) -> [Vec3; 2] {
    let n = points.len() - 1;
    let a = Vec2::from(points[i]);
    let v = (Vec2::from(points[(i + 1).min(n)]) - Vec2::from(points[i.saturating_sub(1)]))
        .normalize()
        .perp();
    let d = v * width * (PI * i as f32 / n as f32).sin();
    [(a - d).extend(z), (a + d).extend(z)]
}

// Variable-width streaks cut across the grain, never over the writing.
fn vein(s: &mut Scene, points: &[(f32, f32)], z: f32, width: f32, color: u32) {
    if points.len() < 2 {
        return;
    }
    for ([a, b], [u, v]) in
        adjacent_sections(points.len() - 1, |i| vein_section(points, z, width, i))
    {
        s.face([a, u, v, b], c(color));
    }
}

pub(crate) fn management(s: &mut Scene) {
    // On the glass above the porch, not on the parapet.
    for (i, ch) in ["管", "理", "学", "院"].into_iter().enumerate() {
        let x = -172. + (i as f32 - 1.5) * 5.45;
        for dx in [-0.78, 0.78] {
            s.cube(x + dx, 10.67, 59.08, 0.066, 2.84, 0.085, 0x6e756e);
        }
        s.lettering(ch, vec3(x + 0.045, 10.96, 59.14), 2.89, 3.48, 0x8d541b);
        s.lettering(ch, vec3(x, 11.02, 59.19), 2.89, 3.48, BRASS);
    }
    s.cube(-172., 9.4, 59.08, 20.1, 0.09, 0.16, 0xa8a99e);
    for x in [-4.88, 0., 4.88] {
        s.cube(-172. + x, 1.77, 55.22, 0.073, 2.84, 0.11, 0x968066);
    }
    for i in -3..3 {
        let x = -172. + (i as f32 + 0.5) * 1.62;
        s.cube(x, 1.72, 55.175, 1.55, 2.7, 0.104, 0x203b44);
        s.cube(x, 1.34, 55.236, 1.55, 0.075, 0.032, 0xa48a62);
        s.cube(x, 0.44, 55.236, 1.55, 0.142, 0.034, 0x655642);
        let dx = if i % 2 == 0 { -0.63 } else { 0.63 };
        s.cube(x + dx, 1.63, 55.28, 0.037, 1.1, 0.085, 0xc6ae7f);
    }
    s.cube(-172., 3.11, 55.24, 9.84, 0.092, 0.09, 0x9c8568);
    // Fine curtain-wall bars, two round front columns and the black LED band.
    for i in -6..=6 {
        s.cube(
            -172. + i as f32 * 1.59,
            6.22,
            59.78,
            0.062,
            3.68,
            0.12,
            0x2e4a55,
        );
    }
    s.cube(-172., 4.79, 59.95, 21.4, 0.89, 0.22, 0x242930);
    for sign in [-1., 1.] {
        s.cube(-172. + sign * 5.5, 2.25, 59.03, 0.75, 3.86, 0.12, 0xece8d6);
        s.rod(
            vec3(-172. + sign * 8.5, 0., 58.6),
            vec3(-172. + sign * 8.5, 4.12, 58.6),
            0.56,
            0.56,
            0xf2ebd3,
            16,
        );
        for dx in [1.62, 3.25, 4.88] {
            s.cube(-172. + dx * sign, 1.65, 55.18, 0.067, 3.32, 0.13, 0x897d65);
        }
        let x = -172. + sign * 15.;
        s.floor(x, 68., 13., 5.3, 0.047, 0x9da75c);
        s.cube(x, 0.067, 70.67, 13.26, 0.14, 0.17, 0xd5cfc2);
        for side in [-1., 1.] {
            s.cube(x + side * 6.53, 0.067, 68., 0.18, 0.14, 5.33, 0xd5cfc2);
        }
        s.scaled_tree(
            -172. + sign * 10.6,
            64.7,
            if sign < 0. { 19 } else { 46 },
            0.74,
        );
    }
    for i in 0..3 {
        s.cube(
            -172.,
            0.06 + i as f32 * 0.12,
            60. - i as f32 * 0.49,
            18.8,
            0.12,
            0.51,
            0xc8c5bb,
        );
    }
    s.cube(-172., 0.18, 56.91, 18.8, 0.36, 3.74, 0xd5d0bf);
    s.origin = xyz(SCHOOL, 0.);
    s.wall(SCHOOL.x, SCHOOL.y, 8.94, 1.71);
    s.collider(vec3(0., 1.09, 0.), vec3(8.94, 2.19, 1.71));
    s.collider(vec3(0.5, 2.74, 0.), vec3(4.6, 1.14, 1.18));
    stone(
        s,
        &[
            (-4.87, 0.03),
            (-4.81, 0.48),
            (-4.22, 1.06),
            (-3.27, 1.53),
            (-2.18, 2.46),
            (-1.25, 2.78),
            (-0.35, 3.35),
            (0.67, 3.57),
            (1.32, 3.22),
            (2.28, 3.10),
            (3.33, 2.87),
            (3.86, 2.63),
            (4.2, 1.86),
            (4.7, 1.43),
            (4.81, 0.8),
            (4.37, 0.09),
            (1.2, 0.),
            (-1.7, 0.),
        ],
        pt(0.45, 1.48),
        0.95,
        [0xffdfad, 0xf6cd95, 0xd3a276, 0xbd8e65],
    );
    for (i, line) in [
        &[
            (-3.62, 0.62),
            (-2.47, 1.29),
            (-1.84, 1.36),
            (-0.44, 2.12),
            (0.52, 3.09),
        ][..],
        &[
            (-2.25, 0.33),
            (-1.84, 0.85),
            (-0.67, 1.48),
            (0.78, 2.6),
            (1.53, 2.89),
        ],
        &[
            (-1.67, 0.55),
            (-0.21, 0.97),
            (0.77, 1.63),
            (1.68, 2.38),
            (2.37, 2.62),
        ],
        &[(1.82, 0.32), (2.37, 0.85), (2.76, 1.51), (3.58, 2.06)],
    ]
    .into_iter()
    .enumerate()
    {
        vein(
            s,
            line,
            0.955,
            0.09,
            [0xf2c18d, 0xffedc8, 0xf4cd99, 0xffefd0][i],
        );
    }
    s.lettering("管理学院", vec3(1.04, 1.45, 0.99), 4.48, 1.28, 0xc5150a);
    s.lettering(
        "SCHOOL OF MANAGEMENT",
        vec3(1.04, 0.72, 0.99),
        4.54,
        0.46,
        0xbb2014,
    );
    s.origin = xyz(ARCH, 0.);
    rainbow(s);
    s.origin = Vec3::ZERO;
}

// The four overlapping bands turn back independently at the feet.
fn rainbow(s: &mut Scene) {
    s.wall(ARCH.x, ARCH.y, 10.1, 1.44);
    s.cube(0., 0.38, 0., 10.1, 0.74, 1.44, GRANITE);
    s.cube(0., 0.77, 0., 10.14, 0.08, 1.51, 0x474853);
    for (i, (offset, radius, rise, tint)) in [
        (0., 4.76, 3.54, 0xc72117),
        (0.28, 4.22, 2.94, 0xffcb0d),
        (0.61, 3.69, 2.32, 0x119447),
        (0.88, 3.13, 1.72, 0x1954b0),
    ]
    .into_iter()
    .enumerate()
    {
        let section = |j: usize| {
            let a = PI * j as f32 / 24.;
            let q = |k: f32, z: f32| {
                vec3(
                    offset + (radius - k) * a.cos(),
                    0.8 + (rise - k) * a.sin(),
                    z + i as f32 * 0.09,
                )
            };
            [q(0., 0.26), q(0.86, 0.26), q(0.86, -0.26), q(0., -0.26)]
        };
        for j in 0..24 {
            let a = section(j);
            let b = section(j + 1);
            for (k, f) in [1., 0.58, 0.76, 0.9].into_iter().enumerate() {
                let l = (k + 1) % 4;
                s.face([a[k], b[k], b[l], a[l]], shade(tint, f));
            }
        }
    }
    s.collider(vec3(0., 1.86, 0.), vec3(8.42, 2.3, 0.96));
    s.collider(vec3(0., 3.56, 0.), vec3(5.8, 1.12, 0.82));
    for (text, x, y) in [("新时代", -0.82, 3.15), ("新管理", 0.94, 1.76)] {
        s.lettering(text, vec3(x + 0.07, y - 0.08, 0.61), 4.46, 1.85, 0x49485b);
        s.lettering(text, vec3(x, y, 0.69), 4.46, 1.85, 0xfffdfa);
    }
}

#[derive(Clone, Copy)]
pub(super) enum Island {
    West,
    East,
    North,
    Southwest,
}

// The two flower roundabouts have separate radial profiles. Rings use
// the same polar contour for their foliage, border and collision segments.
fn border(s: &mut Scene, r: f32, w: f32, h: f32, tint: u32, petals: usize) {
    let count = if petals > 0 { petals * 12 } else { 48 };
    let offset = |a: f32| {
        r + if petals > 0 {
            w * 0.29 * ((a * petals as f32).cos() + 1.)
        } else {
            0.
        }
    };
    let edge = |a: f32| {
        let d = dir(a);
        let p = offset(a);
        let h = h * (0.975 + 0.025 * (a * 31.).cos());
        [
            xyz(d * (p - w), 0.065),
            xyz(d * (p - w), h * 0.68),
            xyz(d * (p - w * 0.8), h),
            xyz(d * (p - w * 0.21), h),
            xyz(d * p, h * 0.72),
            xyz(d * p, 0.065),
        ]
    };
    let mut rng = Seed(1024);
    for i in 0..count {
        let ang = |i: usize| TAU * i as f32 / count as f32;
        let u = edge(ang(i));
        let v = edge(ang(i + 1));
        for (k, f) in [0.61, 0.87, 1., 0.89, 0.68].into_iter().enumerate() {
            s.face(
                [u[k], u[k + 1], v[k + 1], v[k]],
                shade(tint, f * (0.88 + 0.18 * rng.unit())),
            );
        }
        let a = ang(i) + PI / count as f32;
        let x = dir(a) * (offset(a) - w * 0.5);
        s.yaw = a;
        s.collider(
            vec3(0., h * 0.5, -x.length()),
            vec3(2. * PI * r / count as f32, h, w),
        );
        s.yaw = 0.;
        for j in 0..3 {
            let p = x
                + dir(a) * (rng.unit() - 0.5) * w * 0.66
                + dir(a).perp() * ((j as f32 - 1.) * r / count as f32 * 1.9);
            let y = h * (0.958 + 0.087 * rng.unit());
            let b = xyz(p, y);
            let d = vec3(0.12, 0., 0.08);
            let e = vec3(-0.08, 0.11, 0.12);
            s.face(
                [b - d, b + e, b + d, b - e],
                shade(tint, 0.68 + rng.unit() * 0.64),
            );
        }
    }
}
// Blue circular arrows on the lawn, facing traffic arriving from the north.
fn east_roundabout_sign(s: &mut Scene, inner: f32) {
    let base = vec3(-1.28, 0.055, -inner + 0.89);
    let center = base + Vec3::Y * 1.97;
    s.rod(base, center, 0.041, 0.041, 0xb0b5b8, 7);
    s.rod(center, center - Vec3::Z * 0.05, 0.41, 0.41, 0xd4d6cf, 24);
    let point = |a: f32, r: f32, d: f32| center + vec3(-a.cos() * r, a.sin() * r, d);
    for i in 0..24 {
        let a = i as f32 * TAU / 24.;
        let b = (i + 1) as f32 * TAU / 24.;
        for (d, col) in [(-0.05, 0x2154a9), (0., 0x9b9f9e)] {
            let m = point(0., 0., d);
            s.face([m, point(a, 0.41, d), point(b, 0.41, d), m], c(col));
        }
    }
    let white = c(0xf5f5ed);
    let ink = |a, r| point(a, r, -0.058);
    for i in 0..3 {
        let start = i as f32 * TAU / 3. + 0.31;
        for j in 0..6 {
            let a = start + j as f32 * 0.22;
            let b = a + 0.22;
            s.face(
                [ink(a, 0.215), ink(a, 0.295), ink(b, 0.295), ink(b, 0.215)],
                white,
            );
        }
        let a = start + 1.315;
        let tip = ink(a + 0.47, 0.255);
        s.face([ink(a, 0.147), ink(a, 0.355), tip, tip], white);
    }
}

pub(super) fn island(s: &mut Scene, p: Vec2, inner: f32, bed: Island) {
    s.origin = xyz(p, 0.);
    match bed {
        Island::West => {
            s.origin = Vec3::Y * grade(p);
            s.tree(p.x, p.y, 26);
            s.origin = xyz(p, 0.);
            border(s, inner - 0.4, 0.69, 0.44, 0x45602e, 0);
        }
        Island::East => {
            east_roundabout_sign(s, inner);
            // Boxue East: low variegated hedge, a dark bed and a clipped
            // multi-tier crown. Leave the outer lawn around the planting.
            border(s, inner * 0.68, 0.83, 0.46, 0x9cac3b, 6);
            border(s, inner * 0.43, 0.96, 0.63, 0x537333, 0);
            border(s, inner * 0.30, 1.13, 0.76, 0x62323e, 0);
            for i in 0..6 {
                let q = dir(i as f32 * TAU / 6.) * (inner * 0.27);
                s.clipped_crown(xyz(q, 1.13), vec3(0.97, 0.87, 0.97), 0x506d2a);
            }
            s.rod(Vec3::ZERO, Vec3::Y * 4.13, 0.155, 0.057, 0x655044, 7);
            for (i, h) in [1.64, 2.47, 3.4, 4.34].into_iter().enumerate() {
                let r = 1.39 - i as f32 * 0.205;
                let q = xyz(dir(i as f32 * 2.4) * 0.49, h);
                s.rod(Vec3::Y * (h - 0.73), q, 0.085, 0.047, 0x635047, 6);
                s.clipped_crown(q, vec3(r, 0.32, r), 0x405d27);
            }
        }
        Island::North => {
            let r = inner * 0.52;
            let w = r * 0.24;
            border(s, r, w, 0.61, 0x863946, 8);
            border(s, r * 0.74, r * 0.18, 0.84, 0x537930, 0);
            border(s, r * 0.55, r * 0.14, 1.04, 0x652a3a, 0);
            s.oval(0., 0.97, 0., r * 0.417, r * 0.417, 0x43572c);
            s.collider(vec3(0., 0.48, 0.), vec3(r * 0.73, 0.96, r * 0.73));
            let mut rng = Seed(3535);
            for j in 0..86 {
                let k = (j as f32 / 86.).sqrt();
                let d = dir(j as f32 * 2.39996) * k * r * 0.378;
                let center = xyz(d, 1.02 + (1. - k * k) * 0.32);
                let tint = [0xcf4230, 0xe45a32, 0xb92f27, 0xe29a36][j % 4];
                let l = r * (0.047 + rng.unit() * 0.033);
                let top = center + Vec3::Y * l * 0.62;
                for i in 0..4 {
                    let q = |k: f32| center + xyz(dir(k * FRAC_PI_2) * l, 0.);
                    s.face(
                        [top, q(i as f32), q(i as f32 + 1.), top],
                        shade(tint, 0.71 + 0.4 * rng.unit()),
                    );
                }
            }
        }
        Island::Southwest => {
            // The north forecourt is pale paving. The university map marks
            // its centre with concentric rings of alternating stone sectors.
            s.oval(0., 0.088, 0., inner, inner, 0xece5d7);
            for (j, (r0, r1)) in [
                (0.19, 0.31),
                (0.34, 0.46),
                (0.49, 0.61),
                (0.64, 0.76),
                (0.79, 0.91),
            ]
            .into_iter()
            .enumerate()
            {
                let n = if j < 2 { 12 } else { 24 };
                for k in 0..n {
                    let step = TAU / n as f32;
                    let a = (k as f32 + 0.5 * (j % 2) as f32) * step;
                    let tile = |t: f32, r: f32| xyz(dir(a + t * step) * (inner * r), 0.096);
                    s.face(
                        [
                            tile(0.02, r0),
                            tile(0.98, r0),
                            tile(0.98, r1),
                            tile(0.02, r1),
                        ],
                        c(if (k + j) % 2 == 0 { 0xae8b82 } else { 0xded2c4 }),
                    );
                }
            }
        }
    }
    s.origin = Vec3::ZERO;
}

// The dedication photos show a circular brushed-metal base, 21 flat
// glass uprights and a single rising ribbon. No unveiling ribbons or pots.
fn ascent_column(t: f32) -> Vec3 {
    let a = 4.63 - t * 5.1;
    let r = 2.05 - 1.16 * t;
    vec3(r * a.sin(), 1.05 + 3.68 * t.powf(1.27), r * a.cos())
}

fn ascent_band(j: usize) -> [Vec3; 4] {
    let t = j as f32 / 100.;
    let p = ascent_column(t);
    let d = xyz(p.xz().normalize(), 0.);
    [
        p + d * 0.18 - Vec3::Y * 0.21,
        p + d * 0.18 - Vec3::Y * 0.73,
        p + d * 0.095 - Vec3::Y * 0.73,
        p + d * 0.095 - Vec3::Y * 0.21,
    ]
}

fn ascent_band_faces(s: &mut Scene, sections: impl Iterator<Item = ([Vec3; 4], [Vec3; 4])>) {
    for (a, b) in sections {
        for (k, col) in [0xbda681, 0x70533b, 0xab9275, 0xf1ddaf]
            .into_iter()
            .enumerate()
        {
            let l = (k + 1) % 4;
            s.quad([a[k], b[k], b[l], a[l]], c(col), 30.);
        }
    }
}

pub(super) fn ascent(s: &mut Scene) {
    s.origin = xyz(RISE, 0.);
    s.yaw = FRAC_PI_2;
    s.oval(0., 0.042, 0., 5.68, 5.68, 0x758849);
    let silver = 0xc4c9c7;
    s.rod(Vec3::ZERO, Vec3::Y * 0.09, 3.25, 3.25, 0x555c66, 48);
    s.rod(Vec3::Y * 0.09, Vec3::Y * 0.42, 3.25, 2.91, silver, 48);
    s.oval(0., 0.42, 0., 2.91, 2.91, 0x9ca6a7);
    for i in 0..21 {
        let v = ascent_column(i as f32 / 20.);
        let pane = |x: f32, y: f32| vec3(v.x + x, y, v.z + 0.048);
        s.cube(
            v.x,
            0.5 * (0.42 + v.y),
            v.z,
            0.158,
            v.y - 0.42,
            0.09,
            if i % 3 == 0 { 0x83b9c2 } else { 0x9bbdcd },
        );
        s.face(
            [
                pane(-0.077, 0.46),
                pane(-0.057, 0.46),
                pane(-0.057, v.y),
                pane(-0.077, v.y),
            ],
            c(0xf3fbfa),
        );
        s.cube(v.x, 0.45, v.z, 0.26, 0.059, 0.15, 0x606c71);
    }
    ascent_band_faces(s, adjacent_sections(100, ascent_band));
    s.cube(0., 0.24, 3.26, 1.6, 0.43, 0.19, GRANITE);
    s.lettering("攀升", vec3(0., 0.26, 3.375), 0.61, 0.38, 0xe4c165);
    s.wall(RISE.x, RISE.y, 6.5, 6.5);
    s.collider(vec3(0., 0.21, 0.), vec3(5.62, 0.42, 5.62));
    s.yaw = 0.;
    s.origin = Vec3::ZERO;
}

// Hand-shaped tapered strokes on the sawn plane. The first character uses
// the traditional dragon form visible in the campus panorama.
fn lake_script(s: &mut Scene) {
    let strokes: [&[&[(u8, u8)]]; 3] = [
        &[
            &[(24, 4), (33, 10), (36, 14)],
            &[(9, 25), (31, 19), (46, 19)],
            &[(16, 28), (23, 39)],
            &[(40, 24), (31, 40)],
            &[(2, 48), (22, 42), (50, 36)],
            &[(19, 49), (16, 79), (13, 95)],
            &[(20, 52), (39, 46), (38, 87), (32, 92), (27, 86)],
            &[(18, 65), (34, 58)],
            &[(17, 76), (33, 70)],
            &[(54, 5), (59, 12), (57, 35)],
            &[(57, 19), (78, 13)],
            &[(55, 34), (80, 26), (77, 39), (53, 47), (51, 54), (74, 49)],
            &[(51, 52), (50, 77), (55, 87), (68, 90), (91, 85), (88, 65)],
            &[(51, 65), (73, 59)],
            &[(52, 76), (73, 70)],
        ],
        &[
            &[(23, 4), (34, 11)],
            &[(8, 23), (30, 18), (44, 18)],
            &[(18, 28), (25, 39)],
            &[(40, 23), (31, 40)],
            &[(0, 50), (23, 42), (49, 37)],
            &[(20, 51), (21, 87)],
            &[(19, 54), (44, 47), (40, 80), (20, 86)],
            &[(21, 68), (38, 62)],
            &[(60, 11), (62, 20), (53, 37), (40, 49)],
            &[
                (54, 40),
                (67, 34),
                (87, 30),
                (86, 52),
                (81, 85),
                (75, 92),
                (65, 80),
            ],
            &[(56, 51), (65, 57)],
            &[(50, 75), (70, 62)],
        ],
        &[
            &[(9, 6), (19, 16)],
            &[(4, 34), (13, 42)],
            &[(18, 53), (10, 77), (11, 90)],
            &[(23, 33), (43, 25), (56, 24)],
            &[(36, 5), (41, 15), (40, 53)],
            &[(26, 55), (29, 75)],
            &[(28, 56), (51, 48), (47, 65), (30, 72)],
            &[(63, 15), (60, 58), (54, 77), (44, 92)],
            &[(62, 18), (83, 10), (82, 55), (84, 88), (81, 94), (69, 81)],
            &[(61, 39), (78, 34)],
            &[(60, 59), (78, 55)],
        ],
    ];
    for (row, glyph) in strokes.iter().enumerate() {
        for stroke in *glyph {
            let p = |i: usize| {
                vec3(
                    (stroke[i].0 as f32 - 45.) * 0.00555,
                    3.06 - row as f32 * 0.672 - stroke[i].1 as f32 * 0.00555,
                    0.537,
                )
            };
            for j in 1..stroke.len() {
                let a = p(j - 1);
                let b = p(j);
                let d = (b - a).normalize();
                let n = d.cross(Vec3::Z) * 0.024;
                let m = a.lerp(b, 0.45);
                let u = if j == 1 { 0.42 } else { 1. };
                let v = if j + 1 == stroke.len() { 0.14 } else { 1. };
                let start = a - d * 0.017;
                let end = b + d * 0.016;
                s.face(
                    [start - n * u, start + n * u, m + n * 1.22, m - n * 1.22],
                    c(0xbc1210),
                );
                s.face(
                    [m - n * 1.22, m + n * 1.22, end + n * v, end - n * v],
                    c(0xc4160e),
                );
            }
        }
    }
}

pub(crate) fn chain_rail(s: &mut Scene, center: Vec2, start: i32, end: i32) {
    let p = |i: i32, h: f32| xyz(center + dir(i as f32 * PI / 12.) * 5.07, h);
    // Blue-grey square posts with two chains. Use the actual spans for the
    // walking bounds, leaving the approaches to the circular paving open.
    for i in start..=end {
        let a = p(i, 0.);
        s.wall(a.x, a.z, 0.205, 0.205);
        s.cube(a.x, 0.493, a.z, 0.204, 0.984, 0.204, 0x435585);
        s.cube(a.x, 0.99, a.z, 0.212, 0.024, 0.212, 0x95a6bd);
        if i == end {
            break;
        }
        let b = p(i + 1, 0.);
        let mid = (a + b) * 0.5;
        let v = b - a;
        s.origin = mid;
        s.yaw = v.z.atan2(v.x);
        s.collider(vec3(0., 0.42, 0.), vec3(v.length(), 0.82, 0.08));
        s.oriented_wall(mid.xz(), s.yaw, v.length(), 0.08);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        for h in [0.57, 0.9] {
            let chain = |j: usize| {
                let t = j as f32 / 10.;
                a.lerp(b, t) + Vec3::Y * (h - 0.52 * t * (1. - t))
            };
            for j in 0..10 {
                s.rod(chain(j), chain(j + 1), 0.014, 0.014, 0x676c76, 4);
            }
        }
    }
}
pub(crate) fn lakeside(s: &mut Scene, center: Vec2) {
    chain_rail(s, center, 8, 16);
    // Pebble inlays flare outward on both sides of the black plinth.
    for side in [-1., 1.] {
        let q = |a: f32, r: f32| xyz(center + pt(side * a.cos(), a.sin()) * r, 0.067);
        for j in 0..14 {
            let a = -0.18 + j as f32 * 0.067;
            let b = a + 0.067;
            for r in [2.05, 3.58] {
                s.face(
                    [q(a, r), q(b, r), q(b, r + 0.11), q(a, r + 0.11)],
                    c(if j % 2 == 0 { 0x91816c } else { 0x817360 }),
                );
            }
        }
        for a in [-0.18, 0.758] {
            s.face(
                [
                    q(a, 2.05),
                    q(a + 0.035, 2.05),
                    q(a + 0.035, 3.69),
                    q(a, 3.69),
                ],
                c(0x857660),
            );
        }
    }
    let pos = center + pt(0., 1.94);
    s.wall(pos.x, pos.y, 2.56, 1.47);
    s.origin = xyz(pos, 0.06);
    s.yaw = PI;
    s.cube(0., 0.2, 0., 2.48, 0.4, 1.39, 0x1e202e);
    s.cube(0., 0.44, 0., 2.55, 0.08, 1.48, 0x44434a);
    s.lettering(
        "2010 年 5 月",
        vec3(0.46, 0.106, 0.71),
        0.62,
        0.127,
        0xe5c66a,
    );
    s.collider(vec3(0., 1.76, 0.), vec3(1.8, 2.78, 1.01));
    s.collider(vec3(0., 3.25, 0.), vec3(1.23, 0.42, 0.67));
    stone(
        s,
        &[
            (-0.81, 0.47),
            (-1.05, 1.07),
            (-0.97, 1.36),
            (-0.87, 2.03),
            (-0.79, 2.71),
            (-0.59, 3.18),
            (-0.34, 3.45),
            (0.05, 3.57),
            (0.46, 3.39),
            (0.68, 3.15),
            (0.88, 2.6),
            (0.89, 1.94),
            (0.91, 1.01),
            (0.82, 0.51),
            (0.09, 0.43),
        ],
        pt(0., 1.78),
        0.52,
        [0xe5bea2, 0xcda585, 0x967d74, 0xab8a75],
    );
    for i in -4..=4 {
        let x = i as f32 * 0.155;
        let top = 3.31 - x.abs() * 1.36;
        let line: Vec<_> = (0..10)
            .map(|j| {
                let t = j as f32 / 9.;
                (
                    x + (t - 0.44) * 0.13 + 0.042 * (i as f32 + 2.6 * j as f32).cos(),
                    0.67 + (top - 0.67) * t,
                )
            })
            .collect();
        vein(
            s,
            &line,
            0.524,
            if i < -1 { 0.053 } else { 0.024 },
            [0xb09284, 0xf2cfad, 0xd0a78b, 0x947f79][(i + 4) as usize % 4],
        );
    }
    lake_script(s);
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn blocked(s: &Scene, p: Vec2, h: f32) -> bool {
        s.solids
            .as_ref()
            .unwrap()
            .iter()
            .any(|a| a.base < h && a.top > h && a.gap(p) < 0.)
    }

    #[test]
    fn forecourt_leaves_the_central_approach_open() {
        let mut s = Scene::stage();
        central::management_school(&mut s);
        for point in [SCHOOL, ARCH] {
            assert!(blocked(&s, point, 1.2));
            assert!(!clear(&s.walls, point, 0.38));
        }
        for dx in [-2., 0., 2.] {
            let a = pt(-172. + dx, 76.);
            let d = pt(0., -19.);
            assert!(slide(&s.walls, a, d, 0.38).distance(a + d) < 0.01);
            for j in 0..=38 {
                assert!(!blocked(&s, a + pt(0., -0.5 * j as f32), 1.1));
            }
        }
    }

    #[test]
    fn plinths_match_the_walking_and_driving_bounds() {
        let mut s = Scene::stage();
        let p = lake::STONE_COURT;
        lakeside(&mut s, p);
        ascent(&mut s);
        for q in [p + pt(0., 1.94), RISE] {
            assert!(blocked(&s, q, 0.30) && !clear(&s.walls, q, 0.38));
        }
        assert!(clear(&s.walls, p, 0.4));
        assert!(clear(&s.walls, p - Vec2::Y * 5., 0.4));
        assert_eq!(s.origin, Vec3::ZERO);
        assert_eq!(s.yaw, 0.);
        let columns = s
            .solids
            .as_ref()
            .unwrap()
            .iter()
            .filter(|b| b.p.distance(RISE) < 2.2 && b.top > 1. && b.radius.x < 0.1)
            .count();
        assert_eq!(columns, 21);
    }

    #[test]
    fn planting_does_not_enter_the_ring_lanes() {
        for (bed, r) in [
            (Island::North, 25.),
            (Island::East, 11.5),
            (Island::West, 16.5),
        ] {
            let mut s = Scene::stage();
            let p = pt(359., -323.);
            island(&mut s, p, r, bed);
            assert_eq!(s.origin, Vec3::ZERO);
            assert_eq!(s.yaw, 0.);
            let solids = s.solids.as_ref().unwrap();
            assert!(!solids.is_empty());
            for j in 0..128 {
                let q = p + dir(j as f32 * TAU / 128.) * (r + 2.);
                assert!(solids.iter().all(|b| b.gap(q) > 1.1));
            }
        }
    }
}

#[cfg(test)]
mod sampling_tests {
    use super::*;
    use std::cell::Cell;

    fn assert_same_mesh(a: &Scene, b: &Scene) {
        assert_eq!(a.parts.len(), b.parts.len());
        for (a, b) in a.parts.iter().zip(&b.parts) {
            assert_eq!(a.indices, b.indices);
            assert_eq!(a.vertices.len(), b.vertices.len());
            for (v, w) in a.vertices.iter().zip(&b.vertices) {
                assert_eq!(v.position, w.position);
                assert_eq!(v.uv, w.uv);
                assert_eq!(v.color, w.color);
                assert_eq!(v.normal, w.normal);
            }
        }
    }

    #[test]
    fn stone_mesh_and_seeded_colors_identical_to_repeated_sections() {
        let rim = [
            (-1.5, 0.25),
            (-1.1, -0.8),
            (0., -0.9),
            (1.1, -0.2),
            (0.8, 1.),
        ];
        let mid = vec2(0.11, 0.03);
        let depth = 0.47;
        let colors = [0xc6b298, 0xbca58d, 0x807367, 0x84776c];
        let mut old = Scene::default();
        let sections = (0..rim.len()).map(|i| {
            (
                stone_section(&rim, mid, depth, i),
                stone_section(&rim, mid, depth, i + 1),
            )
        });
        stone_faces(&mut old, sections, mid, depth, colors);
        let mut new = Scene::default();
        stone(&mut new, &rim, mid, depth, colors);
        assert_same_mesh(&old, &new);
        let calls = Cell::new(0);
        assert_eq!(
            adjacent_sections(rim.len(), |i| {
                calls.set(calls.get() + 1);
                stone_section(&rim, mid, depth, i)
            })
            .count(),
            rim.len()
        );
        assert_eq!(calls.get(), rim.len() + 1);
    }

    #[test]
    fn vein_mesh_matches_previous_two_samples_per_segment() {
        let points = [
            (-0.8, 0.1),
            (-0.3, 0.2),
            (0.15, -0.1),
            (0.8, -0.25),
            (1., -0.2),
        ];
        let (z, width, color) = (0.524, 0.024, 0xb09284);
        let mut old = Scene::default();
        for i in 0..points.len() - 1 {
            let [a, b] = vein_section(&points, z, width, i);
            let [u, v] = vein_section(&points, z, width, i + 1);
            old.face([a, u, v, b], c(color));
        }
        let mut new = Scene::default();
        vein(&mut new, &points, z, width, color);
        assert_same_mesh(&old, &new);
        let mut empty = Scene::default();
        vein(&mut empty, &[], z, width, color);
        vein(&mut empty, &[(0., 0.)], z, width, color);
        assert!(empty.parts.is_empty());
        let calls = Cell::new(0);
        assert_eq!(
            adjacent_sections(points.len() - 1, |i| {
                calls.set(calls.get() + 1);
                vein_section(&points, z, width, i)
            })
            .count(),
            points.len() - 1
        );
        assert_eq!(calls.get(), points.len());
    }

    #[test]
    fn ascent_band_exact_mesh_and_sample_count() {
        let mut old = Scene::default();
        ascent_band_faces(
            &mut old,
            (0..100).map(|i| (ascent_band(i), ascent_band(i + 1))),
        );
        let mut new = Scene::default();
        let calls = Cell::new(0);
        ascent_band_faces(
            &mut new,
            adjacent_sections(100, |i| {
                calls.set(calls.get() + 1);
                ascent_band(i)
            }),
        );
        assert_same_mesh(&old, &new);
        assert_eq!(calls.get(), 101);
        assert_eq!(
            new.parts.iter().map(|p| p.indices.len()).sum::<usize>(),
            100 * 4 * 6
        );
        assert_eq!(
            adjacent_sections(0, |_| -> usize { panic!("no section for an empty strip") }).count(),
            0
        );
    }
}
