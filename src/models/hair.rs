//! Secondary locks, ties and pins, all in the animated head frame.
//! Elliptical sweeps taper at the ends and share normals along a strand.
use super::*;

fn lock(s: &mut Scene, points: &[Vec3], widths: &[f32], tint: u32) {
    let mut path = [(Vec3::ZERO, 0., 0.); 8];
    let path = &mut path[..points.len()];
    for ((row, p), r) in path.iter_mut().zip(points).zip(widths) {
        *row = (*p, *r, *r * 0.8);
    }
    grip::sections(s, path, 8, 10., |_| tint);
}

pub(super) fn finish(s: &mut Scene, look: Look) {
    let base = look.hair();
    let dark = dim_hex(base, 0.74);
    let style = look.get(Hair);
    let sway = (s.actor_time * 2.52).sin();
    let tie = 0xb24856;
    if style >= 2 {
        // The fine pointed locks are in front of the ears, clear of the eyes.
        for a in [-1., 1.] {
            let x = a * 0.093;
            lock(
                s,
                &[
                    vec3(x * 0.8, 1.76, -0.117),
                    vec3(x, 1.711, -0.124),
                    vec3(x * 1.04, 1.654, -0.104),
                    vec3(x * 1.06, 1.608, -0.097),
                    vec3(x * 0.92, 1.568 + 0.01 * a, -0.112 + 0.004 * sway),
                ],
                &[0.012, 0.02, 0.016, 0.009, 0.001],
                dark,
            );
        }
    }
    match style {
        3 => {
            for i in -7..=7 {
                let theta = i as f32 * 0.299;
                let (x, z) = theta.sin_cos();
                let pos = |r: f32, y: f32| vec3(0.108 * x * r, y, -0.043 + 0.133 * z * r);
                let hem = 1.465 + 0.035 * z + 0.008 * (theta * 7.).sin();
                lock(
                    s,
                    &[
                        pos(0.84, 1.769),
                        pos(1., 1.715),
                        pos(1.01, 1.63),
                        pos(1.056, 1.56),
                        pos(1.052, hem + 0.028),
                        pos(0.955, hem),
                    ],
                    &[0.012, 0.026, 0.028, 0.029, 0.024, 0.002],
                    if i % 3 == 0 { dark } else { base },
                );
            }
        }
        4 => {
            let root = vec3(0., 1.759, 0.084);
            // Smooth arch over the elastic, then a gravity-aligned fall.
            // Offset the tips in time and length to avoid a rigid sheet.
            for i in -2..=2 {
                let strand = i as f32;
                let rings = std::array::from_fn::<_, 17, _>(|j| {
                    let t = j as f32 / 16.;
                    let x = strand * 0.018;
                    let lag = (s.actor_time * 2.52 - 1.6 * t + strand * 0.13).sin();
                    let width = (0.017 + 0.017 * (t * PI).sin())
                        * (1. - 0.95 * traversal::ease((t - 0.69) * 3.23));
                    let pos = root
                        + vec3(
                            x * (0.55 + 0.52 * (PI * t).sin()) + 0.035 * lag * t * t,
                            0.071 * (t * PI * 1.57).sin() * (1. - t)
                                - (0.303 + 0.017 * (strand * 1.8).sin()) * t * t,
                            0.113 * (1. - (1. - t).powi(4))
                                + 0.024 * (t * TAU).sin()
                                + 0.013 * lag * t,
                        );
                    (pos, width, width * 0.84)
                });
                grip::sections(s, &rings, 8, 10., |_| if i % 2 == 0 { base } else { dark });
            }
            s.rod(root, root + vec3(0., 0.014, 0.021), 0.053, 0.054, tie, 12);
        }
        5 => {
            s.ball(vec3(0., 1.817, 0.03), vec3(0.069, 0.022, 0.063), tie);
            s.ball(vec3(0., 1.855, 0.034), vec3(0.073, 0.053, 0.064), base);
            for i in 0..9 {
                let points = std::array::from_fn::<_, 7, _>(|j| {
                    let t = j as f32 / 6.;
                    let (x, z) = (i as f32 * TAU / 9. + 1.6 * t).sin_cos();
                    let radius = 0.067 * (PI * t).sin();
                    vec3(x * radius, 1.8 + t * 0.108, 0.03 + z * radius)
                });
                lock(
                    s,
                    &points,
                    &[0.007, 0.018, 0.028, 0.027, 0.024, 0.016, 0.002],
                    if i % 3 == 0 { dark } else { base },
                );
            }
        }
        6 => {
            for a in [-1., 1.] {
                let origin = vec3(0.086 * a, 1.652, 0.02);
                let at = |t: f32| {
                    origin
                        + vec3(
                            a * (0.052 * (PI * t).sin() + 0.03 * t) + sway * t * 0.012,
                            -0.375 * t,
                            -0.222 * traversal::ease(t * 1.86),
                        )
                };
                // Three continuous strands cross alternately over and under
                // one another in the local normal plane of the braid.
                for j in 0..3 {
                    let rings = std::array::from_fn::<_, 33, _>(|i| {
                        let t = i as f32 / 32.;
                        let phase = t * TAU * 2.7 + j as f32 * TAU / 3.;
                        let forward = Vec3::X
                            .cross(at(t + 0.01) - at(t - 0.01))
                            .normalize_or_zero();
                        let r = 0.0185 - 0.009 * t;
                        let p = at(t)
                            + (a * Vec3::X * phase.sin() + forward * 0.53 * (phase * 2.).sin()) * r;
                        (p, r, r * 0.94)
                    });
                    grip::sections(s, &rings, 7, 10., |_| if j == 1 { dark } else { base });
                }
                s.ball(at(0.94), Vec3::splat(0.022), tie);
                lock(
                    s,
                    &[at(0.96), at(1.), at(1.08)],
                    &[0.012, 0.023, 0.002],
                    base,
                );
            }
        }
        _ => {}
    }

    // Seat decorations on the swept temple, not on a camera-facing plane.
    let anchor = vec3(0.089, 1.731, -0.15);
    let across = vec3(0.79, 0., 0.61);
    let out = vec3(0.61, 0., -0.79);
    match look.get(Ornament) {
        1 => {
            for (dy, tint) in [(0., 0xffd382), (-0.014, 0xfef4dc)] {
                let p = anchor + Vec3::Y * dy;
                let axis = across * 0.026 + Vec3::Y * 0.008;
                s.rod(p - axis, p + axis, 0.004, 0.004, tint, 8);
                s.ball(p - axis, Vec3::splat(0.006), tint);
            }
        }
        2 => {
            for a in [-1., 1.] {
                // Fold a broad ribbon back to the knot, leaving a visible loop.
                let curve = |i: i32| {
                    let t = i as f32 / 14.;
                    let span = (PI * t).sin();
                    let p = anchor
                        + across * (a * 0.06 * span)
                        + Vec3::Y * (0.016 * span)
                        + out * (0.017 * (TAU * t).sin());
                    let half = (Vec3::Y - across * a * 0.18) * (0.009 + 0.018 * span);
                    [p - half, p + half]
                };
                for i in 0..14 {
                    let [lo, hi] = curve(i);
                    let [next, end] = curve(i + 1);
                    let n = out * (1. - i as f32 / 7.) + across * a * (i as f32 * PI / 14.).sin();
                    s.tailored(
                        [lo, hi, end, next],
                        [n.normalize_or_zero(); 4],
                        if i < 8 { 0xd55468 } else { 0x8f334b },
                    );
                }
                let p = anchor + across * a * 0.025 - Vec3::Y * 0.046;
                student::ribbon(
                    s,
                    &[
                        anchor,
                        anchor + across * a * 0.014 - Vec3::Y * 0.017 + out * 0.012,
                        p,
                    ],
                    across * 0.009,
                    0.002,
                    tie,
                    0x9f334b,
                );
            }
            s.ball(anchor + out * 0.013, Vec3::splat(0.014), 0xffc071);
        }
        3 => {
            for i in 0..8 {
                let (sn, cs) = (TAU * i as f32 / 8.).sin_cos();
                let p = anchor + (across * sn + Vec3::Y * cs) * 0.02;
                s.ball(p, Vec3::splat(0.012), 0xfff2d6);
            }
            s.ball(anchor + out * 0.01, Vec3::splat(0.014), 0xf9b633);
        }
        4 => {
            let strip = |i: i32| {
                let (sn, cs) = (TAU * i as f32 / 32.).sin_cos();
                let n = vec3(sn, 0., cs);
                (vec3(sn * 0.125, 1.693 - 0.025 * cs, -0.044 + cs * 0.162), n)
            };
            for i in 0..32 {
                let (a, na) = strip(i);
                let (b, nb) = strip(i + 1);
                for (lo, hi, tint) in [(-0.015, 0.009, 0x345580), (0.009, 0.014, 0xffe4a9)] {
                    s.tailored(
                        [
                            a + Vec3::Y * lo,
                            b + Vec3::Y * lo,
                            b + Vec3::Y * hi,
                            a + Vec3::Y * hi,
                        ],
                        [na, nb, nb, na],
                        tint,
                    );
                }
            }
        }
        _ => {}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn styling_combinations_emit_bounded_finite_meshes() {
        let mut scene = Scene::render_only();
        let mut style = Look::default();
        for hair in 0..Hair.options().len() {
            for ornament in 0..Ornament.options().len() {
                let k = hair * Ornament.options().len() + ornament;
                for part in crate::appearance::PARTS {
                    style.pick(part, k);
                }
                style.pick(Hair, hair);
                scene.reset_render(0.35 * k as f32);
                fitting(&mut scene, style, 0.12 * k as f32, k % 2 == 1);
                let count: usize = scene.parts.iter().map(|m| m.vertices.len()).sum();
                assert!(count < 60000, "{style:?} {count}");
                for v in scene.parts.iter().flat_map(|m| &m.vertices) {
                    assert!(v.position.is_finite() && v.normal.is_finite());
                    assert!(v.position.xz().length() < 1. && v.position.y < 2.1);
                }
            }
        }
    }
    #[test]
    fn fitting_matches_idle_player_vertices_and_colours() {
        let mut game = Game::default();
        game.look.pick(Hair, 4);
        game.look.pick(Top, 3);
        game.look.pick(Skin, 3);
        game.look.pick(Ornament, 2);
        game.face = 0.42;
        game.time = 1.;
        game.phase = 0.;
        let mut a = Scene::render_only();
        let mut b = Scene::render_only();
        a.reset_render(game.time);
        b.reset_render(game.time);
        fitting(&mut a, game.look, game.face, false);
        player_body(&mut b, &game, Vec2::ZERO, 0., Ride::Walk, false);
        assert_eq!(a.parts.len(), b.parts.len());
        for (a, b) in a.parts.iter().zip(&b.parts) {
            assert_eq!(a.vertices.len(), b.vertices.len());
            for (v, w) in a.vertices.iter().zip(&b.vertices) {
                assert_eq!(v.color, w.color);
                assert!(v.position.distance(w.position) < 0.0001);
            }
        }
    }
}
