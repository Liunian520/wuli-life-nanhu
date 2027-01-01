//! Garment details share the pose of the body segment they are sewn onto.
use super::*;

pub(super) const IVORY: u32 = 0xede2c9;
pub(super) const NAVY: u32 = 0x20344c;
const AMBER: u32 = 0xf5b54b;

pub(super) fn cuff(s: &mut Scene, wrist: Vec3, hand: Vec3, shirt: u32) {
    let d = (hand - wrist).normalize_or_zero();
    for (lo, hi, radius, colour) in [
        (-0.014, 0.015, 0.061, NAVY),
        (0.015, 0.022, 0.056, shirt),
        (0.022, 0.029, 0.053, IVORY),
    ] {
        s.rod(
            wrist + d * lo,
            wrist + d * hi,
            radius,
            radius - 0.003,
            colour,
            12,
        );
    }
}
pub(super) fn jersey(s: &mut Scene, shirt: u32, hero: bool) {
    s.loft(
        0.,
        &[
            (0.874, 0., 0.208, 0.146),
            (0.891, 0., 0.211, 0.151),
            (0.923, 0., 0.215, 0.156),
        ],
        NAVY,
        16,
    );
    s.loft(
        0.,
        &[(0.889, 0., 0.213, 0.153), (0.898, 0., 0.215, 0.155)],
        IVORY,
        16,
    );
    if !hero {
        return;
    }
    // Snaps and a welt on each side of the front opening.
    for i in 0..5 {
        s.ball(
            vec3(0., 0.953 + 0.102 * i as f32, -0.166 - i as f32 * 0.002),
            Vec3::splat(0.009),
            0xeac690,
        );
    }
    for a in [-1., 1.] {
        s.rod(
            vec3(0.114 * a, 0.984, -0.123),
            vec3(0.166 * a, 1.088, -0.081),
            0.011,
            0.009,
            IVORY,
            6,
        );
    }
    s.rod(
        vec3(0., 1.387, -0.169),
        vec3(0., 1.373, -0.175),
        0.012,
        0.009,
        shirt,
        6,
    );
}

pub(super) fn trainer(s: &mut Scene, side: f32, ankle: Vec3, colour: u32) {
    let mid = ankle + vec3(0.063 * side, -0.066, -0.057);
    for i in 0..3 {
        let p = mid + Vec3::Z * (0.023 * i as f32 - 0.027);
        s.rod(p, p + vec3(0., 0.032, -0.018), 0.006, 0.005, colour, 5);
    }
}

pub(super) fn crest(s: &mut Scene) {
    // Embroidered W on a shield, facing the chase camera.
    let point = |x, y| vec3(x, y, 0.292);
    for (r, z, colour) in [(0.065, 0.285, AMBER), (0.054, 0.288, NAVY)] {
        let p = |x: f32, y: f32| vec3(x * r, 1.302 + y * r, z);
        s.face(
            [p(-1., 0.8), p(-1., -0.4), p(1., -0.4), p(1., 0.8)],
            c(colour),
        );
        s.face(
            [p(-1., -0.4), p(0., -1.), p(1., -0.4), p(1., -0.4)],
            c(colour),
        );
    }
    for a in [-1., 1.] {
        let tip = point(a * 0.021, 1.282);
        s.rod(point(a * 0.041, 1.329), tip, 0.007, 0.006, IVORY, 7);
        s.rod(tip, point(0., 1.313), 0.006, 0.006, IVORY, 7);
        s.cube(a * 0.123, 1.153, 0.298, 0.018, 0.041, 0.011, AMBER);
    }
}

pub(super) fn hand(s: &mut Scene, side: f32, hand: Vec3, wrist: Vec3, skin: u32, curl: f32) {
    let along = (hand - wrist).normalize_or_zero();
    let across = along.cross(Vec3::X).try_normalize().unwrap_or(Vec3::Z);
    let inside = across.cross(along) * -side;
    let centre = hand + along * 0.008;
    s.sleeve(
        wrist,
        centre,
        &[(0., 0.036), (0.8, 0.033), (1.3, 0.031)],
        skin,
        9,
    );
    s.ball(centre, vec3(0.032, 0.041, 0.042), skin);
    for (j, length) in [0.057, 0.066, 0.06, 0.046].into_iter().enumerate() {
        let base = centre + along * 0.018 + across * ((j as f32 - 1.5) * 0.018);
        // The smaller fingers close first. Keep the phalanges at their
        // original lengths as the hand relaxes into a loose running fist.
        let bend = curl * (0.78 + j as f32 * 0.105);
        let (s1, c1) = bend.sin_cos();
        let (s2, c2) = (1.68 * bend).sin_cos();
        let joint = base
            + along * (length * 0.59 * c1 - 0.005 * s1)
            + inside * (length * 0.59 * s1 + 0.005 * c1);
        let tip = joint
            + along * (length * 0.35 * c2 - 0.012 * s2)
            + inside * (length * 0.35 * s2 + 0.012 * c2);
        s.rod(base, joint, 0.011, 0.009, skin, 6);
        s.rod(joint, tip, 0.0095, 0.0075, skin, 6);
    }
    s.rod(
        centre,
        centre + inside * 0.027 - across * 0.049 + along * 0.02,
        0.019,
        0.011,
        skin,
        7,
    );
}

// One sweep through each joint. Compress the inside of a bend while
// preserving the length and targets supplied by locomotion, IK or a pose.
pub(super) fn swing_arm(
    s: &mut Scene,
    look: Look,
    shoulder: Vec3,
    elbow: Vec3,
    wrist: Vec3,
    hand: Vec3,
) {
    let a = |k| shoulder.lerp(elbow, k);
    let b = |k| elbow.lerp(wrist, k);
    let short = look.get(Top) == 2;
    let v = if short { 0.77 } else { 1. };
    let mid = a(0.87).lerp(b(0.14), 0.5);
    grip::sections(
        s,
        &[
            (a(-0.25), 0.013, 0.017),
            (a(-0.18), 0.064, 0.065),
            (a(0.), 0.094, 0.095),
            (a(0.19), 0.096, 0.096),
            (a(0.34), 0.092, 0.092),
            (a(0.38), 0.093, 0.093),
            (a(0.43), 0.092, 0.092),
            (a(0.49), 0.092, 0.092),
            (a(0.57), 0.088, 0.088),
            (a(0.62), 0.09, 0.09),
            (a(0.635), 0.089 * v, 0.089 * v),
            (a(0.83), 0.079 * v, 0.078 * v),
            (mid, 0.076 * v, 0.073 * v),
            (b(0.17), 0.08 * v, 0.078 * v),
            (b(0.32), 0.078 * v, 0.077 * v),
            (b(0.69), 0.067 * v, 0.064 * v),
            (b(0.81), 0.071 * v, 0.068 * v),
            (b(0.88), 0.063 * v, 0.062 * v),
            (b(0.92), 0.066 * v, 0.065 * v),
            (b(1.), 0.056 * v, 0.053 * v),
            (wrist.lerp(hand, 0.32), 0.036, 0.034),
        ],
        16,
        10.,
        |i| match (look.get(Top), i) {
            (2, 11..) => look.skin(),
            (2, 9) => dim_hex(look.shirt(), 0.78),
            (0, 5) => look.shirt(),
            (0, 7) => NAVY,
            (3, 18) => IVORY,
            (_, 19..) => dim_hex(look.sleeve(), 0.78),
            _ => look.sleeve(),
        },
    );
    if look.get(Top) == 0 {
        cuff(s, wrist, hand, look.shirt());
    }
}

pub(super) fn trousers(s: &mut Scene, hip: Vec3, knee: Vec3, ankle: Vec3, pants: u32) {
    let a = |k| hip.lerp(knee, k);
    let b = |k| knee.lerp(ankle, k);
    grip::sections(
        s,
        &[
            (hip, 0.11, 0.11),
            (a(0.19), 0.111, 0.113),
            (a(0.51), 0.098, 0.102),
            (a(0.75), 0.088, 0.087),
            (a(0.85), 0.091, 0.089),
            (a(0.92).lerp(b(0.08), 0.5), 0.084, 0.089),
            (b(0.14), 0.081, 0.083),
            (b(0.19), 0.086, 0.088),
            (b(0.36), 0.089, 0.092),
            (b(0.69), 0.075, 0.078),
            (b(0.78), 0.08, 0.079),
            (b(0.85), 0.066, 0.065),
            (b(0.91), 0.072, 0.069),
            (ankle, 0.063, 0.062),
        ],
        16,
        10.,
        |i| if i == 13 { dim_hex(pants, 0.84) } else { pants },
    );
}

pub(super) fn top(s: &mut Scene, look: Look, detail: i32) {
    let colour = look.shirt();
    match look.get(Top) {
        0 => {
            jersey(s, colour, true);
            portrait::hood(s, colour, detail, true);
        }
        1 => {
            portrait::hood(s, colour, detail, true);
            // Kangaroo pocket with turned openings.
            let shade = dim_hex(colour, 0.88);
            s.loft(
                0.,
                &[(0.875, 0., 0.206, 0.149), (0.93, 0., 0.217, 0.158)],
                shade,
                detail,
            );
            s.loft(
                0.,
                &[
                    (0.963, -0.097, 0.135, 0.07),
                    (1.016, -0.097, 0.14, 0.068),
                    (1.13, -0.112, 0.086, 0.039),
                    (1.134, -0.112, 0.079, 0.023),
                ],
                shade,
                detail,
            );
            for a in [-1., 1.] {
                s.rod(
                    vec3(a * 0.135, 1.012, -0.111),
                    vec3(a * 0.081, 1.126, -0.13),
                    0.007,
                    0.006,
                    colour,
                    8,
                );
            }
        }
        2 => {
            s.loft(
                0.,
                &[
                    (1.435, -0.031, 0.126, 0.115),
                    (1.47, -0.031, 0.101, 0.094),
                    (1.477, -0.031, 0.069, 0.069),
                ],
                dim_hex(colour, 0.77),
                detail,
            );
            s.loft(
                -0.093,
                &[
                    (1.207, -0.132, 0.002, 0.002),
                    (1.221, -0.132, 0.046, 0.019),
                    (1.317, -0.135, 0.048, 0.021),
                    (1.32, -0.135, 0.046, 0.02),
                ],
                dim_hex(colour, 0.85),
                12,
            );
            s.cube(-0.115, 1.311, -0.155, 0.02, 0.009, 0.004, IVORY);
        }
        _ => {
            s.loft(
                0.,
                &[(0.875, 0., 0.208, 0.146), (0.93, 0., 0.216, 0.158)],
                dim_hex(colour, 0.78),
                detail,
            );
            s.loft(
                0.,
                &[
                    (1.414, -0.042, 0.113, 0.113),
                    (1.483, -0.046, 0.086, 0.082),
                    (1.49, -0.043, 0.061, 0.063),
                ],
                IVORY,
                detail,
            );
            for a in [-1., 1.] {
                let v = vec3(0., 1.265, -0.173);
                let outer = vec3(a * 0.102, 1.434, -0.151);
                let center = vec3(0., 1.465, -0.167);
                let bottom = vec3(0., 1.363, -0.18);
                let seam = vec3(a * 0.054, 1.354, -0.172);
                s.tailored([outer, center, bottom, seam], [-Vec3::Z; 4], IVORY);
                s.tailored([seam, bottom, v, v], [-Vec3::Z; 4], IVORY);
                student::ribbon(s, &[outer, seam, v], Vec3::X * 0.013, 0.004, NAVY, IVORY);
                let fold = vec3(a * 0.043, 1.382, -0.189);
                s.tailored(
                    [
                        vec3(a * 0.065, 1.478, -0.117),
                        vec3(a * 0.004, 1.461, -0.177),
                        fold,
                        outer,
                    ],
                    [-Vec3::Z; 4],
                    0xfffbe9,
                );
                s.rod(fold, outer, 0.0016, 0.0016, 0xcab99f, 6);
            }
        }
    }
}
