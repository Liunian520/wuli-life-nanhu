//! Garment details share the pose of the body segment they are sewn onto.
use super::*;

pub(super) const IVORY: u32 = 0xede2c9;
pub(super) const NAVY: u32 = 0x20344c;
const AMBER: u32 = 0xf5b54b;

// Model the long ribbed band with the original twelve side panels, rather
// than layering skinny cylinders onto a moving wrist.
fn knit_band(s: &mut Scene, wrist: Vec3, d: Vec3) {
    let a = d.any_orthonormal_vector();
    let b = d.cross(a);
    let mut rim = geometry::circle(12).map(|(sin, cos)| a * sin + b * cos);
    let Some(mut left) = rim.next() else { return };
    for (i, right) in rim.enumerate() {
        let p = wrist - d * 0.014;
        let q = wrist + d * 0.015;
        s.tailored(
            [
                p + left * 0.061,
                p + right * 0.061,
                q + right * 0.058,
                q + left * 0.058,
            ],
            [left, right, right, left],
            if i.is_multiple_of(2) { NAVY } else { 0x304761 },
        );
        left = right;
    }
}

pub(super) fn cuff(s: &mut Scene, wrist: Vec3, hand: Vec3, shirt: u32) {
    let Some(d) = (hand - wrist).try_normalize() else {
        return;
    };
    knit_band(s, wrist, d);
    for (lo, hi, radius, colour) in [(0.015, 0.022, 0.056, shirt), (0.022, 0.029, 0.053, IVORY)] {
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

// A flat, raised snap with a contrasting rim and a shallow facet. Near
// models gain a readable cloth fastener without a full ellipsoid per snap.
fn snap(s: &mut Scene, centre: Vec3) {
    let ring = |radius: f32, depth: f32, i: usize| {
        let angle = TAU * i as f32 / 8.;
        centre + vec3(radius * angle.cos(), radius * angle.sin(), depth)
    };
    for i in 0..8 {
        s.face(
            [
                ring(0.010, 0., i),
                ring(0.0075, -0.002, i),
                ring(0.0075, -0.002, i + 1),
                ring(0.010, 0., i + 1),
            ],
            c(0x9b8156),
        );
    }
    for i in [0, 2, 4, 6] {
        s.face(
            [
                centre - Vec3::Z * 0.002,
                ring(0.0075, -0.002, i + 2),
                ring(0.0075, -0.002, i + 1),
                ring(0.0075, -0.002, i),
            ],
            c(if i == 0 || i == 2 { 0xeac690 } else { 0xc8a473 }),
        );
    }
}
// Front centre line of the ordinary varsity torso loft in models.rs.
// One surface strip follows every body band, instead of suspending a
// straight, rigid line in space across the folds of the shirt.
const PLACKET_FRONT: [(f32, f32); 8] = [
    (0.926, -0.154),
    (0.956, -0.140),
    (0.993, -0.139),
    (1.028, -0.140),
    (1.050, -0.143),
    (1.100, -0.126),
    (1.250, -0.158),
    (1.390, -0.157),
];

fn placket_centre(y: f32) -> Vec3 {
    let y = y.clamp(PLACKET_FRONT[0].0, PLACKET_FRONT[PLACKET_FRONT.len() - 1].0);
    let pair = PLACKET_FRONT
        .windows(2)
        .find(|pair| (pair[0].0..=pair[1].0).contains(&y))
        .unwrap_or(&PLACKET_FRONT[..2]);
    let (a, b) = (pair[0], pair[1]);
    let t = ((y - a.0) / (b.0 - a.0)).clamp(0., 1.);
    vec3(0., y, a.1 + (b.1 - a.1) * t - 0.003)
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
    let half = Vec3::X * 0.015;
    for pair in PLACKET_FRONT.windows(2) {
        let p = placket_centre(pair[0].0);
        let q = placket_centre(pair[1].0);
        s.tailored(
            [p - half, q - half, q + half, p + half],
            [-Vec3::Z; 4],
            NAVY,
        );
    }
    for i in 0..5 {
        snap(
            s,
            placket_centre(0.953 + 0.102 * i as f32) - Vec3::Z * 0.001,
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
    // Flat fabric appliques sit against the exterior of the shoe. Split
    // each band once to follow the rounded side without cylindrical trims.
    let p = |x, y, z| ankle + vec3(side * x, y, z);
    for i in 0..3 {
        let z = 0.023 * i as f32 - 0.084;
        let mut q = [
            p(0.067, -0.068, z),
            p(0.069, -0.068, z + 0.012),
            p(0.064, -0.045, z + 0.004),
            p(0.063, -0.045, z - 0.006),
        ];
        let mut tip = [
            q[3],
            q[2],
            p(0.060, -0.035, z - 0.002),
            p(0.059, -0.035, z - 0.010),
        ];
        // Opposite ankles use mirrored geometry but retain front faces.
        if side > 0. {
            q.reverse();
            tip.reverse();
        }
        s.tailored(q, [Vec3::X * side; 4], colour);
        s.tailored(tip, [Vec3::X * side; 4], IVORY);
    }
}

// The lower badge is a small trapezoid, not a zero-area triangle hidden
// inside a quad. A gold perimeter alternates light thread shades.
fn shield_points(radius: f32, z: f32) -> [Vec3; 6] {
    [
        (-1., 0.8),
        (-1., -0.35),
        (-0.42, -0.83),
        (0.42, -0.83),
        (1., -0.35),
        (1., 0.8),
    ]
    .map(|(x, y)| vec3(x * radius, 1.302 + y * radius, z))
}

pub(super) fn crest(s: &mut Scene) {
    // Embroidered W on a shield, facing the chase camera.
    let point = |x, y| vec3(x, y, 0.292);
    let outer = shield_points(0.065, 0.285);
    let inset = shield_points(0.054, 0.288);
    for i in 0_usize..6 {
        let j = (i + 1) % 6;
        s.face(
            [outer[i], outer[j], inset[j], inset[i]],
            c(if i.is_multiple_of(2) { AMBER } else { 0xd39e49 }),
        );
    }
    s.face([inset[0], inset[1], inset[4], inset[5]], c(NAVY));
    s.face([inset[1], inset[2], inset[3], inset[4]], c(NAVY));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_count(scene: &Scene) -> usize {
        scene.parts.iter().map(|part| part.vertices.len() / 4).sum()
    }

    #[test]
    fn knitted_cuff_keeps_previous_face_budget_and_follows_wrist() {
        let mut scene = Scene::default();
        cuff(&mut scene, vec3(1., 1., 1.), vec3(1.1, 1., 1.), 0x526f94);
        assert_eq!(quad_count(&scene), 36);
        assert!(
            scene
                .parts
                .iter()
                .flat_map(|m| &m.vertices)
                .all(|v| v.position.is_finite() && v.normal.is_finite())
        );
        let mut empty = Scene::default();
        cuff(&mut empty, Vec3::ONE, Vec3::ONE, NAVY);
        assert_eq!(quad_count(&empty), 0);
    }

    #[test]
    fn placket_interpolates_each_ordinary_torso_fold() {
        for (y, z) in PLACKET_FRONT {
            assert!((placket_centre(y).z - (z - 0.003)).abs() < 1e-6);
        }
        for pair in PLACKET_FRONT.windows(2) {
            let y = (pair[0].0 + pair[1].0) * 0.5;
            let expected = (pair[0].1 + pair[1].1) * 0.5 - 0.003;
            assert!((placket_centre(y).z - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn snap_has_finite_non_degenerate_faces_and_fixed_budget() {
        let mut scene = Scene::default();
        snap(&mut scene, Vec3::ZERO);
        assert_eq!(quad_count(&scene), 12);
        let (quads, remainder) = scene.parts[0].vertices.as_chunks::<4>();
        assert!(remainder.is_empty());
        for quad in quads {
            let [a, b, c, d] = [
                quad[0].position,
                quad[1].position,
                quad[2].position,
                quad[3].position,
            ];
            assert!((b - a).cross(c - a).length_squared() > 1e-12);
            assert!((c - a).cross(d - a).length_squared() > 1e-12);
        }
    }

    #[test]
    fn shoe_appliques_are_mirrored_and_use_six_quads_each() {
        let mut counts = Vec::new();
        let mut positions = Vec::new();
        for side in [-1., 1.] {
            let mut scene = Scene::default();
            trainer(&mut scene, side, Vec3::ZERO, NAVY);
            assert_eq!(quad_count(&scene), 6);
            let vertices = scene
                .parts
                .iter()
                .flat_map(|m| &m.vertices)
                .collect::<Vec<_>>();
            assert!(vertices.iter().all(|v| v.position.x * side > 0.058
                && v.position.y < 0.
                && v.position.is_finite()));
            let (quads, remainder) = vertices.as_chunks::<4>();
            assert!(remainder.is_empty());
            for quad in quads {
                let a = quad[0].position;
                let b = quad[1].position;
                let c = quad[2].position;
                assert!((b - a).cross(c - a).x * side > 0.);
            }
            counts.push(vertices.len());
            let mut list = vertices
                .iter()
                .map(|v| {
                    (
                        v.position.x.abs().to_bits(),
                        v.position.y.to_bits(),
                        v.position.z.to_bits(),
                    )
                })
                .collect::<Vec<_>>();
            list.sort();
            positions.push(list);
        }
        assert_eq!(counts[0], counts[1]);
        assert_eq!(positions[0], positions[1]);
    }

    #[test]
    fn shield_lower_panel_has_real_area_and_nested_edges() {
        let outer = shield_points(0.065, 0.285);
        let inset = shield_points(0.054, 0.288);
        assert!(outer.iter().zip(inset).all(
            |(a, b)| (a.xy() - vec2(0., 1.302)).length() > (b.xy() - vec2(0., 1.302)).length()
        ));
        for i in 0..6 {
            let j = (i + 1) % 6;
            assert!(
                (outer[j] - outer[i])
                    .cross(inset[j] - outer[i])
                    .length_squared()
                    > 1e-12
            );
            assert!(
                (inset[j] - outer[i])
                    .cross(inset[i] - outer[i])
                    .length_squared()
                    > 1e-12
            );
        }
        assert!(
            (inset[2] - inset[1])
                .cross(inset[3] - inset[1])
                .length_squared()
                > 1e-12
        );
        assert!(
            (inset[3] - inset[1])
                .cross(inset[4] - inset[1])
                .length_squared()
                > 1e-12
        );
    }
}
