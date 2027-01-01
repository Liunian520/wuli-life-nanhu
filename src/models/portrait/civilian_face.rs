//! Close civilian portrait surfaces. No identity, body shape, animation timing or LOD changes.
use super::*;

type Profile = [(f32, f32, f32, f32)];

// Evaluate the existing head loft at a feature point. Keep close details on
// the same curved surface even when the existing head-width variant changes.
fn surface(profile: &Profile, x: f32, y: f32, lift: f32) -> Vec3 {
    let i = profile
        .partition_point(|r| r.0 < y)
        .clamp(1, profile.len() - 1);
    let (y0, z0, w0, d0) = profile[i - 1];
    let (y1, z1, w1, d1) = profile[i];
    let t = ((y - y0) / (y1 - y0)).clamp(0., 1.);
    let w = w0 + (w1 - w0) * t;
    let u = (x / w.max(1e-6)).clamp(-1., 1.);
    vec3(
        x,
        y.clamp(y0, y1),
        z0 + (z1 - z0) * t - (d0 + (d1 - d0) * t) * (1. - u * u).max(0.).sqrt() - lift,
    )
}

#[derive(Clone, Copy)]
struct Opening {
    x: f32,
    lo: f32,
    hi: f32,
    lift: f32,
}
fn aperture(side: f32, x: f32, open: f32) -> Opening {
    let u = ((x * side - 0.039) / 0.019).clamp(-1., 1.);
    let shape = (1. - u * u).max(0.).powf(0.74);
    let lo = 1.635 + 0.0016 * u - 0.0056 * shape;
    Opening {
        x,
        lo,
        hi: lo + 0.0158 * open.clamp(0., 1.) * shape,
        lift: 0.0011 + 0.0028 * shape,
    }
}

fn iris_interval(o: Opening, center: f32, radius: f32, u: f32) -> [f32; 2] {
    let half = radius * (1. - u * u).max(0.).sqrt();
    [
        (center - half).clamp(o.lo, o.hi),
        (center + half).clamp(o.lo, o.hi),
    ]
}

fn ribbon(s: &mut Scene, color: u32, steps: i32, section: impl Fn(f32) -> [Vec3; 2]) {
    let mut a = section(0.);
    for i in 1..=steps {
        let b = section(i as f32 / steps as f32);
        // Entirely occluded iris strips are not submitted. A single collapsed
        // edge still makes a valid triangle at an eyelid/corner.
        if a[0].distance_squared(a[1]) + b[0].distance_squared(b[1]) > 1e-12 {
            let (l, r) = if a[0].x <= b[0].x { (a, b) } else { (b, a) };
            let q = [l[0], l[1], r[1], r[0]];
            s.tailored(q, q.map(|p| vec3(p.x * 11., 0., -1.).normalize()), color);
        }
        a = b;
    }
}

const IRIS_Y: f32 = 1.636;
const IRIS_R: f32 = 0.0084;
const PUPIL_R: f32 = 0.0052;
const GLINT_R: f32 = 0.0012;
fn iris_x(side: f32) -> f32 {
    side * 0.0382
}
fn glint_position(side: f32) -> Vec2 {
    vec2(iris_x(side) - 0.0016, 1.6381)
}
fn glint_visible(side: f32, open: f32) -> bool {
    let c = glint_position(side);
    [-1., 0., 1.].into_iter().all(|u| {
        let x = c.x + u * GLINT_R;
        let a = aperture(side, x, open);
        let half = GLINT_R * (1.0_f32 - u * u).sqrt();
        let circle = (x - iris_x(side)) / IRIS_R;
        let iris = iris_interval(a, IRIS_Y, IRIS_R, circle);
        c.y - half >= iris[0] && c.y + half <= iris[1]
    })
}

pub(super) fn eye(s: &mut Scene, profile: &Profile, side: f32, skin: u32, hair: u32, open: f32) {
    let edge = |t: f32| aperture(side, side * (0.039 + 0.019 * (2. * t - 1.)), open);
    let point = |o: Opening, y: f32, extra: f32| surface(profile, o.x, y, o.lift + extra);
    if open > 0.08 {
        ribbon(s, 0xfff4de, 10, |t| {
            let o = edge(t);
            [point(o, o.lo, 0.), point(o, o.hi, 0.)]
        });
        for (r, depth, tint) in [(IRIS_R, 0.0011, 0x462b22), (PUPIL_R, 0.0021, 0x181822)] {
            ribbon(s, tint, 10, |t| {
                let u = 2. * t - 1.;
                let o = aperture(side, iris_x(side) + u * r, open);
                iris_interval(o, IRIS_Y, r, u).map(|y| point(o, y, depth))
            });
        }
        if glint_visible(side, open) {
            let c = glint_position(side);
            ribbon(s, 0xfffaf1, 6, |t| {
                let u = 2. * t - 1.;
                let o = aperture(side, c.x + u * GLINT_R, open);
                iris_interval(o, c.y, GLINT_R, u).map(|y| point(o, y, 0.003))
            });
        }
    }
    // The curved upper lid and eyebrow follow the head surface. The lower
    // rim is skin shaded rather than another hard dark rod.
    ribbon(s, hair, 10, |t| {
        let o = edge(t);
        let w = 0.0005 + 0.001 * (PI * t).sin();
        [point(o, o.hi - w, 0.0027), point(o, o.hi + w, 0.0027)]
    });
    if open > 0.22 {
        ribbon(s, dim_hex(skin, 0.83), 8, |t| {
            let o = edge(t);
            let w = 0.00065 * (PI * t).sin();
            [point(o, o.lo - w, 0.0006), point(o, o.lo, 0.0006)]
        });
    }
    ribbon(s, hair, 9, |t| {
        let x = side * (0.018 + 0.049 * t);
        let y = 1.663 + 0.0054 * (PI * t).sin() - 0.002 * t;
        let w = (0.0027 + 0.001 * (PI * t).sin()) * (1. - 0.82 * t.powi(4));
        [
            surface(profile, x, y - w, 0.0019),
            surface(profile, x, y + w, 0.0019),
        ]
    });
}

fn tone(skin: u32, factors: [f32; 3]) -> u32 {
    [16, 8, 0]
        .into_iter()
        .zip(factors)
        .fold(0, |rgb, (shift, gain)| {
            rgb | (((((skin >> shift) & 255) as f32 * gain)
                .round()
                .clamp(0., 255.) as u32)
                << shift)
        })
}
fn lip_tints(skin: u32) -> [u32; 2] {
    [
        tone(skin, [1.015, 0.82, 0.79]),
        tone(skin, [0.68, 0.53, 0.52]),
    ]
}
pub(super) fn mouth(s: &mut Scene, profile: &Profile, skin: u32) {
    let [lip, seam] = lip_tints(skin);
    ribbon(s, lip, 10, |t| {
        let u = 2. * t - 1.;
        let x = 0.020 * u;
        let y = 1.559 + 0.0043 * u * u;
        let h = 0.0038 * (1. - u * u);
        [
            surface(profile, x, y - h, 0.0015),
            surface(profile, x, y, 0.0022),
        ]
    });
    ribbon(s, seam, 10, |t| {
        let u = 2. * t - 1.;
        let x = 0.023 * u;
        let y = 1.559 + 0.0043 * u * u;
        let w = 0.00065 + 0.0006 * (1. - u * u);
        [
            surface(profile, x, y - w, 0.0027),
            surface(profile, x, y + w, 0.0027),
        ]
    });
}

const RIM_STEPS: i32 = 10;
fn rim(side: f32, i: i32) -> Vec3 {
    let (sn, cs) = (TAU * i as f32 / RIM_STEPS as f32).sin_cos();
    vec3(
        side * (0.045 + cs * 0.036),
        1.639 + sn * 0.024,
        -0.187 + 0.009 * cs,
    )
}
fn bridge() -> [Vec3; 3] {
    [
        rim(-1., RIM_STEPS / 2),
        vec3(0., 1.644, -0.198),
        rim(1., RIM_STEPS / 2),
    ]
}
fn temple(side: f32) -> [Vec3; 4] {
    [
        rim(side, 0),
        vec3(side * 0.091, 1.641, -0.164),
        vec3(side * 0.103, 1.641, -0.046),
        vec3(side * 0.105, 1.630, -0.031),
    ]
}
pub(super) fn glasses(s: &mut Scene) {
    let metal = 0x2a2826;
    for side in [-1., 1.] {
        for i in 0..RIM_STEPS {
            // Re-use the first rim point for the last segment, rather than a
            // second trigonometric approximation to the same point.
            s.rod(
                rim(side, i),
                rim(side, (i + 1) % RIM_STEPS),
                0.0029,
                0.0029,
                metal,
                5,
            );
        }
        for pair in temple(side).windows(2) {
            s.rod(pair[0], pair[1], 0.0034, 0.0034, metal, 5);
        }
    }
    for pair in bridge().windows(2) {
        s.rod(pair[0], pair[1], 0.0028, 0.0028, metal, 5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PROFILE: [(f32, f32, f32, f32); 4] = [
        (1.54, -0.073, 0.066, 0.098),
        (1.596, -0.058, 0.089, 0.119),
        (1.656, -0.052, 0.094, 0.118),
        (1.723, -0.045, 0.090, 0.113),
    ];
    fn quad_count(s: &Scene) -> usize {
        s.parts.iter().map(|p| p.vertices.len() / 4).sum()
    }

    #[test]
    fn features_follow_variants_of_the_actual_head_surface() {
        let mut wide = PROFILE;
        wide.iter_mut().for_each(|r| r.2 += 0.012);
        for p in [&PROFILE[..], &wide[..]] {
            for x in [-0.067, -0.039, 0., 0.039, 0.067] {
                for y in [1.558, 1.635, 1.663] {
                    let a = surface(p, x, y, 0.);
                    let b = surface(p, x, y, 0.002);
                    assert!(a.is_finite() && b.is_finite());
                    assert!((a.z - b.z - 0.002).abs() < 1e-6);
                    assert_eq!(a.z, surface(p, -x, y, 0.).z);
                }
            }
        }
        assert!(surface(&wide, 0.05, 1.635, 0.).z < surface(&PROFILE, 0.05, 1.635, 0.).z);
    }

    #[test]
    fn iris_and_catchlight_do_not_escape_the_blink_aperture() {
        for side in [-1., 1.] {
            for open in [0., 0.1, 0.35, 0.65, 1.] {
                for i in 0..=20 {
                    let u = i as f32 / 10. - 1.;
                    let o = aperture(side, iris_x(side) + u * IRIS_R, open);
                    let [a, b] = iris_interval(o, IRIS_Y, IRIS_R, u);
                    assert!(o.lo <= a && a <= b && b <= o.hi);
                    if open == 0. {
                        assert_eq!(a, b);
                    }
                }
            }
            assert!(!glint_visible(side, 0.));
            assert!(!glint_visible(side, 0.35));
            assert!(glint_visible(side, 1.));
        }
    }

    #[test]
    fn curved_lids_and_brows_emit_finite_bounded_mesh_without_empty_strips() {
        let mut fully_open = Scene::default();
        eye(&mut fully_open, &PROFILE, 1., 0xdca27c, 0x261f20, 1.);
        let mut blink = Scene::default();
        eye(&mut blink, &PROFILE, 1., 0xdca27c, 0x261f20, 0.);
        assert_eq!(quad_count(&blink), 19);
        assert!(quad_count(&fully_open) > quad_count(&blink) && quad_count(&fully_open) <= 63);
        for scene in [&fully_open, &blink] {
            for part in &scene.parts {
                let (quads, rest) = part.vertices.as_chunks::<4>();
                assert!(rest.is_empty());
                for q in quads {
                    let [a, b, c, d] = q.each_ref().map(|v| v.position);
                    assert!([a, b, c, d].into_iter().all(Vec3::is_finite));
                    let area = (b - a).cross(c - a).length_squared()
                        + (c - a).cross(d - a).length_squared();
                    assert!(area > 1e-18);
                }
            }
        }
    }

    #[test]
    fn lips_follow_original_skin_palette_instead_of_one_fixed_tint() {
        let dark = lip_tints(0x6f4633);
        let light = lip_tints(0xf1c5a3);
        for (a, b) in dark.into_iter().zip(light) {
            for shift in [16, 8, 0] {
                assert!((a >> shift) & 255 < (b >> shift) & 255);
            }
        }
        let mut s = Scene::default();
        mouth(&mut s, &PROFILE, 0x6f4633);
        assert_eq!(quad_count(&s), 20);
        assert!(
            s.parts
                .iter()
                .flat_map(|p| &p.vertices)
                .all(|v| v.position.is_finite())
        );
    }

    #[test]
    fn glasses_bridge_and_temple_geometry_join_the_existing_rims() {
        let b = bridge();
        assert_eq!(b[0], rim(-1., RIM_STEPS / 2));
        assert_eq!(b[2], rim(1., RIM_STEPS / 2));
        for side in [-1., 1.] {
            let t = temple(side);
            assert_eq!(t[0], rim(side, 0));
            assert!(t.windows(2).all(|w| w[0].distance_squared(w[1]) > 1e-6));
            assert!(t.into_iter().all(Vec3::is_finite));
        }
    }
}
