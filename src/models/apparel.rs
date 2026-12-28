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
