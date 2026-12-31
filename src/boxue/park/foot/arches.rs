//! Open supports and swept edges seen on both sides of the lawn.
//! Shape studies only. No names or inscriptions are legible.
use super::*;

const EAST: Vec2 = Vec2::new(137., -84.);
const SOUTH: Vec2 = Vec2::new(112., -65.);

// Each section is (height, station, transverse radius, profile radius).
// Following the tangent lets a lip turn back over itself without filling
// its opening. Colour bands stand in for the small glazed fragments.
fn sweep(s: &mut Scene, across: Vec3, offset: f32, rings: &[[f32; 4]]) {
    // Interpolate centres and radii together, so the shoulder widens as
    // the stems flare and the top profile stays continuous around each curl.
    let mut samples = Vec::with_capacity(rings.len() * 3);
    for i in 0..rings.len() - 1 {
        let at = |j: usize| Vec4::from_array(rings[j.min(rings.len() - 1)]);
        let (a, b) = (at(i), at(i + 1));
        let u = (b - at(i.saturating_sub(1))) * 0.5;
        let v = (at(i + 2) - a) * 0.5;
        for j in 0..3 {
            let t = j as f32 / 3.;
            samples.push(
                (a.lerp(b, t * t * (3. - 2. * t)) + (u * (1. - t) - v * t) * t * (1. - t))
                    .to_array(),
            );
        }
    }
    samples.push(rings[rings.len() - 1]);
    let rings = samples;
    const N: usize = 14;
    let along = across.cross(Vec3::Y);
    let center = |i: usize| across * offset + Vec3::Y * rings[i][0] + along * rings[i][1];
    let ring = |i: usize| {
        let d = center((i + 1).min(rings.len() - 1)) - center(i.saturating_sub(1));
        let normal = across.cross(d).normalize();
        std::array::from_fn::<_, N, _>(|j| {
            let (sin, cos) = (TAU * j as f32 / N as f32).sin_cos();
            let v = across * cos * rings[i][2] + normal * sin * rings[i][3];
            (center(i) + v, (across * cos + normal * sin).normalize())
        })
    };
    let mut prev = ring(0);
    for i in 1..rings.len() {
        let next = ring(i);
        for j in 0..N {
            let k = (j + 1) % N;
            let patch = [prev[j], prev[k], next[k], next[j]];
            // One continuous palette in world space across intersecting
            // sweeps. Small ceramic fragments use a separate grain scale.
            let color = |p: Vec3| {
                let wave = (p.x * 2.0 + p.y * 1.45 + p.z * 1.1).sin()
                    + 0.55 * (p.y * 3.1 - p.z * 2.2).cos();
                let tone = if wave > 0.49 {
                    0xb27583
                } else if wave < -0.13 {
                    0xa2cac9
                } else {
                    0xe7e3d7
                };
                c(tone).into()
            };
            s.emit_colored_quad(
                patch.map(|p| p.0),
                patch.map(|p| color(p.0)),
                29.25,
                patch.map(|p| p.1),
            );
        }
        prev = next;
    }
}

fn pad(s: &mut Scene, p: Vec2, r: Vec2) {
    let at = |i, scale| {
        let q = p + dir(TAU * i as f32 / 32.) * r * scale;
        xyz(q, height(q) + 0.054)
    };
    for i in 0..32 {
        for j in 0..5 {
            let a = j as f32 / 5.;
            let b = a + 0.2;
            s.quad(
                [at(i, b), at(i + 1, b), at(i + 1, a), at(i, a)],
                c(0xe4dccd),
                24.,
            );
        }
    }
}

fn leg(s: &mut Scene, p: Vec2, x: f32, z: f32, h: f32) {
    let foot = vec3(x, 0., z);
    s.wall(p.x + x, p.y + z, 0.86, 1.06);
    s.cube(x, 0.11, z, 1.03, 0.25, 1.44, 0xb0bcb7);
    s.collider(foot + Vec3::Y * h * 0.5, vec3(0.77, h, 0.75));
    sweep(
        s,
        Vec3::X,
        x,
        &[
            [0.2, z, 0.46, 0.51],
            [0.54, z, 0.39, 0.44],
            [h * 0.58, z, 0.28, 0.32],
            [h * 0.78, z, 0.34, 0.44],
            [h * 0.93, z, 0.57, 0.74],
            [h, z, 0.58, 0.77],
        ],
    );
}

pub(super) fn build(s: &mut Scene) {
    pad(s, EAST, pt(5.5, 10.));
    pad(s, SOUTH, pt(5.4, 4.1));
    s.origin = xyz(EAST, height(EAST) + 0.045);
    // The covered opening runs along the long axis of the east pad.
    for x in [-1.65, 1.65] {
        for z in [-2.45, 2.45] {
            leg(s, EAST, x, z, 3.42)
        }
        sweep(
            s,
            Vec3::X,
            x,
            &[
                [4.4, -6.3, 0.03, 0.035],
                [4.12, -5.28, 0.52, 0.27],
                [3.52, -4.05, 0.78, 0.47],
                [3.36, -2.55, 0.85, 0.72],
                [3.73, -1.22, 0.67, 0.52],
                [4.16, 0., 0.69, 0.43],
                [3.89, 1.15, 0.73, 0.52],
                [3.31, 2.4, 0.79, 0.65],
                [3.18, 3.6, 0.73, 0.51],
                [3.47, 4.65, 0.56, 0.29],
                [3.86, 5.63, 0.02, 0.03],
            ],
        );
        sweep(
            s,
            Vec3::X,
            x,
            &[
                [3.45, -2.5, 0.5, 0.39],
                [4.44, -2.38, 0.6, 0.38],
                [5.04, -1.86, 0.66, 0.29],
                [5.33, -1., 0.62, 0.21],
                [5.38, -0.21, 0.09, 0.026],
            ],
        );
        sweep(
            s,
            Vec3::X,
            x,
            &[
                [4.16, 0., 0.5, 0.33],
                [4.81, 0.74, 0.64, 0.38],
                [4.98, 1.64, 0.61, 0.28],
                [4.56, 2.47, 0.58, 0.32],
                [3.41, 2.7, 0.51, 0.29],
            ],
        );
    }
    for z in [-2.45, 2.45] {
        sweep(
            s,
            Vec3::Z,
            z,
            &[
                [3.35, -1.7, 0.76, 0.62],
                [4.07, -1.06, 0.88, 0.53],
                [4.4, 0., 1., 0.41],
                [4.08, 1.12, 0.87, 0.51],
                [3.35, 1.7, 0.73, 0.62],
            ],
        );
        s.collider(vec3(0., 4., z), vec3(3.9, 0.7, 1.05));
    }
    s.origin = xyz(SOUTH, height(SOUTH) + 0.04);
    for (x, z) in [(-1.4, 0.9), (1.4, 0.9), (0., -1.17)] {
        leg(s, SOUTH, x, z, 2.16)
    }
    sweep(
        s,
        Vec3::Z,
        0.9,
        &[
            [2.9, -2.5, 0.03, 0.035],
            [2.34, -1.52, 0.62, 0.45],
            [2.23, -0.6, 0.79, 0.43],
            [2.02, 0.45, 0.73, 0.34],
            [2.01, 1.55, 0.66, 0.31],
            [2.42, 2.45, 0.43, 0.18],
            [3.04, 3.07, 0.035, 0.03],
        ],
    );
    sweep(
        s,
        Vec3::X,
        0.,
        &[
            [2.03, 0.98, 0.68, 0.39],
            [2.4, -0.14, 0.82, 0.57],
            [2.2, -1.33, 0.69, 0.59],
            [2.77, -1.75, 0.51, 0.35],
            [3.81, -2., 0.37, 0.28],
            [4.64, -2.48, 0.04, 0.045],
        ],
    );
    s.collider(vec3(0., 2.16, 0.83), vec3(3.48, 0.51, 0.87));
    s.origin = Vec3::ZERO;
}
