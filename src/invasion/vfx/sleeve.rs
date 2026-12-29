//! First-person track jacket. The jacket and its knitted cuff share the
//! wrist-to-shoulder Bézier so the wristband can turn without pulling a gap.
use super::*;

// Fraction from hem to shoulder, radius (mm), diagonal fold (mm), local
// surface slope, fabric shading. The folds open out toward the elbow.
const CLOTH: [(f32, f32, f32, f32, f32); 15] = [
    (0., 34., 0., 1., 0.42),
    (0.006, 41., 0., 0.7, 0.71),
    (0.016, 44., 1., 0.35, 0.97),
    (0.035, 47., 5., 0.05, 1.05),
    (0.050, 44., 8., -0.34, 0.74),
    (0.062, 44., 9., 0.53, 0.86),
    (0.093, 50., 4., 0.12, 1.06),
    (0.130, 51., -6., -0.08, 1.),
    (0.161, 49., -12., -0.24, 0.81),
    (0.198, 54., -8., 0.19, 1.03),
    (0.295, 58., 7., 0.08, 1.),
    (0.430, 61., 11., -0.08, 0.92),
    (0.580, 62., -4., 0.16, 1.),
    (0.790, 65., 0., 0.04, 1.),
    (1., 68., 0., 0., 1.),
];

// The two narrow inlays are part of the fabric grid. They follow the
// creases without floating or requiring a second, coplanar draw.
const PANEL: u32 = 0x273c54;
const NAVY: u32 = 0x192a41;
const IVORY: u32 = 0xe3dcc6;
const OCHRE: u32 = 0xd76a3b;
const SECTIONS: [(f32, u32); 19] = [
    (-PI, NAVY),
    (-2.60, NAVY),
    (-2.08, NAVY),
    (-1.56, NAVY),
    (-1.04, NAVY),
    (-0.56, NAVY),
    (-0.42, NAVY),
    (-0.41, IVORY),
    (-0.26, IVORY),
    (-0.25, NAVY),
    (-0.19, NAVY),
    (-0.18, OCHRE),
    (-0.12, OCHRE),
    (-0.11, PANEL),
    (0.46, PANEL),
    (1.02, PANEL),
    (1.56, NAVY),
    (2.08, NAVY),
    (2.60, NAVY),
];

pub(super) fn paint(
    batch: &mut VfxBatch,
    shoulder: Vec3,
    elbow: Vec3,
    wrist: Vec3,
    cam: hands::Frame,
    side: f32,
) {
    let fore = elbow - wrist;
    let upper = shoulder - elbow;
    let point = |t| wrist.lerp(elbow, t).lerp(elbow.lerp(shoulder, t), t);
    // Distances from the wrist are measured along the initial tangent.
    // Tuck the knit under the wristband and the inside of the shell.
    let speed = 2. * fore.length().max(0.18);
    let start = 0.024 / speed;
    let hem = 0.054 / speed;
    let end = hem + 0.021;
    frog_smooth_tube(
        batch,
        point(start),
        point(start) + fore.lerp(upper, start) * (end - start),
        point(end),
        3,
        12,
        false,
        |t| 0.034 + 0.005 * t,
        |t| color_lerp(c(0x101c2b), c(0x22334a), (1. - t) * t * 4.),
        |p| p,
        |n| n,
    );

    // Transport one frame up the sleeve. A basis chosen independently at
    // each ring would cause the stripes to flip during a knife inspection.
    let axis = fore.try_normalize().unwrap_or(cam.z);
    let align = Quat::from_rotation_arc(cam.z, axis);
    let sections = SECTIONS.map(|(angle, color)| {
        let (s, c) = angle.sin_cos();
        (align * (cam.y * c + cam.x * (side * s)), s, color)
    });
    let mut center = wrist;
    let mut tangent = axis;
    let mut rotation = Quat::IDENTITY;
    batch.push_smooth_grid(sections.len(), CLOTH.len() - 1, |i, j| {
        let (length, radius, fold, slope, light) = CLOTH[j];
        if i == 0 {
            let t = hem + length * (1. - hem);
            center = point(t);
            tangent = fore.lerp(upper, t).try_normalize().unwrap_or(axis);
            rotation = Quat::from_rotation_arc(axis, tangent);
        }
        let (local, across, color) = sections[i % sections.len()];
        let radial = rotation * local;
        let p = center + (radial * radius + tangent * (fold * across)) * 0.001;
        let n = (radial - tangent * slope).normalize_or_zero();
        (p, Vec2::ZERO, shade(color, light), n.extend(1.))
    });
}
