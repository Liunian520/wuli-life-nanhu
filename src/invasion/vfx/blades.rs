//! Handheld models for the solo raid. One transform drives both the grip IK
//! and the custom blade facets in player and observer views.
use super::*;
mod finish;
use finish::Finish;
type View = Option<(Vec3, Vec3, Vec3, Vec3)>;
const METAL: [f32; 4] = [-2.; 4];

pub(in crate::invasion) fn blade_grips(raid: &Raid) -> Option<[Vec3; 2]> {
    if !raid.blade_active() {
        return None;
    }
    let p = pose(raid, false, None);
    Some([p.grip_l, p.grip_r])
}
pub(super) fn pose(raid: &Raid, first: bool, camera: View) -> WeaponPose {
    let b = raid.blade_pose().unwrap();
    let (eye, basis) = if first {
        let (eye, fwd, right, up) = camera.unwrap_or_else(|| {
            let (eye, fwd) = raid.aim_ray();
            let right = fwd.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
            (eye, fwd, right, right.cross(fwd))
        });
        (eye, Quat::from_mat3(&Mat3::from_cols(right, up, -fwd)))
    } else {
        (
            xyz(raid.player, raid.shoulder_height()),
            Quat::from_rotation_y(-raid.player_face),
        )
    };
    let ramp = |lo, hi| smoothstep_f32(lo, hi, b.phase);
    let pull = ramp(0., 0.22) - ramp(0.22, 0.435);
    let cut = ramp(0.235, 0.53) - ramp(0.56, 0.98);
    let thrust = (ramp(0.22, 0.42) - ramp(0.44, 0.85)) * if b.heavy { 1. } else { 0.68 };
    let pace = (raid.speed / 6.).clamp(0., 1.);
    let m = b.flourish;
    let claw = matches!(b.kind, 7 | 14);
    let draw = 1. - ease(raid.equip_anim);
    let backhand = !b.heavy && b.side > 0.;
    let x = 0.243 + 0.011 * raid.stride.cos() * pace + raid.sway.x;
    let y = -0.158
        + 0.008 * (raid.stride * 2.).sin() * pace
        + raid.sway.y
        + 0.004 * (raid.time * 2.4).sin();
    let (travel, sweep) = if backhand {
        (
            -0.139 * pull - 0.22 * thrust + 0.025 * cut,
            1.01 * pull - 0.77 * cut,
        )
    } else {
        (
            0.077 * pull - 0.283 * cut - 0.087 * thrust,
            -0.46 * pull + 1.31 * cut,
        )
    };
    let mut hand = vec3(
        x + travel,
        y + 0.061 * pull - 0.045 * cut + 0.076 * thrust,
        -0.419 + 0.06 * pull - 0.174 * thrust,
    ) + m.shift;
    if claw {
        hand += vec3(-0.034, 0.024, -0.071);
    }
    let ready = if first && !claw && b.kind != 10 {
        ease(1. - (m.shift.length() * 8. + cut + pull + thrust).min(1.))
    } else {
        0.
    };
    hand += vec3(-0.039, 0.021, -0.027) * ready;
    // Separate shoulder swings follow the player's travelled distance.
    // The camera stays stable, and the twin blades retain their own grips.
    let run = if first { raid.run_pose() } else { 0. };
    let swing = raid.stride.sin();
    let stride = run * vec3(-0.025 * swing, 0.035 * swing, -0.057 * swing);
    hand += stride + run * vec3(-0.018, -0.032, 0.);
    let hold = match b.kind {
        2 | 4 | 5 | 11 | 13 | 21 | 22 => 0.58,
        7 | 14 => -1.82,
        _ => 0.76,
    };
    let tilt = hold
        + (sweep + 0.21 * thrust) * if claw { -1. } else { 1. }
        + m.bank
        + run * (0.22 + 0.16 * swing);
    let forward = (if claw { 0.16 } else { -0.54 })
        + (if claw { 0.42 } else { -0.55 }) * thrust
        + 0.33 * pull
        + m.pitch
        + 0.34 * ready
        - run * (0.15 - 0.19 * raid.stride.cos());
    let yaw = (if claw { -0.19 } else { 0.19 }) + m.yaw;
    let rot = basis
        * Quat::from_rotation_z(tilt)
        * Quat::from_rotation_x(forward)
        * Quat::from_rotation_y(yaw + 0.1 * (raid.time * 1.4).sin());
    let scale = if first && claw {
        0.82
    } else if first {
        0.95
    } else {
        1.
    };
    let origin = eye + basis * hand;
    let support = -stride
        + run * vec3(0.019, -0.008, 0.)
        + if b.kind == 10 {
            let drive = if backhand || b.heavy { thrust } else { 0. };
            vec3(
                0.21 * drive,
                0.068 + 0.095 * drive + 0.06 * draw,
                -0.15 * drive,
            ) + b.offhand
        } else if first {
            // The free hand counter-swings with the stride, never with the blade.
            vec3(
                -0.009 * pace * raid.stride.cos() + 0.42 * raid.sway.x,
                0.004 * (raid.time * 2.4 + 0.45).sin()
                    + 0.006 * pace * (raid.stride * 2.).sin()
                    + 0.42 * raid.sway.y,
                0.008 * pace * raid.stride.sin(),
            )
        } else {
            Vec3::ZERO
        };
    let grip = if claw {
        vec3(0.007, 0.001, -0.016)
    } else {
        vec3(0.013, -0.005, 0.017)
    };
    let mut pose = WeaponPose {
        origin,
        rot,
        scale,
        muzzle: origin + rot * Vec3::Y * 0.31,
        grip_r: origin + rot * grip,
        grip_l: eye
            + basis
                * (vec3(
                    -0.212 - 0.055 * thrust,
                    -0.211 - 0.06 * cut - 0.06 * draw,
                    -0.405 + 0.04 * thrust,
                ) + support),
        optic: None,
        pump_slide: 0.,
    };
    if first {
        // Keep the ring in the wrist frame, independent of the turn angle.
        // Correct the entire grip about the real wrist, so rotating the
        // fingers around the ring can never pull the forearm backwards.
        let cam = hands::Frame {
            x: basis * Vec3::X,
            y: basis * Vec3::Y,
            z: basis * Vec3::Z,
        };
        let hand = hands::Hand::new(&pose, pose.grip_r, pose.grip_r, true, cam, Some(&b));
        let (_, elbow) = weapon_arm(eye, basis, hand.wrist);
        let fore = (hand.wrist - elbow).normalize();
        let axis = hand.axis();
        let angle = axis.angle_between(fore);
        let limit = if claw { 22_f32 } else { 32_f32 }.to_radians();
        let mut adjust = if angle > limit {
            Quat::IDENTITY.slerp(Quat::from_rotation_arc(axis, fore), 1. - limit / angle)
        } else {
            Quat::IDENTITY
        };
        // As the index straightens, swing the disc of rotation outside
        // the cuff. The index, ring and wrist move as one, even on reversal.
        if claw && m.release > 0. {
            let n = adjust * (pose.rot * Vec3::Z);
            let outward = (n - fore * (n.dot(fore) - 0.065).min(0.)).normalize();
            let align = Quat::from_rotation_arc(n, outward);
            adjust = Quat::IDENTITY.slerp(align, ease(m.release)) * adjust;
        }
        if angle > limit || (claw && m.release > 0.) {
            pose.rot = (adjust * pose.rot).normalize();
            pose.origin = hand.wrist + adjust * (pose.origin - hand.wrist);
            pose.grip_r = pose.origin + pose.rot * grip;
            pose.muzzle = pose.origin + pose.rot * Vec3::Y * 0.31;
        }
    }
    pose
}

pub(super) fn weapon_arm(eye: Vec3, basis: Quat, wrist: Vec3) -> (Vec3, Vec3) {
    let shoulder = eye + basis * vec3(0.29, -0.30, 0.045);
    let pole = basis * vec3(0.38, -0.89, 0.12);
    (
        shoulder,
        solve_two_bone_ik(shoulder, wrist, 0.34, 0.29, pole),
    )
}

// World-space grip motion and the spinning model share the same index joint.
const RING: Vec3 = Vec3::new(0.003, -0.11, 0.);
pub(super) fn index(pose: &WeaponPose, release: f32) -> Vec3 {
    let contact = vec3(0., 0.073, 0.009).lerp(vec3(-0.025, 0.047, 0.057), release);
    pose.origin + pose.rot * (contact * pose.scale)
}

fn ring_transform(pose: &WeaponPose, turn: f32, release: f32) -> (Vec3, Quat) {
    let q = pose.rot * Quat::from_rotation_z(PI + turn);
    (index(pose, release) - q * (RING * pose.scale), q)
}

// The open hand and the rotating handle share one animated point.
// It never depends on the angle of the spinning tool.
pub(super) fn pinch(release: f32) -> Vec3 {
    vec3(-0.013, 0.039, 0.).lerp(vec3(0.013, 0.072, 0.070), release)
}

struct Tool<'a> {
    batch: &'a mut VfxBatch,
    p: Vec3,
    q: Quat,
    scale: f32,
    finish: Option<Finish>,
}
impl Tool<'_> {
    fn tone(&self, index: usize, unpainted: u32) -> u32 {
        self.finish
            .map_or(unpainted, |surface| surface.colors[index])
    }
    fn at(&self, p: Vec3) -> Vec3 {
        self.p + self.q * (p * self.scale)
    }
    fn slab(&mut self, x: f32, y: f32, w: f32, h: f32, d: f32, col: u32) {
        self.batch.push_box_uv(
            self.at(vec3(x, y, 0.)),
            vec3(w, h, d) * self.scale,
            self.q,
            METAL,
            c(col),
        );
    }
    fn inlay(&mut self, a: Vec3, b: Vec3, rad: f32, col: u32) {
        self.batch.push_cyl_uv(
            self.at(a),
            self.at(b),
            rad * self.scale,
            rad * self.scale,
            METAL,
            c(col),
            8,
        );
    }
    fn pin(&mut self, x: f32, y: f32, rad: f32, col: u32) {
        self.inlay(vec3(x, y, -0.013), vec3(x, y, 0.013), rad, col);
        self.inlay(
            vec3(x, y, -0.014),
            vec3(x, y, 0.014),
            rad * 0.45,
            self.tone(3, 0x253144),
        );
    }
    fn face(&mut self, points: [Vec3; 4], col: u32) {
        let p = points.map(|v| self.at(v));
        let n = (p[1] - p[0])
            .cross(p[3] - p[0])
            .try_normalize()
            .unwrap_or(self.q * Vec3::Z);
        self.batch
            .quad_uv(p, [Vec2::splat(-2.); 4], c(col), n.extend(0.));
    }
    // Each station stores height, cutting edge and spine. A raised central
    // ridge, two ground bevels and a polished edge catch light separately.
    fn facets(&mut self, profile: &[(f32, f32, f32)], colors: [u32; 4]) {
        if let Some(surface) = self.finish {
            self.paint_facets(profile, surface);
            return;
        }
        for side in [1., -1.] {
            let row = |(y, l, r): (f32, f32, f32)| {
                let edge = vec3(l, y, 0.);
                let spine = vec3(r, y, 0.);
                let z = Vec3::Z * side * ((r - l) * 0.19).min(0.0075);
                [
                    edge,
                    edge.lerp(spine, 0.12) + z * 0.46,
                    edge.lerp(spine, 0.59) + z,
                    edge.lerp(spine, 0.94) + z * 0.51,
                    spine,
                ]
            };
            for pair in profile.windows(2) {
                let a = row(pair[0]);
                let b = row(pair[1]);
                for i in 0..4 {
                    let mut p = [a[i], a[i + 1], b[i + 1], b[i]];
                    if side < 0. {
                        p.reverse();
                    }
                    self.face(p, colors[i]);
                }
            }
        }
    }
    fn dagger(&mut self) {
        self.slab(0., 0., 0.035, 0.165, 0.031, self.tone(3, 0x1e354b));
        for j in -4..=4 {
            self.slab(
                0.,
                j as f32 * 0.014,
                0.039,
                0.006,
                0.033,
                self.tone(0, 0x385366),
            );
        }
        self.slab(0., -0.084, 0.045, 0.015, 0.035, self.tone(2, 0xe9a349));
        self.slab(0., 0.078, 0.107, 0.014, 0.03, self.tone(3, 0x243645));
        self.slab(0., 0.089, 0.071, 0.01, 0.025, self.tone(1, 0xe0a346));
        self.facets(
            &[
                (0.092, -0.026, 0.026),
                (0.127, -0.026, 0.026),
                (0.214, -0.021, 0.021),
                (0.295, -0.0004, 0.0004),
            ],
            [0xf7fffe, 0x96b3cf, 0x375370, 0xe6f6fa],
        );
        self.inlay(
            vec3(0.004, 0.105, 0.0078),
            vec3(0.004, 0.19, 0.0078),
            0.002,
            self.tone(2, 0xffc465),
        );
    }
    fn butterfly(&mut self, leaf: f32, swing: f32, turn: f32, release: f32) {
        // Hand IK stays in the wrist frame. Spin only the articulated model
        // around the moving pinch point over the index finger.
        let pin = pinch(0.);
        let contact = self.at(pinch(release));
        let base = self.q * Quat::from_rotation_z(turn);
        let root = contact - base * (pin * self.scale);
        let blade = base * Quat::from_rotation_z(leaf);
        let hinge = root + base * (vec3(-0.013, 0.081, 0.) * self.scale);
        let pivot = hinge + blade * (Vec3::X * (0.013 * self.scale));
        let second = pivot + blade * (Vec3::X * (0.013 * self.scale));
        let gold = self.tone(2, 0xffbd56);
        for side in [-1., 1.] {
            let x = 0.013 * side;
            if side < 0. {
                self.p = root;
                self.q = base;
            } else {
                self.q = base * Quat::from_rotation_z(swing);
                self.p = second - self.q * (vec3(x, 0.081, 0.) * self.scale);
            }
            self.slab(x, 0., 0.021, 0.177, 0.021, self.tone(3, 0x0f3443));
            self.slab(
                x + side * 0.008,
                0.,
                0.004,
                0.166,
                0.023,
                self.tone(2, 0x37c1b8),
            );
            for i in [-3, -2, -1, 0, 1, 2, 3] {
                self.slab(
                    x,
                    i as f32 * 0.021,
                    0.01,
                    0.012,
                    0.022,
                    self.tone(0, 0x248589),
                );
            }
            self.pin(x, 0.081, 0.009, gold);
            self.pin(x, -0.079, 0.006, gold);
            self.p = root;
            self.q = base;
        }
        self.p = pivot;
        self.q = blade;
        self.slab(0., 0., 0.032, 0.015, 0.012, self.tone(1, 0x3d6379));
        self.facets(
            &[
                (0.0, -0.008, 0.011),
                (0.021, -0.012, 0.019),
                (0.052, -0.02, 0.018),
                (0.117, -0.024, 0.009),
                (0.169, -0.016, -0.015),
            ],
            [0xdbfffe, 0x4bdacc, 0x286487, 0x97e7fc],
        );
        self.inlay(
            vec3(0.003, 0.025, 0.007),
            vec3(-0.004, 0.107, 0.007),
            0.0018,
            gold,
        );
    }
    fn ring(&mut self, x: f32, y: f32, r: f32, rim: f32, col: u32) {
        let at = |i: usize| {
            let a = i as f32 * std::f32::consts::TAU / 16.;
            vec3(x + r * a.cos(), y + r * a.sin(), 0.)
        };
        for i in 0..16 {
            self.inlay(at(i), at(i + 1), rim, col);
        }
    }
    // Split the blade into two bevelled rails around three open slots.
    // Both the inside edges and the sky through them stay visible on roll.
    fn openwork(&mut self, body: u32, trim: u32) {
        let steel = [0xfaffff, trim, body, 0xc2d6df];
        self.facets(&[(0.078, -0.028, 0.028), (0.099, -0.028, 0.028)], steel);
        for i in 0..3 {
            let y = 0.099 + i as f32 * 0.047;
            for side in [-1., 1.] {
                let station = |offset: f32, radius: f32| {
                    if side > 0. {
                        (y + offset, radius, 0.028)
                    } else {
                        (y + offset, -0.028, -radius)
                    }
                };
                self.facets(
                    &[
                        station(0., 0.),
                        station(0.008, 0.011),
                        station(0.027, 0.011),
                        station(0.035, 0.),
                    ],
                    steel,
                );
            }
            self.facets(
                &[(y + 0.035, -0.028, 0.028), (y + 0.047, -0.028, 0.028)],
                steel,
            );
        }
        self.facets(
            &[
                (0.24, -0.028, 0.028),
                (0.27, -0.024, 0.022),
                (0.319, 0.0015, 0.0025),
            ],
            steel,
        );
    }
    fn variant(&mut self, kind: u8, leaf: f32) {
        // Tip height, blade half-width, curve, spine flare, grip, anodised
        // metal and a bright trim colour. The cross section is shared.
        let (h, w, curve, flare, grip, body, trim) = match kind {
            3 => (0.243, 0.022, 0.012, -0.005, 0x274438, 0x46654f, 0xb4df84),
            4 => (0.363, 0.025, -0.001, 0.002, 0x4a261a, 0x48515f, 0xebc187),
            5 => (0.345, 0.034, -0.019, 0.011, 0x34333d, 0x413751, 0xf69158),
            6 => (0.281, 0.031, -0.039, 0.014, 0x572b2f, 0x973338, 0xffc050),
            7 => (0.213, 0.024, -0.086, 0.016, 0x1a354c, 0x1c4a8a, 0x91d8ff),
            8 => (0.333, 0.042, -0.022, 0.013, 0x263321, 0x4f653c, 0xf6c65e),
            9 => (0.344, 0.033, 0.089, 0.018, 0x512843, 0x6a3469, 0xec9cd2),
            11 => (0.369, 0.046, -0.015, 0.024, 0x643826, 0x874933, 0xffcb85),
            12 => (0.216, 0.026, 0.008, 0.003, 0x282d4c, 0x394da7, 0x97d7ff),
            13 => (0.396, 0.012, 0., 0., 0x49334d, 0x50677b, 0xffc26b),
            14 => (0.234, 0.029, -0.108, 0.018, 0x5a3420, 0xa14936, 0xffbb60),
            15 => (0.296, 0.049, 0.014, 0.026, 0x252830, 0x3b424c, 0xe4bd4c),
            16 => (0.304, 0.028, -0.005, 0.008, 0x4a3526, 0x5b6871, 0xf0bf95),
            17 => (0.311, 0.031, 0.006, 0.008, 0x334955, 0x526f78, 0x75e4e1),
            18 => (0.326, 0.036, -0.012, 0.014, 0x493e21, 0x817438, 0xfadd78),
            19 => (0.332, 0.033, 0.029, 0.011, 0x293e29, 0x47693c, 0xb7efa5),
            20 => (0.319, 0.028, 0.002, 0., 0x282336, 0x6754a3, 0xe2c4ff),
            21 => (0.359, 0.035, -0.061, 0.016, 0x4c242f, 0x8d2952, 0xff9291),
            _ => (0.373, 0.021, 0., 0., 0x164243, 0x286f85, 0x7deaea),
        };
        let grip = self.tone(3, grip);
        let body = self.tone(0, body);
        let trim = self.tone(2, trim);
        let curved = matches!(kind, 7 | 14);
        let folding = matches!(kind, 3 | 12);
        let wide = matches!(kind, 4 | 5 | 11 | 13 | 16);
        let guard = if wide {
            0.121
        } else if curved {
            0.066
        } else {
            0.053
        };
        self.slab(0., 0., 0.038, 0.167, 0.029, grip);
        self.slab(0., 0.074, guard, 0.013, 0.03, trim);
        self.slab(0., 0.082, guard * 0.88, 0.006, 0.028, grip);
        self.slab(0., -0.079, 0.041, 0.01, 0.031, trim);
        if matches!(kind, 17 | 19) {
            for i in -4..=3 {
                let y = i as f32 * 0.018;
                self.inlay(
                    vec3(-0.018, y, 0.015),
                    vec3(0.018, y + 0.014, 0.015),
                    0.005,
                    trim,
                );
            }
        } else {
            for y in [-0.059, 0.057] {
                self.slab(0., y, 0.04, 0.006, 0.031, body);
            }
        }
        if curved {
            self.ring(RING.x, RING.y, 0.027, 0.0075, body);
            self.ring(RING.x, RING.y, 0.021, 0.0036, trim);
            self.ring(RING.x, RING.y, 0.033, 0.0024, trim);
            // Twin rails and inset rivets on both faces of the grip.
            for sign in [-1., 1.] {
                self.slab(0.016 * sign, 0., 0.003, 0.14, 0.031, body);
            }
            for y in [-0.049, 0.045] {
                self.slab(0., y, 0.012, 0.012, 0.032, trim);
                self.slab(0., y, 0.007, 0.007, 0.034, body);
            }
            for y in [-0.023, -0.008, 0.007, 0.022] {
                for z in [-0.014, 0.014] {
                    self.inlay(
                        vec3(-0.009, y + 0.004, z),
                        vec3(0.009, y - 0.004, z),
                        0.0023,
                        trim,
                    );
                }
            }
        }
        if kind == 13 {
            self.ring(0.031, 0.04, 0.04, 0.005, trim);
        }
        if kind == 4 {
            self.ring(0.043, 0.101, 0.018, 0.004, trim);
        }
        if kind == 17 {
            for sign in [-1., 1.] {
                self.inlay(
                    vec3(0., -0.08, 0.),
                    vec3(0.045 * sign, -0.134, 0.007),
                    0.003,
                    trim,
                );
            }
        }
        if folding {
            self.pin(0., 0.08, 0.012, trim);
            let pivot = self.at(Vec3::Y * 0.08);
            self.q *= Quat::from_rotation_z(leaf);
            self.p = pivot - self.q * (Vec3::Y * 0.08 * self.scale);
        }
        if kind == 20 {
            self.openwork(body, trim);
            return;
        }
        let at = |u: f32| 0.078 + u * (h - 0.078);
        let section = |u: f32| {
            let center = curve * u.powi(if curved { 3 } else { 2 });
            let waist = if kind == 21 {
                0.013 * (u * 5.).sin()
            } else {
                0.
            };
            let mut span = w * (1. - if curved { u * 0.47 } else { 0. });
            if kind == 13 {
                span *= 1. - u * 0.55;
            }
            (at(u), center - span + waist, center + span + flare * u)
        };
        let mut shoulder = section(0.81);
        if matches!(kind, 11 | 15 | 18) {
            shoulder.2 -= 0.031;
        }
        if matches!(kind, 4 | 5 | 16) {
            shoulder.2 -= 0.013;
        }
        self.facets(
            &[
                section(0.),
                section(0.25),
                section(0.47),
                section(0.68),
                shoulder,
                (at(0.935), curve * 0.8 - w * 0.4, curve * 0.79 + w * 0.41),
                (h, curve - 0.0005, curve + 0.0005),
            ],
            [0xfaffff, trim, body, 0xc2d6df],
        );
        if matches!(kind, 5 | 19) {
            for j in 0..7 {
                let u = 0.095 + j as f32 * 0.064;
                let (y, _, x) = section(u);
                self.facets(
                    &[
                        (y, x - 0.005, x + 0.003),
                        (y + 0.005, x - 0.005, x + 0.011),
                        (y + 0.012, x - 0.004, x),
                    ],
                    [body, body, trim, trim],
                );
            }
        }
        if kind == 6 {
            let (_, _, x) = section(0.47);
            self.facets(
                &[
                    (at(0.30), x + 0.031, x + 0.032),
                    (at(0.45), x + 0.017, x + 0.037),
                    (at(0.51), x - 0.013, x + 0.025),
                    (at(0.59), x - 0.006, x + 0.003),
                ],
                [trim, trim, body, body],
            );
        }
        if kind != 13 {
            self.inlay(
                vec3(0.005, 0.097, 0.008),
                vec3(0.004 + curve * 0.08, at(0.36), 0.008),
                0.0024,
                grip,
            );
        }
    }
    fn dragon(&mut self) {
        let gold = self.tone(2, 0xffb642);
        self.slab(0., -0.016, 0.036, 0.2, 0.036, self.tone(3, 0x331c2c));
        for j in -5..=3 {
            self.slab(
                0.,
                j as f32 * 0.018,
                0.038,
                0.007,
                0.038,
                self.tone(0, 0x952f2c),
            );
        }
        self.slab(0., -0.117, 0.049, 0.022, 0.045, gold);
        self.slab(0., 0.074, 0.135, 0.016, 0.035, self.tone(3, 0x42263a));
        self.slab(-0.005, 0.082, 0.133, 0.006, 0.036, gold);
        self.facets(
            &[
                (0.08, -0.036, 0.034),
                (0.12, -0.04, 0.045),
                (0.16, -0.044, 0.038),
                (0.204, -0.049, 0.041),
                (0.269, -0.049, 0.055),
                (0.328, -0.035, 0.079),
                (0.383, 0.003, 0.073),
                (0.435, 0.058, 0.059),
            ],
            [0xffe5a3, 0x97352f, 0x30263e, 0xe48937],
        );
        for j in 0..5 {
            let y = 0.121 + j as f32 * 0.036;
            let k = j as f32 * 0.004;
            let a = vec3(-0.021 + k, y, 0.009);
            let b = vec3(0.01 + k, y + 0.019, 0.008);
            let p = vec3(0.031 + k, y - 0.002, 0.008);
            self.inlay(a, b, 0.003, gold);
            self.inlay(b, p, 0.003, self.tone(1, 0xd37828));
        }
        self.inlay(
            vec3(0.029, 0.294, 0.009),
            vec3(0.052, 0.368, 0.009),
            0.005,
            gold,
        );
        self.inlay(
            vec3(0.026, 0.295, 0.009),
            vec3(-0.022, 0.311, 0.009),
            0.0035,
            gold,
        );
        self.pin(0.013, 0.316, 0.011, self.tone(2, 0xffc34a));
        self.inlay(
            vec3(0.013, 0.316, 0.014),
            vec3(0.013, 0.316, 0.015),
            0.005,
            self.tone(1, 0xff5c25),
        );
    }
}
pub(super) fn twin_rotation(p: &WeaponPose, bank: f32, handle: f32) -> Quat {
    p.rot * Quat::from_rotation_z(-1.52 - 2. * bank + handle)
}
pub(super) fn render(batch: &mut VfxBatch, raid: &Raid, first: bool, camera: View) {
    let b = raid.blade_pose().unwrap();
    let p = pose(raid, first, camera);
    let mut model = Tool {
        batch,
        p: p.origin,
        q: p.rot,
        scale: p.scale,
        finish: Finish::new(b.kind, raid.outfit().1),
    };
    match b.kind {
        0 => model.dagger(),
        1 => {
            let m = b.flourish;
            model.butterfly(m.leaf, m.handle, m.turn, m.release);
        }
        2 => model.dragon(),
        10 => {
            model.scale *= 0.87;
            model.dagger();
            let basis = twin_rotation(&p, b.flourish.bank, b.flourish.handle);
            model.p = p.grip_l + basis * vec3(0., 0.014, -0.007);
            model.q = basis;
            model.dagger();
        }
        7 | 14 => {
            (model.p, model.q) = ring_transform(&p, b.flourish.turn, b.flourish.release);
            model.variant(b.kind, 0.);
        }
        kind => model.variant(kind, b.flourish.leaf),
    }
}

/// Fixed pose for the store. Reuse the actual hand-held meshes at rest.
pub(super) fn display(batch: &mut VfxBatch, id: u8) {
    display_skin(batch, id, 0);
}
pub(super) fn display_skin(batch: &mut VfxBatch, id: u8, skin: u8) {
    let mut m = Tool {
        batch,
        p: Vec3::ZERO,
        q: Quat::from_rotation_z(-PI / 2.),
        scale: 1.,
        finish: Finish::new(id, skin),
    };
    match id {
        0 => m.dagger(),
        1 => m.butterfly(0., 0., 0., 0.),
        2 => m.dragon(),
        10 => {
            m.dagger();
            m.p = vec3(0.04, -0.087, 0.);
            m.dagger();
        }
        _ => m.variant(id, 0.),
    }
}

#[cfg(test)]
#[test]
fn spinning_mesh_stays_on_the_index() {
    let pose = WeaponPose {
        origin: vec3(12., 1.65, -54.),
        rot: Quat::from_rotation_z(-1.9) * Quat::from_rotation_x(0.5),
        scale: 0.95,
        muzzle: Vec3::ZERO,
        grip_r: Vec3::ZERO,
        grip_l: Vec3::ZERO,
        optic: None,
        pump_slide: 0.,
    };
    for tick in 0..=120 {
        let f = tick as f32 / 120.;
        let release = (PI * f).sin();
        let (p, q) = ring_transform(&pose, 6. * PI * f, release);
        let center = p + q * (RING * pose.scale);
        assert!(center.distance(index(&pose, release)) < 0.00001);
        assert!((q * Vec3::Z).distance(pose.rot * Vec3::Z) < 0.00001);
    }
}

#[cfg(test)]
#[test]
fn wrist_stays_aligned_and_spins_clear_the_sleeve() {
    let camera = (Vec3::ZERO, Vec3::NEG_Z, Vec3::X, Vec3::Y);
    let cam = hands::Frame {
        x: Vec3::X,
        y: Vec3::Y,
        z: Vec3::Z,
    };
    for kind in 0..crate::armory::KNIVES.len() as u8 {
        let mut previous: Option<Quat> = None;
        for i in 0..=180 {
            let elapsed = Raid::inspection_time(kind) * i as f32 / 180.;
            let r = Raid::fitting(kind, 0, 0, Some(elapsed));
            let b = r.blade_pose().unwrap();
            let p = pose(&r, true, Some(camera));
            let hand = hands::Hand::new(&p, p.grip_r, p.grip_r, true, cam, Some(&b));
            let (_, elbow) = weapon_arm(Vec3::ZERO, Quat::IDENTITY, hand.wrist);
            let fore = (hand.wrist - elbow).normalize();
            assert!(
                hand.axis().dot(fore) > 33_f32.to_radians().cos(),
                "{kind} @ {elapsed}"
            );
            if let Some(q) = previous {
                let change = q.angle_between(p.rot).to_degrees();
                assert!(
                    change < 26.,
                    "wrist jumped by {change} for {kind} @ {elapsed}"
                );
            }
            previous = Some(p.rot);
            if matches!(kind, 7 | 14) && b.flourish.release > 0.98 {
                let normal = p.rot * Vec3::Z;
                let pivot = index(&p, b.flourish.release);
                assert!((pivot - hand.wrist).dot(normal) > 0.057);
                assert!((pivot - elbow).dot(normal) > 0.062);
            }
        }
    }
}


