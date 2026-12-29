//! A first-person vault uses the same clock and ledge as the foot solver.
//! Both passes use this mount, so neither the weapon nor an extra pair of
//! hands survives the hand-off below the frame.
use super::*;

pub(in crate::invasion::vfx) enum Mount {
    Grip(ViewBasis),
    Brace { t: f32, rise: f32, edge: Vec3 },
}

impl Mount {
    pub(in crate::invasion::vfx) fn sample(raid: &Raid, view: ViewBasis) -> Self {
        let Some((t, rise, edge)) = raid.mantle else {
            return Self::Grip(view);
        };
        if !raid.extracting() || rise < 0.25 || t <= 0. || t >= 1. {
            return Self::Grip(view);
        }
        if (0.15..=0.79).contains(&t) {
            return Self::Brace { t, rise, edge };
        }
        let down = ease(t / 0.15) * ease((1. - t) / 0.21);
        let (eye, fwd, right, up) = view;
        // Lower the entire rig about the shooting shoulder. The muzzle tips
        // first and the hands follow, leaving the screen before changing pose.
        let turn =
            Quat::from_axis_angle(right, -0.86 * down) * Quat::from_axis_angle(fwd, 0.28 * down);
        let shift = right * (0.095 * down) - up * (0.46 * down * down);
        Self::Grip((eye + shift, turn * fwd, turn * right, turn * up))
    }
}

impl Hand {
    pub(in crate::invasion::vfx) fn brace(
        eye: Vec3,
        cam: Frame,
        side: f32,
        t: f32,
        rise: f32,
        edge: Vec3,
    ) -> Self {
        let right = side > 0.;
        let tall = smoothstep_f32(0.42, 1.58, rise);
        // The support hand catches first. The trigger hand leaves earlier.
        let delay = if right { 0.048 } else { 0. };
        let reach = smoothstep_f32(0.15 + delay, 0.33 + delay, t);
        let push = smoothstep_f32(0.33, 0.66 + 0.045 * tall, t);
        let release = smoothstep_f32(0.57 - delay, 0.79 - delay, t);
        let weight = reach * (1. - release);
        let arc = (PI * reach).sin();

        // Lock the wrist to the actual lip while it is visible. A low vault
        // or a look away can put the lip below the near plane. In that case
        // keep the reach and push readable in the lower part of the view.
        let delta = edge - eye;
        let forward = xyz(delta.xz(), 0.)
            .try_normalize()
            .unwrap_or_else(|| Vec3::Y.cross(cam.x).normalize_or_zero());
        let across = forward.cross(Vec3::Y);
        let depth = -cam.z.dot(delta);
        let up = delta.dot(cam.y) / depth.max(0.1);
        let pin = smoothstep_f32(0.18, 0.335, depth)
            * smoothstep_f32(0.45, 0.81, across.dot(cam.x))
            * (1. - smoothstep_f32(0.18, 0.47, cam.x.dot(delta).abs()))
            * smoothstep_f32(-0.94, -0.48, up)
            * (1. - smoothstep_f32(0.20, 0.58, up))
            * smoothstep_f32(0.10, 0.29, delta.xz().length());
        let press = smoothstep_f32(0.32, 0.47, t) * (1. - release);
        let anchor =
            edge + across * (side * 0.207) - forward * 0.028 + Vec3::Y * (0.033 - 0.003 * press);
        // A very low lip can be in view only when looking nearly straight
        // down. Preserve the contact ray without extending a metre of sleeve.
        let anchor = eye + (anchor - eye).clamp_length_max(0.72);
        let guard = eye
            + cam.at(
                side * (202. + 25. * push),
                -126. - 112. * push + 47. * tall,
                -468. + 108. * push,
            );
        let rest = eye + cam.at(side * (278. + 46. * release), -508., -177.);
        let wrist = rest.lerp(guard.lerp(anchor, pin), weight)
            + cam.y * (0.115 * arc + 0.04 * (PI * release).sin());

        // Local +Y runs down the fingers, +Z out of the back of the glove.
        let flat = |x, y, z| Quat::from_mat3(&Mat3::from_cols(x, y, z));
        let mount = flat(cam.x, -cam.z, cam.y).slerp(flat(across, forward, Vec3::Y), pin * weight);
        let tilt = -0.08 + (1. - pin) * (0.45 - 0.13 * push);
        let turn = mount
            * Quat::from_rotation_z(side * (0.13 + 0.23 * release))
            * Quat::from_rotation_x(tilt + 0.67 * (1. - reach) + 0.36 * release);
        let at = |p: Vec3| wrist + turn * (p * 0.001);
        let curl = 0.42 * (1. - reach) + release;
        let fingers = std::array::from_fn(|i| {
            let (x, y, z, fan, lengths) = [
                (29., 87., -1., 0.19, [38., 23., 17.]),
                (9., 91., 2., 0.06, [41., 25., 18.]),
                (-11., 86., 1., -0.07, [37., 23., 16.]),
                (-29., 77., -3., -0.22, [31., 18., 14.]),
            ][i];
            let mut p = vec3(-side * x, y, z);
            std::array::from_fn(|joint| {
                let point = at(p);
                if joint < 3 {
                    let bend = [0.05, 0.125, 0.22][joint]
                        + curl * [0.18, 0.70, 1.06][joint] * (0.85 + 0.1 * i as f32);
                    let (sin, cos) = bend.sin_cos();
                    p += vec3(-side * fan, cos, -sin).normalize() * lengths[joint];
                }
                point
            })
        });
        let thumb = [
            vec3(21., 26., -5.),
            vec3(46., 42., -8.),
            vec3(62., 60., -12.),
            vec3(67. - 8. * curl, 80., -15. - 4. * curl),
        ]
        .map(|v| at(vec3(-side * v.x, v.y, v.z)));
        Self {
            wrist,
            right,
            fingers,
            thumb,
        }
    }
}
