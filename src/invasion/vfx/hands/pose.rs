//! Pose in the frame of the grasped object. Knuckles run from index to
//! little finger. All offsets below are in millimetres.
use super::*;

impl Hand {
    pub(in crate::invasion::vfx) fn free(p: Vec3, cam: Frame, motion: f32) -> Self {
        // Relaxed guard. Rotate the metacarpals together and bend each digit
        // about its own joints so breathing never stretches a fingertip.
        let wrist = p + cam.at(-43., -1., 42.);
        let rot = Quat::from_rotation_z(-0.64 - 0.06 * motion)
            * Quat::from_rotation_x(-0.40 + 0.05 * motion)
            * Quat::from_rotation_y(-0.36);
        let at = |x, y, z| {
            let v = rot * vec3(x, y, z);
            wrist + cam.at(v.x, v.y, v.z)
        };
        let fingers = std::array::from_fn(|i| {
            let (x, y, z, lengths, fan, bend) = [
                (29., 87., -1., [38., 23., 17.], 0.16, [0.16, 0.75, 1.17]),
                (9., 91., 2., [41., 25., 18.], 0.04, [0.28, 0.86, 1.37]),
                (-11., 86., 1., [37., 23., 16.], -0.05, [0.36, 1.08, 1.59]),
                (-29., 77., -3., [31., 18., 14.], -0.13, [0.48, 1.38, 1.93]),
            ][i];
            let mut v = vec3(x, y, z);
            std::array::from_fn(|joint| {
                let point = at(v.x, v.y, v.z);
                if joint < 3 {
                    let (s, c) = (bend[joint] + motion * (0.09 + 0.045 * joint as f32)).sin_cos();
                    v += vec3(fan, c, -s).normalize() * lengths[joint];
                }
                point
            })
        });
        Self {
            wrist,
            right: false,
            fingers,
            thumb: [
                at(20., 26., -5.),
                at(42., 44., -17.),
                at(55., 63., -25.),
                at(54. - 3. * motion, 83., -37. - 2. * motion),
            ],
        }
    }

    pub(in crate::invasion::vfx) fn axis(&self) -> Vec3 {
        let knuckles = self.fingers.iter().map(|d| d[0]).sum::<Vec3>() * 0.25;
        (knuckles - self.wrist).normalize()
    }

    // Solve to the row of knuckles, then place the wrist on the resulting
    // forearm. Keep fingertip contacts on the stock, magazine or second hilt.
    pub(in crate::invasion::vfx) fn support_arm(
        &mut self,
        shoulder: Vec3,
        pole: Vec3,
        free: bool,
    ) -> Vec3 {
        let center = self.fingers.iter().map(|p| p[0]).sum::<Vec3>() * 0.25;
        let len = (center - self.wrist).length().clamp(0.065, 0.094);
        let elbow = solve_two_bone_ik(shoulder, center, 0.34, 0.29 + len, pole);
        let axis = self.axis();
        let fore = (center - elbow).normalize();
        // Keep the elbow and knuckles fixed. The final bend also includes
        // the angle between the elbow-to-knuckle and elbow-to-wrist rays.
        let angle = axis.angle_between(fore);
        let limit = if free { 20_f32 } else { 24_f32 }.to_radians();
        if angle > limit {
            let adjust =
                Quat::IDENTITY.slerp(Quat::from_rotation_arc(axis, fore), 1. - limit / angle);
            if free {
                for p in self
                    .fingers
                    .iter_mut()
                    .flatten()
                    .chain(self.thumb.iter_mut())
                {
                    *p = self.wrist + adjust * (*p - self.wrist);
                }
            } else {
                let wrist = center - adjust * axis * len;
                let change = wrist - self.wrist;
                self.thumb[0] += 0.74 * change;
                self.thumb[1] += 0.32 * change;
                self.wrist = wrist;
            }
        }
        elbow
    }
    pub(in crate::invasion::vfx) fn hook(pose: &WeaponPose, release: f32) -> Self {
        // The spinning handle has its own angular transform; the hand stays
        // in the wrist frame. The index passes through the ring at all times.
        let f = Frame::grip(pose);
        let at = |x, y, z| pose.origin + f.at(x, y, z);
        let ring = blades::index(pose, release);
        let fingers = std::array::from_fn(|i| {
            if i == 0 {
                return [
                    at(20., 44., -24.).lerp(at(4., 34., -7.), release),
                    ring - f.z * 0.023,
                    ring,
                    ring + f.z * 0.015,
                ];
            }
            let j = (i - 1) as f32;
            let y = 23. - j * 20.;
            let curl = smoothstep_f32(j * 0.06, 1., release);
            let closed = [
                at(20. + j * 4., y, -24. + 2. * j),
                at(21. + j * 1.5, y - 1., 9. - j * 2.),
                at(5. + 2. * j, y - 3., 22. - j),
                at(-12. + 3. * j, y - 3., 18. - j),
            ];
            // Retract the three flexed fingers behind the plane of the
            // rotating handle. Stagger their joints toward the little finger.
            let spread = [
                at(5. + 3. * j, y - 10., -13. - 3. * j),
                at(-20. + 11. * j, y - 11., 8. - j),
                at(-8. + 13. * j, y - 11., 23. - 2. * j),
                at(9. + 12. * j, y - 10., 21. - 3. * j),
            ];
            std::array::from_fn(|k| closed[k].lerp(spread[k], curl))
        });
        let closed = [
            at(60., 33., -8.),
            at(40., 44., 13.),
            at(26., 33., 30.),
            at(13., 18., 36.),
        ];
        let spread = [
            at(48., 27., -8.),
            at(31., 48., 9.),
            at(14., 56., 16.),
            at(-2., 55., 14.),
        ];
        Self {
            wrist: at(97., 14., -14.).lerp(at(84., 7., -14.), release),
            right: true,
            fingers,
            thumb: std::array::from_fn(|i| closed[i].lerp(spread[i], release)),
        }
    }

    fn grip(p: Vec3, wrist: Vec3, f: Frame, right: bool, pinch: Option<(Vec3, f32)>) -> Self {
        let at = |x, y, z| p + f.at(x, y, z);
        let fingers = std::array::from_fn(|i| {
            let j = i as f32;
            let y = 33. - j * 20.;
            let closed = [
                at([33., 34., 32., 29.][i], y, [-1., -4., -1., 6.][i]),
                at(21., y - 4., -26. + j),
                at(-4. + j, y - 6., -25. + 0.65 * j),
                at(-21. + j, y - 7., -14. + j),
            ];
            let Some((q, release)) = pinch else {
                return closed;
            };
            let open = |x, y, z| q + f.at(x, y, z);
            let spread = if i == 0 {
                [
                    open(51., -10., -2.),
                    open(32., -3., -29.),
                    open(12., 0., -30.),
                    open(0., 0., -17.),
                ]
            } else {
                [
                    open(51. + j, -11. - j * 19., -2. + 2. * j),
                    open(32., -10. - j * 21., -31. + 4. * j),
                    open(11., -6. - j * 24., -40. + 6. * j),
                    open(-5. + j, -5. - j * 25., -39. + 8. * j),
                ]
            };
            std::array::from_fn(|k| closed[k].lerp(spread[k], release))
        });
        let mut thumb = [
            at(9., 11., 41.),
            at(-13., 30., 31.),
            at(-25., 40., 13.),
            at(-30., 27., -3.),
        ];
        let mut wrist = wrist;
        if let Some((q, release)) = pinch {
            let open = |x, y, z| q + f.at(x, y, z);
            let target = [
                open(37., -31., 37.),
                open(13., -18., 39.),
                open(-2., -5., 34.),
                open(0., 0., 17.),
            ];
            for (joint, goal) in thumb.iter_mut().zip(target) {
                *joint = joint.lerp(goal, release);
            }
            wrist = wrist.lerp(open(57., -55., 66.), release);
        }
        Self {
            wrist,
            right,
            fingers,
            thumb,
        }
    }

    pub(in crate::invasion::vfx) fn new(
        pose: &WeaponPose,
        p: Vec3,
        wrist: Vec3,
        right: bool,
        cam: Frame,
        blade: Option<&crate::invasion::extraction::BladePose>,
    ) -> Self {
        let f = Frame::grip(pose);
        if let Some(k) = blade {
            let m = k.flourish;
            if right && matches!(k.kind, 7 | 14) {
                return Self::hook(pose, m.release);
            }
            if !right && k.kind != 10 {
                return Self::free(p, cam, (k.phase * PI).sin() + m.release * 0.55);
            }
            let (f, center) = if right {
                (f, pose.origin)
            } else {
                let q = blades::twin_rotation(pose, m.bank, m.handle);
                (
                    Frame {
                        x: q * Vec3::NEG_X,
                        y: q * Vec3::Y,
                        z: q * Vec3::Z,
                    },
                    p + q * vec3(0., 0.014, -0.007),
                )
            };
            let pinch = (k.kind == 1).then(|| {
                (
                    pose.origin + pose.rot * (blades::pinch(m.release) * pose.scale),
                    m.release,
                )
            });
            return Self::grip(center, center + f.at(17., -33., 69.), f, right, pinch);
        }
        if right {
            // The firearm grip is about twice the section of a knife hilt.
            // Extend the index past the front edge, wrap the other fingers
            // around the ribs, and lay the thumb against the near face.
            let at = |x, y, z| p + f.at(x, y, z);
            return Self {
                wrist: wrist.lerp(at(26., -22., 81.), 0.74),
                right,
                fingers: std::array::from_fn(|i| {
                    if i == 0 {
                        return [
                            at(36., 27., -13.),
                            at(27., 29., -41.),
                            at(10., 30., -57.),
                            at(-3., 28., -52.),
                        ];
                    }
                    let j = i as f32 - 1.;
                    let y = 7. - j * 19.;
                    [
                        at(39. - j, y, -8. + 3. * j),
                        at(26., y - 3., -37. + j),
                        at(2., y - 4., -42. + j),
                        at(-18. + j, y - 3., -36. + j),
                    ]
                }),
                thumb: [
                    at(13., 7., 49.),
                    at(-13., 22., 43.),
                    at(-31., 23., 24.),
                    at(-34., 20., 2.),
                ],
            };
        }
        let at = |x, y, z| p + f.at(x, y, z);
        let fingers = std::array::from_fn(|i| {
            let j = i as f32;
            let z = (j - 1.5) * 19.;
            [
                at(6., -17., z),
                at(32., -12., z + 1.),
                at(45., 7., z + 2.),
                at(41., 24. - j, z + 4.),
            ]
        });
        Self {
            wrist,
            right,
            fingers,
            thumb: [
                at(-13., 0., 12.),
                at(-13., 16., -7.),
                at(-6., 24., -29.),
                at(2., 25., -48.),
            ],
        }
    }
}
