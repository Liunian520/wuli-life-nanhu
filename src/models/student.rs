//! The same campus jacket for the descent, chase camera and the lower
//! edge of the eye view. All dimensions are in the player's local frame.
use super::*;

// Match the foreground arm palette in invasion/vfx/sleeve.rs.
const NAVY: u32 = 0x192a41;
const PANEL: u32 = 0x273c54;
const KNIT: u32 = 0x101e30;
const IVORY: u32 = 0xe3dcc6;
const ORANGE: u32 = 0xd76a3b;
const MILK: u32 = 0xfff4da;
pub(super) const DENIM: u32 = 0x445569;

// Transport the two woven stripes around a rounded elbow. Both sides of
// every seam share positions and normals, including at a raised rope grip.
pub(super) fn arm(s: &mut Scene, side: f32, shoulder: Vec3, elbow: Vec3, wrist: Vec3, hand: Vec3) {
    let upper = (elbow - shoulder).try_normalize().unwrap_or(-Vec3::Y);
    let lower = (wrist - elbow).try_normalize().unwrap_or(upper);
    let midway = (upper + lower).try_normalize().unwrap_or(upper);
    let outer = Quat::from_rotation_arc(-Vec3::Y, upper) * Vec3::X * side;
    let seam = (outer + 0.35 * (Vec3::Z - upper * upper.z)).normalize_or_zero();
    let hem = (hand - wrist).normalize_or_zero();
    let above = |u| shoulder.lerp(elbow, u);
    let below = |u| elbow.lerp(wrist, u);
    let rows = [
        (shoulder - upper * 0.087, upper, 0., -1.3),
        (shoulder - upper * 0.070, upper, 0.064, -0.9),
        (shoulder - upper * 0.033, upper, 0.088, -0.4),
        (above(0.08), upper, 0.099, -0.08),
        (above(0.29), upper, 0.098, 0.08),
        (above(0.57), upper, 0.086, 0.08),
        (above(0.69), upper, 0.090, 0.12),
        (above(0.76), upper, 0.081, 0.19),
        (
            above(0.86),
            upper.lerp(midway, 0.42).normalize(),
            0.082,
            -0.09,
        ),
        (elbow, midway, 0.077, 0.03),
        (
            below(0.21),
            lower.lerp(midway, 0.38).normalize(),
            0.076,
            0.02,
        ),
        (below(0.34), lower, 0.071, 0.17),
        (below(0.50), lower, 0.069, 0.06),
        (below(0.68), lower, 0.061, 0.19),
        (below(0.74), lower, 0.066, -0.02),
        (below(0.82), lower, 0.059, 0.22),
        (below(0.865), lower, 0.061, 0.1),
        (below(0.906), lower, 0.048, 0.65),
    ];
    let panels = [
        (-PI, NAVY),
        (-2.6, NAVY),
        (-2.1, NAVY),
        (-1.6, NAVY),
        (-1.1, NAVY),
        (-0.61, NAVY),
        (-0.23, IVORY),
        (-0.008, NAVY),
        (0.073, ORANGE),
        (0.158, PANEL),
        (0.64, PANEL),
        (1.1, NAVY),
        (1.6, NAVY),
        (2.1, NAVY),
        (2.6, NAVY),
    ];
    let dirs = panels.map(|(a, _)| Quat::from_axis_angle(upper, side * a) * seam);
    let mut last = [(Vec3::ZERO, Vec3::ZERO); 15];
    for (j, (center, axis, r, slope)) in rows.into_iter().enumerate() {
        let turn = Quat::from_rotation_arc(upper, axis);
        let ring = dirs.map(|d| {
            let n = turn * d;
            let crease = if (6..17).contains(&j) {
                0.006 * d.z * (j as f32 * 1.7).sin()
            } else {
                0.
            };
            (
                center + n * r + axis * crease,
                (n + axis * slope).normalize(),
            )
        });
        if j > 0 {
            for (i, (_, color)) in panels.iter().enumerate() {
                let k = (i + 1) % panels.len();
                let mut q = [last[i], last[k], ring[k], ring[i]];
                if side < 0. {
                    q.reverse();
                }
                s.tailored(q.map(|v| v.0), q.map(|v| v.1), *color);
            }
        }
        last = ring;
    }
    s.rod(below(0.87), wrist + hem * 0.014, 0.049, 0.043, KNIT, 14);
    s.rod(
        wrist + hem * 0.014,
        wrist + hem * 0.019,
        0.043,
        0.039,
        PANEL,
        14,
    );
}

pub(super) fn trainer(s: &mut Scene, side: f32, ankle: Vec3, colors: Option<(u32, u32)>) {
    // Share the layered sole, heel tape and lace profile with the mission
    // uniform. Keep the default uniform palette until the player changes it.
    let (upper, accent, foxing, laces) =
        colors.map_or((IVORY, ORANGE, 0x426487, NAVY), |(shoe, trim)| {
            let lace = if shoe == 0xdedbd0 || shoe == 0x6a8fa8 {
                NAVY
            } else {
                MILK
            };
            (shoe, trim, dim_hex(shoe, 0.72), lace)
        });
    let point = |x, y, z| ankle + vec3(side * x, y, z);
    let ring = |y: f32, z: f32, width, depth| (ankle.y + y, ankle.z + z, width, depth);
    let shoe = |s: &mut Scene, color, rings: &[(f32, f32, f32, f32)]| {
        s.loft(ankle.x, rings, color, 16);
    };
    shoe(
        s,
        KNIT,
        &[
            ring(-0.144, -0.06, 0., 0.),
            ring(-0.144, -0.06, 0.062, 0.144),
            ring(-0.133, -0.06, 0.067, 0.149),
        ],
    );
    shoe(
        s,
        MILK,
        &[
            ring(-0.133, -0.06, 0.067, 0.149),
            ring(-0.117, -0.060, 0.072, 0.154),
            ring(-0.092, -0.059, 0.071, 0.151),
        ],
    );
    shoe(
        s,
        foxing,
        &[
            ring(-0.092, -0.059, 0.071, 0.151),
            ring(-0.073, -0.060, 0.068, 0.146),
            ring(-0.054, -0.056, 0.068, 0.141),
        ],
    );
    shoe(
        s,
        upper,
        &[
            ring(-0.054, -0.056, 0.068, 0.141),
            ring(-0.014, -0.019, 0.063, 0.096),
            ring(0.015, 0.002, 0.056, 0.068),
            ring(0.014, 0.002, 0.041, 0.044),
        ],
    );
    for a in [-1., 1.] {
        let mid = point(a * 0.069, -0.076, -0.052);
        s.rod(point(a * 0.061, -0.048, -0.12), mid, 0.010, 0.011, MILK, 6);
        s.rod(
            mid,
            point(a * 0.053, -0.022, 0.029),
            0.011,
            0.007,
            accent,
            6,
        );
    }
    // Cross the rounded vamp in short segments. Flat laces used to vanish
    // below the mesh in the close-up view of the fitting room.
    let eye = |i: f32, k: f32| point(k * 0.032, -0.048 + 0.010 * i, -0.170 + 0.0205 * i);
    for i in 0..4 {
        let t = i as f32;
        for k in [-1., 1.] {
            let a = eye(t, k);
            let b = eye(t + 1., -k);
            let raised = (a + b) * 0.5 + vec3(0., 0.003 + k * 0.0015, -0.017);
            s.rod(a, raised, 0.003, 0.003, laces, 5);
            s.rod(raised, b, 0.003, 0.003, laces, 5);
        }
    }
    s.rod(
        point(0., -0.085, 0.089),
        point(0., 0.006, 0.069),
        0.014,
        0.012,
        accent,
        7,
    );
}

// Rounded fabric tape. Adjacent sections share the same end ring even
// at the sharp change of direction over a shoulder.
pub(super) fn ribbon(
    s: &mut Scene,
    path: &[Vec3],
    width: Vec3,
    depth: f32,
    fill: u32,
    binding: u32,
) {
    let profile: [(f32, f32, u32); 8] = [
        (-1., -0.65, binding),
        (-1., 0.52, binding),
        (-0.85, 1., binding),
        (-0.66, 1., fill),
        (0.66, 1., binding),
        (0.85, 1., binding),
        (1., 0.52, binding),
        (1., -0.65, fill),
    ];
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 8];
    for (j, &center) in path.iter().enumerate() {
        let tangent = path[(j + 1).min(path.len() - 1)] - path[j.saturating_sub(1)];
        let n = width.cross(tangent).normalize_or_zero();
        let w = tangent.cross(n).normalize_or_zero();
        let ring = profile.map(|(x, y, _)| {
            let normal = (n * y + w * x * 0.25).normalize_or_zero();
            (center + w * (x * width.length()) + n * (y * depth), normal)
        });
        if j > 0 {
            for (i, &(_, _, color)) in profile.iter().enumerate() {
                let k = (i + 1) % profile.len();
                let q = [prev[i], prev[k], ring[k], ring[i]];
                s.tailored(q.map(|v| v.0), q.map(|v| v.1), color);
            }
        }
        prev = ring;
    }
}

pub(super) fn jacket(s: &mut Scene, close: bool) {
    // Height, centre, width, depth and the half angle at the opening.
    // The inset tee and the welt share a mesh so the lining never pops
    // through the fabric during the landing and crouch animations.
    let mut rows = [
        (0.868, 0., 0.201, 0.143, 0.281),
        (0.889, 0., 0.214, 0.151, 0.244),
        (0.896, 0., 0.214, 0.152, 0.236),
        (0.919, 0., 0.215, 0.153, 0.212),
        (0.942, 0., 0.228, 0.160, 0.217),
        (0.978, 0.003, 0.218, 0.157, 0.228),
        (1.016, -0.002, 0.222, 0.161, 0.226),
        (1.090, 0., 0.208, 0.150, 0.230),
        (1.186, -0.005, 0.214, 0.158, 0.239),
        (1.260, -0.012, 0.227, 0.163, 0.248),
        (1.373, -0.023, 0.244, 0.148, 0.290),
        (1.423, -0.024, 0.222, 0.143, 0.368),
        (1.464, -0.027, 0.165, 0.120, 0.528),
        (1.488, -0.031, 0.082, 0.074, 0.847),
        (1.490, -0.031, 0.057, 0.052, 0.878),
    ];
    let count = if close {
        // Fold the upper edge away from the near plane. No head or neck
        // is emitted into the player's view of the jersey and legs.
        rows[8] = (1.156, 0.027, 0.176, 0.121, 0.30);
        rows[9] = (1.180, 0.075, 0., 0., 0.3);
        10
    } else {
        rows.len()
    };
    for side in [-1., 1.] {
        let mut prev = [(Vec3::ZERO, Vec3::ZERO); 17];
        for (j, &(y, z, width, depth, opening)) in rows[..count].iter().enumerate() {
            let row: [_; 17] = std::array::from_fn(|i| {
                let a = match i {
                    0 => 0.,
                    1 => opening * 0.6,
                    2 => opening,
                    3 => opening + 0.032,
                    _ => opening + 0.101 + (PI - opening - 0.101) * (i - 4) as f32 / 12.,
                };
                let (sin, cos) = a.sin_cos();
                let inset = match i {
                    0..=2 => 0.91,
                    3..=4 => 1.027,
                    _ => 1.,
                };
                let slope = match j {
                    0 | 4 => -0.21,
                    8 | 9 if close => 0.87,
                    11 => 0.41,
                    12.. => 1.35,
                    _ => 0.,
                };
                let normal = vec3(side * sin * 0.7, slope, -cos).normalize();
                (vec3(width * side * sin, y, z - depth * cos * inset), normal)
            });
            if j > 0 {
                for i in 0..16 {
                    let color = match i {
                        0..=1 => MILK,
                        2 => KNIT,
                        3 => PANEL,
                        _ if j == 2 => IVORY,
                        _ if j <= 3 => KNIT,
                        9..=11 => PANEL,
                        _ => NAVY,
                    };
                    let mut quad = [prev[i], prev[i + 1], row[i + 1], row[i]];
                    if side > 0. {
                        quad.reverse();
                    }
                    s.tailored(quad.map(|p| p.0), quad.map(|p| p.1), color);
                }
            }
            prev = row;
        }
        let p = |x: f32, y, z| vec3(side * x, y, z);
        // Diagonal pocket facing, with a small bar tack at the top.
        let top = p(0.170, 1.081, -0.092);
        let mid = p(0.141, 1.011, -0.132);
        let low = p(0.111, 0.952, -0.143);
        s.rod(low, mid, 0.007, 0.009, PANEL, 6);
        s.rod(mid, top, 0.009, 0.007, PANEL, 6);
        s.rod(top, top + p(0.010, 0.003, 0.007), 0.006, 0.005, ORANGE, 6);
        if !close {
            // Ribbed collar wraps around the base of the neck, dipping
            // smoothly to the two front panels.
            let fold = [
                p(0.078, 1.394, -0.136),
                p(0.083, 1.424, -0.149),
                p(0.098, 1.453, -0.121),
                p(0.105, 1.469, -0.082),
                p(0.106, 1.482, -0.045),
                p(0.097, 1.489, -0.006),
                p(0.075, 1.491, 0.028),
                p(0.043, 1.492, 0.049),
                p(0.018, 1.492, 0.055),
                p(0., 1.492, 0.055),
            ];
            ribbon(s, &fold, Vec3::Y * (side * 0.024), 0.013, PANEL, IVORY);
        }
    }
    if !close {
        // Small campus letter on the chest.
        let w = |x: f32, y: f32| vec3(-0.105 + x, 1.314 + y, -0.163 - x * 0.35);
        for a in [-1., 1.] {
            let tip = w(a * 0.013, -0.020);
            s.rod(w(a * 0.027, 0.021), tip, 0.004, 0.005, MILK, 6);
            s.rod(tip, w(0., 0.009), 0.005, 0.004, MILK, 6);
        }
        s.rod(w(-0.018, -0.027), w(0.018, -0.027), 0.003, 0.003, ORANGE, 6);
    }
}

pub(super) fn pack(s: &mut Scene, gait: Option<gait::Gait>) {
    const CANVAS: u32 = 0x477d80;
    const EDGE: u32 = 0x2a5361;
    const LEATHER: u32 = 0xaa623d;
    for side in [-1.0_f32, 1.] {
        let p = |x: f32, y, z| vec3(side * x, y, z);
        let path = [
            p(0.110, 1.348, 0.153),
            p(0.136, 1.425, 0.080),
            p(0.145, 1.470, -0.035),
            p(0.148, 1.442, -0.119),
            p(0.160, 1.353, -0.146),
            p(0.164, 1.246, -0.133),
            p(0.193, 1.149, -0.076),
            p(0.201, 1.083, 0.028),
            p(0.121, 1.076, 0.177),
        ];
        ribbon(s, &path, Vec3::X * 0.024, 0.009, CANVAS, EDGE);
    }
    let mark = street::mark(s);
    for a in [-1., 1.] {
        let p = vec3(a * 0.038, 1.453, 0.159);
        s.rod(vec3(a * 0.066, 1.399, 0.158), p, 0.012, 0.009, LEATHER, 7);
        s.rod(p, vec3(0., 1.458, 0.159), 0.009, 0.009, LEATHER, 7);
    }
    s.loft(
        0.,
        &[
            (1.081, 0.186, 0.164, 0.092),
            (1.251, 0.185, 0.163, 0.091),
            (1.355, 0.177, 0.145, 0.079),
            (1.406, 0.151, 0.109, 0.059),
            (1.419, 0.151, 0., 0.),
        ],
        CANVAS,
        20,
    );
    s.loft(
        0.,
        &[
            (1.022, 0.187, 0., 0.),
            (1.033, 0.187, 0.134, 0.081),
            (1.081, 0.186, 0.164, 0.092),
        ],
        EDGE,
        20,
    );
    // Cream canvas pocket with a contrasting welt and a zip pull.
    s.loft(
        0.,
        &[
            (1.073, 0.232, 0.08, 0.040),
            (1.085, 0.239, 0.131, 0.068),
            (1.178, 0.239, 0.124, 0.065),
            (1.195, 0.225, 0.111, 0.055),
            (1.199, 0.217, 0., 0.),
        ],
        IVORY,
        16,
    );
    let zip = |x: f32| vec3(x, 1.164, 0.307 - 2.70 * x * x);
    for i in -4..4 {
        let x = i as f32 * 0.026;
        s.rod(zip(x), zip(x + 0.026), 0.004, 0.004, EDGE, 5);
    }
    s.rod(
        zip(-0.084),
        vec3(-0.08, 1.125, 0.30),
        0.006,
        0.009,
        LEATHER,
        7,
    );
    // A stitched letter and the two ripples of South Lake.
    let patch = |x: f32, y: f32| vec3(x, y, 0.28 - 1.82 * x * x - (y - 1.254) * 0.21);
    for a in [-1., 1.] {
        let v = patch(0.022 * a, 1.261);
        s.rod(patch(0.043 * a, 1.316), v, 0.006, 0.007, MILK, 7);
        s.rod(v, patch(0., 1.299), 0.007, 0.006, MILK, 7);
        s.rod(
            patch(0.053 * a, 1.247),
            patch(0.021 * a, 1.237),
            0.004,
            0.005,
            ORANGE,
            6,
        );
        s.rod(
            patch(0.021 * a, 1.237),
            patch(0., 1.244),
            0.005,
            0.004,
            ORANGE,
            6,
        );
    }
    // A tiny frog charm hangs from the side zipper.
    let frog = vec3(-0.139, 1.206, 0.257);
    s.rod(vec3(-0.116, 1.303, 0.246), frog, 0.004, 0.004, LEATHER, 6);
    s.ball(frog, vec3(0.036, 0.031, 0.029), 0xffb73f);
    for a in [-1., 1.] {
        let eye = frog + vec3(a * 0.017, 0.024, 0.011);
        s.ball(eye, Vec3::splat(0.013), 0xffcf5f);
        s.ball(eye + Vec3::Z * 0.011, Vec3::splat(0.006), KNIT);
    }
    s.ball(
        frog + vec3(0., -0.01, 0.02),
        vec3(0.021, 0.016, 0.011),
        MILK,
    );
    if let Some(gait) = gait {
        gait.pack(s, mark);
    }
}
