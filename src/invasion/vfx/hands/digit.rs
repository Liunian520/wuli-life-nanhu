//! A swept profile with a separate folded cloth lip, creases on the pad
//! side and a short curved nail. All landmarks travel with the bones.
use super::*;

// Keep the nail against the skin as it tapers around the last joint.
// Sections are fractions of the nail width and fingertip radius.
fn nail(b: &mut VfxBatch, tip: Vec3, f: Frame, r: f32) {
    let rows = [
        (-1.02, 0.26, 0.718, 0xb57059),
        (-0.90, 0.47, 0.772, 0xd99580),
        (-0.60, 0.52, 0.767, 0xe3a08a),
        (0.02, 0.46, 0.690, 0xecaf99),
        (0.13, 0.38, 0.626, 0xf2c7ae),
        (0.16, 0.28, 0.580, 0xd99580),
    ];
    b.push_smooth_grid(4, rows.len() - 1, |i, j| {
        let (d, w, h, col) = rows[j];
        let x = (i as f32 - 2.) * 0.5;
        let u = x * w;
        let z = h - 0.71 * u * u;
        let arc = match j {
            0 | 1 => 0.10,
            4 | 5 => -0.09,
            _ => 0.,
        };
        let p = tip + (f.x * u + f.y * (d + arc * x * x) + f.z * z) * r;
        let n = (f.z + f.x * u + f.y * (d + 0.60) * 0.4).normalize_or_zero();
        (p, Vec2::ZERO, shade(col, 1. - 0.16 * x * x), n.extend(1.))
    });
}

pub(super) fn draw(
    b: &mut VfxBatch,
    [a, m, k, t]: Digit,
    r: f32,
    finish: Finish,
    back: Vec3,
    thumb: bool,
) {
    let u = (t - k).try_normalize().unwrap_or(Vec3::Y);
    let base = (m - a).try_normalize().unwrap_or(u);
    let hem = if thumb { 0.93 } else { 0.84 };
    let seam = |h: f32| a.lerp(m, hem * h);
    let rows = [
        (a - base * r * 0.54, 0.01, finish.rubber),
        (a - base * r * 0.39, 0.94, finish.rubber),
        (a, 1.065, finish.cloth),
        (seam(0.42), 1.02, finish.cloth),
        (seam(0.61), 0.987, finish.cloth),
        (seam(0.64), 1.006, finish.panel),
        (seam(0.81), 1.012, finish.panel),
        (seam(0.84), 1.049, finish.edge),
        (seam(0.90), 1.053, finish.edge),
        (seam(0.92), 1.048, finish.rubber),
        (seam(1.), 1.014, finish.rubber),
        (seam(1.), 0.852, 0x9a5441),
        (m, 0.86, 0xd48b69),
        (m.lerp(k, 0.25), 0.81, 0xe1a47d),
        (m.lerp(k, 0.62), 0.75, 0xe4a57f),
        (m.lerp(k, 0.87), 0.77, 0xd99270),
        (k, 0.78, 0xda9070),
        (k.lerp(t, 0.16), 0.745, 0xd58b68),
        (k.lerp(t, 0.47), 0.73, 0xe6a57e),
        (k.lerp(t, 0.77), 0.704, 0xe9a885),
        (t, 0.637, 0xe4a27f),
        (t + u * r * 0.33, 0.496, 0xe09c7a),
        (t + u * r * 0.53, 0.30, 0xd99371),
        (t + u * r * 0.61, 0.01, 0xd28b6d),
    ];
    let mut axis = base;
    let mut side = axis
        .cross(back)
        .try_normalize()
        .unwrap_or_else(|| axis.any_orthonormal_vector());
    let mut dorsal = side.cross(axis);
    b.push_smooth_grid(10, rows.len() - 1, |i, j| {
        let (p, radius, col) = rows[j];
        if i == 0 {
            let prev = rows[j.saturating_sub(1)].0;
            let next = rows[(j + 1).min(rows.len() - 1)].0;
            let dir = (next - prev).try_normalize().unwrap_or(axis);
            side = Quat::from_rotation_arc(axis, dir) * side;
            dorsal = side.cross(dir).normalize_or_zero();
            axis = dir;
        }
        let (s, t) = (TAU * i as f32 / 10.).sin_cos();
        let radial = side * s + dorsal * t;
        let pad = (-t).max(0.);
        let crease = match j {
            12 | 16 => 0.21 * pad,
            11 | 17 => 0.09 * pad,
            _ => 0.,
        };
        let bevel = match j {
            0 => -1.,
            1 => -0.4,
            7 => -0.31,
            10 | 11 => 0.6,
            20 => 0.18,
            21 => 0.57,
            22 => 1.3,
            _ => 0.,
        };
        let n = if j == 23 {
            axis
        } else {
            (radial + axis * bevel).normalize_or_zero()
        };
        let volume = if j >= 11 {
            0.94 + 0.105 * pad - 0.4 * crease
        } else {
            1.
        };
        let pos = p + (side * s + dorsal * (t * volume)) * (r * radius);
        let occlusion = if j < 11 {
            0.23 * pad + 0.17 * s * s
        } else {
            0.13 * s * s
        };
        (
            pos,
            Vec2::ZERO,
            shade(col, 1. - occlusion - crease),
            n.extend(1.),
        )
    });
    nail(
        b,
        t,
        Frame {
            x: side,
            y: axis,
            z: dorsal,
        },
        r,
    );
}
