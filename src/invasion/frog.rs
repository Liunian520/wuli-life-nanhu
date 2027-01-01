//! Shared Milk-Frog kaiju kinematics (`FrogRig`) plus the solid shadow/reflection proxy
//! and ripped granite plaza boulder. The high-detail sculpted soft-clay Milk-Frog and its
//! expressive 2x2 face atlas are rendered in `vfx.rs` using `FrogRig`.
use super::*;

pub(super) const SCALE: f32 = 1.18;

pub(super) struct FrogRig {
    pub pos: Vec2,
    pub origin: Vec3,
    pub yaw: f32,
    pub bob: f32,
    pub squat: f32,
    pub body_pitch: f32,
    pub wobble: f32,
    pub walk_phase: f32,
    pub walk_weight: f32,
    pub total_scale: f32,
    pub enraged: bool,
    pub staggered: bool,
    pub laughing: bool,
    pub beam_charge: bool,
    pub beam_fire: bool,
    pub blink: bool,
    pub smash_u: f32,
    pub hit_flash: f32,
    pub charge_u: f32,
    pub hand_l: Vec3,
    pub hand_r: Vec3,
    pub boulder_pos: Vec3,
    pub time: f32,
    pub won: bool,
    pub mobility: BossMobility,
    pub mobility_u: f32,
    pub air_h: f32,
    pub belly_clutch: bool,
    pub sonic_laugh_u: f32,
    pub laugh_bend: f32,
    pub laugh_shudder: f32,
    pub song: song::Pose,
}

impl FrogRig {
    /// Local-to-world rotation matching `Scene::quad`'s `yaw` convention.
    #[inline]
    pub fn vertical_span(&self) -> (f32, f32) {
        let feet = self.lower_point(Vec3::ZERO).y;
        let crown = self.upper_point(vec3(0., 25.95, 0.42)).y;
        (feet, crown + 0.35)
    }

    pub fn yaw_quat(&self) -> Quat {
        Quat::from_rotation_y(-self.yaw)
    }

    #[inline]
    pub fn upper_rot_local(&self) -> Quat {
        Quat::from_rotation_z(self.wobble) * Quat::from_rotation_x(self.body_pitch)
    }

    #[inline]
    pub fn scale_pivot(&self) -> Vec3 {
        xyz(self.pos, ground(self.pos))
    }

    /// Transform a lower-body point (legs/feet) in frog-local coords (before bob) to world space.
    pub fn lower_point(&self, local: Vec3) -> Vec3 {
        let base = xyz(self.pos, self.origin.y - self.bob) + self.yaw_quat() * local;
        let pivot = self.scale_pivot();
        pivot + (base - pivot) * self.total_scale
    }

    /// Shared organic walking/idle leg joints (hip, knee, ankle) in frog-local space.
    pub fn leg_joints(&self, side: f32) -> (Vec3, Vec3, Vec3) {
        let w = self.walk_weight;
        let phase = self.walk_phase + if side > 0. { 0. } else { PI };
        let stride_z = phase.sin() * 2.85 * w;
        let lift = (-phase.cos()).max(0.) * 2.25 * w;
        let splay = if self.song.weight > 0. {
            self.song.weight * 1.49
        } else if self.belly_clutch {
            self.laugh_bend.clamp(0., 1.)
        } else {
            0.
        };
        let hip = vec3(
            side * (2.57 + 0.60 * splay),
            9.4 + self.bob,
            0.05 + stride_z * 0.14,
        );
        let knee = vec3(
            side * (3.08 + 0.95 * splay + self.song.weight * 0.92 + 0.18 * w * phase.cos()),
            4.9 + self.bob * 0.55 + lift * 0.72 - 0.85 * splay
                + 1.35 * self.song.weight
                + 0.28 * self.song.dip,
            -0.36 + self.squat * 0.52 + 0.95 * splay
                - 1.42 * self.song.weight
                - 0.26 * self.song.dip
                + stride_z * 0.65
                + lift * 0.35,
        );
        let ankle = vec3(
            side * (3.70 + 0.85 * splay + 0.45 * self.song.weight),
            0.76 + lift,
            -0.62 + stride_z,
        );
        (hip, knee, ankle)
    }

    /// Transform a torso-local point (y includes torso coords ~6.8..25.8) to world space.
    pub fn upper_point(&self, local: Vec3) -> Vec3 {
        let pivot_local = vec3(0., 9.0, 0.);
        let pitched = pivot_local + self.upper_rot_local() * (local - pivot_local);
        let unscaled = self.origin + self.yaw_quat() * pitched;
        let sp = self.scale_pivot();
        sp + (unscaled - sp) * self.total_scale
    }

    /// Transform a torso-local direction/normal to world space.
    pub fn upper_normal(&self, n: Vec3) -> Vec3 {
        (self.yaw_quat() * (self.upper_rot_local() * n)).normalize_or_zero()
    }

    /// Anchor positions (in torso-local coords) for rotating Boss Weak-Point Cores (`弱点光核`).
    pub fn weak_anchor_world(&self, anchor: usize) -> Vec3 {
        let local = match anchor % 4 {
            0 => vec3(-5.9, 17.5, 2.8), // Left shoulder
            1 => vec3(5.9, 17.5, 2.8),  // Right shoulder
            2 => vec3(0., 13.2, 5.48),  // Belly core
            _ => vec3(0., 26.3, 1.0),   // Crown core
        };
        self.upper_point(local)
    }

    /// World-space mouth center for beam charge/fire emission.
    pub fn mouth_world(&self) -> Vec3 {
        self.upper_point(vec3(0., 22.72, 3.25))
    }
}

impl Raid {
    pub(super) fn frog_rig(&self) -> FrogRig {
        let t = self.time;
        let song = self.song_pose();
        let won = self.outcome == Result::Won;
        let enraged = self.enraged();
        let staggered = self.stagger_timer > 0. || self.interrupted;
        let sonic_on = self.sonic_laugh_active();
        let sonic_u = if sonic_on {
            self.sonic_laugh_progress()
        } else {
            0.
        };
        let taunt_laugh = !sonic_on && (self.outcome == Result::Lost || self.laugh_timer > 0.);
        let laughing = sonic_on || taunt_laugh;
        let belly_clutch = sonic_on || self.laugh_timer > 0.;

        // Faithful 2-beat belly-laugh curve matching video (0.00..4.35s):
        // windup (0..0.16), Beat 1 head-back (0.16..0.34, 0.56..0.74),
        // Beat 2 deep forward bend (0.34..0.56, 0.74..0.95), recovery (0.95..1.0).
        let (sonic_pitch, sonic_wobble, sonic_squat, laugh_bend, laugh_shudder, hand_in) =
            if sonic_on {
                let env = if sonic_u < 0.16 {
                    ease(sonic_u / 0.16)
                } else if sonic_u > 0.95 {
                    1. - ease((sonic_u - 0.95) / 0.05)
                } else {
                    1.0
                };
                let b2_a = ease((sonic_u - 0.30) / 0.08) * (1. - ease((sonic_u - 0.52) / 0.08));
                let b2_b = ease((sonic_u - 0.70) / 0.08) * (1. - ease((sonic_u - 0.92) / 0.05));
                let bend = (b2_a + b2_b).clamp(0., 1.);
                let shudder = (t * 15.0 * TAU).sin() * env;
                let pitch = if sonic_u < 0.16 {
                    -0.14 * env
                } else {
                    (-0.34 + (0.68 - (-0.34)) * bend) * env + shudder * 0.055
                };
                let tilt = 0.22 * bend * (sonic_u * TAU * 2.1).sin();
                let sq = if sonic_u < 0.16 {
                    0.6 * env
                } else {
                    (0.4 + 2.6 * bend) * env
                };
                (pitch, tilt, sq, bend * env, shudder, env)
            } else if self.laugh_timer > 0. {
                let sh = (t * 14.0 * TAU).sin() * 0.6;
                (
                    -0.18 + sh * 0.06,
                    0.08 * (t * 6.5).sin(),
                    1.1,
                    0.35,
                    sh,
                    1.0,
                )
            } else if taunt_laugh {
                (
                    -0.16 + (t * 10.).sin() * 0.08,
                    0.,
                    0.,
                    0.,
                    (t * 10.).sin() * 0.5,
                    0.,
                )
            } else {
                (0., 0., 0., 0., 0., 0.)
            };

        let beam_charge = self.beam_charging();
        let beam_fire = self.beam_firing();
        let shrink = if won { ease(self.end_time / 1.85) } else { 0. };

        let smash_u = if self.smash() && !staggered {
            ease((self.cycle - 0.65) / 0.9) * (1. - ease((self.cycle - 3.0) / 0.5))
        } else {
            0.
        };
        let smash_drop = if self.smash() && !staggered {
            ease((self.cycle - 2.65) / 0.35)
        } else {
            0.
        };
        let stomp_leap = if self.stomp() && (0.65..1.55).contains(&self.cycle) {
            let u = (self.cycle - 0.65) / 0.9;
            (u * PI).sin() * 11.5
        } else {
            0.
        };
        let stomp_slam = if self.stomp() && (1.5..1.95).contains(&self.cycle) {
            2.4 * (1. - (self.cycle - 1.5) / 0.45)
        } else {
            0.
        };
        let mob = self.mobility;
        let mob_u = self.mobility_u;
        let mob_crouch = match mob {
            BossMobility::Leap if mob_u < 0.22 => ease(mob_u / 0.22) * 4.2,
            BossMobility::Leap if mob_u > 0.80 => (1. - ease((mob_u - 0.80) / 0.20)) * 3.4,
            BossMobility::ChargeDash if mob_u < 0.30 => ease(mob_u / 0.30) * 2.8,
            _ => 0.,
        };
        let mob_air = match mob {
            BossMobility::Leap | BossMobility::BlinkHop => self.mobility_air_h,
            _ => 0.,
        };
        let dash_active = mob == BossMobility::ChargeDash && (0.30..0.88).contains(&mob_u);
        let leap_airborne = mob == BossMobility::Leap && (0.22..0.80).contains(&mob_u);
        let blink_airborne = mob == BossMobility::BlinkHop;

        let intro_fall = 34. * (1. - unit(t / 1.25).powi(2));
        let intro_crouch = ease((t - 1.65) / 0.78) * (1. - ease((t - 2.45) / 1.13));
        let w = if song.weight > 0. {
            song.step
        } else if dash_active {
            1.0
        } else {
            self.frog_walk_weight
        };
        let wp = if song.weight > 0. {
            song.yaw * 2.
        } else {
            self.frog_walk_phase
        };
        let squat = 1.6 * (1. - unit((t - 1.25).abs() / 0.35))
            + 1.6 * smash_drop
            + 3.0 * intro_crouch
            + stomp_slam
            + mob_crouch
            + sonic_squat
            + song.dip
            + if staggered { 1.9 } else { 0. };
        let laugh_rock = if sonic_on {
            laugh_shudder * 0.45
        } else if laughing {
            (t * 9.5).sin() * 0.55
        } else {
            0.
        };
        let gait_sway = wp.sin() * 0.075 * w;
        let gait_bob = (wp * 2.).cos().abs() * 0.65 * w;
        let wobble = if song.weight > 0. {
            song.lean
        } else if sonic_on {
            sonic_wobble
        } else if staggered {
            (t * 11.).sin() * 0.14
        } else if blink_airborne {
            ((mob_u * PI).sin()) * 0.30 * self.mobility_bank_sign
        } else if belly_clutch {
            sonic_wobble
        } else {
            gait_sway
        };
        let bob =
            (t * if enraged { 3.8 } else { 2.7 }).sin() * 0.18 - squat + laugh_rock + gait_bob;

        let body_pitch = if song.weight > 0. {
            song.pitch
        } else if staggered {
            -0.22 + (t * 6.5).sin() * 0.06
        } else if sonic_on {
            sonic_pitch
        } else if dash_active {
            0.34
        } else if leap_airborne {
            let lu = (mob_u - 0.22) / 0.58;
            (0.5 - lu) * 0.52
        } else if beam_fire || beam_charge {
            0.14
        } else if laughing {
            sonic_pitch
        } else if smash_u > 0. {
            -0.1 + 0.35 * smash_drop
        } else {
            0.09 * w
        };

        let arm_target = |side: f32| {
            if song.weight > 0. {
                // Reach around the flanks before drawing the palms inward.
                let low = vec3(side * 7.1, 9.9, 2.);
                let high = vec3(
                    side * (2.36 - 0.44 * song.kick),
                    13.53 + 0.38 * song.kick,
                    -5.55,
                );
                low.lerp(high, song.weight) + Vec3::X * side * 3.4 * (song.weight * PI).sin()
            } else if sonic_on {
                let rest = vec3(side * 7.1, 9.9, 2.0);
                let beat1 = vec3(side * 2.05, 12.6 + (t * 14.0 * TAU).sin() * 0.28, 5.83);
                let beat2 = vec3(side * 1.55, 11.4 + (t * 15.0 * TAU).sin() * 0.22, 5.75);
                let clutch = beat1.lerp(beat2, laugh_bend);
                rest.lerp(clutch, hand_in)
            } else if belly_clutch {
                vec3(side * 1.95, 12.6 + (t * 14.0 * TAU).sin() * 0.25, 5.83)
            } else if laughing {
                vec3(side * 2.8, 13.2 + (t * 10.).sin() * 0.45, 7.55)
            } else if staggered {
                vec3(side * 8.4, 10.6 + (t * 5.).sin() * 0.5, 2.2)
            } else if leap_airborne {
                let u = (mob_u - 0.22) / 0.58;
                let lift = ease(u / 0.25) * ease((1. - u) / 0.22);
                vec3(side * 7.1, 9.9, 2.0).lerp(vec3(side * 9.2, 23.8, 4.2), lift)
            } else if dash_active {
                vec3(side * 7.8, 12.2, 6.8 + (t * 18. + side).sin() * 1.4)
            } else if blink_airborne {
                vec3(side * 7.1, 9.9, 2.0).lerp(vec3(side * 9.4, 18.2, 1.4), (mob_u * PI).sin())
            } else if smash_u > 0. {
                let raised = vec3(side * 5.2, 26.8 - smash_drop * 11.5, 2.6 + smash_drop * 6.5);
                vec3(side * 7.1, 9.9, 2.0).lerp(raised, smash_u)
            } else if beam_fire || beam_charge {
                vec3(side * 8.6, 15.8 + (t * 14.).sin() * 0.35, 3.4)
            } else if self.stomp() && stomp_leap > 0.2 {
                vec3(side * 7.1, 9.9, 2.0).lerp(vec3(side * 8.8, 22.8, 2.0), ease(stomp_leap / 8.0))
            } else {
                let arm_swing = (wp + if side > 0. { PI } else { 0. }).sin() * 2.6 * w;
                vec3(
                    side * 7.1,
                    9.9 + (t * 2.6 + side).sin() * 0.34 + arm_swing.abs() * 0.38,
                    2.0 + (t * 1.8).cos() * 0.38 + arm_swing,
                )
            }
        };

        let boulder_pos = vec3(0., 29.6 - smash_drop * 11.8, 2.5 + smash_drop * 6.8)
            .lerp(vec3(0., 3.5, 5.2), 1. - smash_u);

        let charge_u = if self.charging() {
            unit((self.cycle - 0.65) / SMASH_HIT)
        } else {
            0.
        };

        let origin = xyz(
            self.frog_pos,
            intro_fall + stomp_leap + mob_air + ground(self.frog_pos) + bob,
        );
        let blink = song.weight == 0. && !laughing && !staggered && t % 4.1 < 0.11;
        FrogRig {
            pos: self.frog_pos,
            origin,
            yaw: self.facing + song.yaw,
            song,
            bob,
            squat,
            body_pitch,
            wobble,
            walk_phase: wp,
            walk_weight: w,
            total_scale: SCALE * (1. - 0.94 * shrink),
            enraged,
            staggered,
            laughing,
            beam_charge,
            beam_fire,
            blink,
            smash_u,
            hit_flash: self.hit_flash,
            charge_u,
            hand_l: arm_target(-1.),
            hand_r: arm_target(1.),
            boulder_pos,
            time: t,
            won,
            mobility: mob,
            mobility_u: mob_u,
            air_h: mob_air,
            belly_clutch,
            sonic_laugh_u: sonic_u,
            laugh_bend,
            laugh_shudder,
        }
    }
}

#[inline]
fn bez2(p0: Vec3, ctrl: Vec3, p1: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    p0 * (u * u) + ctrl * (2.0 * u * t) + p1 * (t * t)
}

fn oval(s: &mut Scene, center: Vec3, r: Vec3, col: u32, n: usize) {
    let point = |i: usize, j: usize| {
        let a = i as f32 * TAU / n as f32;
        let b = (j as f32 * 2. / n as f32 - 0.5) * PI;
        let v = vec3(a.sin() * b.cos(), b.sin(), a.cos() * b.cos());
        (center + v * r, (v / r).normalize())
    };
    for j in 0..n / 2 {
        for i in 0..n {
            let v = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            s.tailored(v.map(|p| p.0), v.map(|p| p.1), col);
        }
    }
}

/// Giant jagged granite boulder ripped from the Boxue forecourt (magma glow aura is drawn in `vfx.rs`).
fn ripped_boulder(s: &mut Scene, center: Vec3, charge_u: f32) {
    let r = 4.6 + 1.4 * charge_u;
    let offsets = [
        (vec3(0., 0., 0.), vec3(r, r * 0.85, r * 0.9), 0x8d8377),
        (
            vec3(r * 0.45, r * 0.3, r * 0.2),
            vec3(r * 0.65, r * 0.55, r * 0.6),
            0x736b62,
        ),
        (
            vec3(-r * 0.5, -r * 0.15, r * 0.3),
            vec3(r * 0.6, r * 0.5, r * 0.55),
            0xa89b8b,
        ),
        (
            vec3(0.2, r * 0.55, -r * 0.35),
            vec3(r * 0.55, r * 0.45, r * 0.5),
            0x7e756b,
        ),
        (
            vec3(-r * 0.3, -r * 0.45, -r * 0.3),
            vec3(r * 0.5, r * 0.4, r * 0.48),
            0x6b6259,
        ),
    ];
    for (off, rad, col) in offsets {
        oval(s, center + off, rad, col, 10);
    }
}

impl Raid {
    /// Clean inset solid silhouette proxy for `light.rs` shadows & lake reflections,
    /// plus the solid ripped granite boulder during Building Smash.
    pub(super) fn frog(&self, s: &mut Scene) {
        let rig = self.frog_rig();
        let body_col = if rig.enraged { 0xd96b1b } else { 0xf9bc2d };
        let paw_col = 0x65442b;
        let inset = 0.54;

        s.yaw = rig.yaw;
        s.origin = xyz(rig.pos, rig.origin.y - rig.bob);
        let mark = street::mark(s);

        // Simplified slim solid legs following the exact quadratic Bezier curve of `vfx.rs`.
        let ts = [0.0f32, 0.35, 0.70, 1.0];
        let leg_r = [1.45f32, 0.95, 0.70, 0.50];
        for side in [-1., 1.] {
            let (hip, knee, ankle) = rig.leg_joints(side);
            for k in 0..3 {
                s.rod(
                    bez2(hip, knee, ankle, ts[k]),
                    bez2(hip, knee, ankle, ts[k + 1]),
                    leg_r[k] * inset,
                    leg_r[k + 1] * inset,
                    body_col,
                    8,
                );
            }
            oval(
                s,
                ankle + vec3(0., -0.06, 0.52),
                vec3(1.10, 0.38, 1.50) * inset,
                paw_col,
                8,
            );
        }

        s.origin.y += rig.bob;
        let torso_mark = street::mark(s);
        // Inset core pear body and head for accurate shadow volume.
        oval(
            s,
            vec3(0., 13.6, 0.),
            vec3(5.65, 6.4, 4.85) * 0.84,
            body_col,
            12,
        );
        oval(
            s,
            vec3(0., 22.4, 0.08),
            vec3(2.84, 3.82, 2.55) * 0.84,
            body_col,
            10,
        );

        for side in [-1., 1.] {
            let arm = naiwa::Arm::new(&rig, side);
            s.rod(arm.root, arm.elbow, 0.65, 0.58, body_col, 8);
            s.rod(arm.elbow, arm.palm, 0.58, 0.39, body_col, 8);
        }

        // Solid boulder rocks (full size — rendered once here for shadow + solid look).
        // Keep these proxies in silhouettes and reflections only. The painted
        // mesh is rendered separately, so a bent knee must never expose a rod.
        for (i, part) in s.parts[mark.0..].iter_mut().enumerate() {
            let start = if i == 0 { mark.1 } else { 0 };
            for v in &mut part.vertices[start..] {
                v.normal.w = -77.;
            }
        }
        if rig.smash_u > 0.05 {
            ripped_boulder(s, rig.boulder_pos, rig.charge_u);
        }

        // Apply pitch/wobble to upper proxy (and boulder).
        if rig.body_pitch.abs() > 0.005 || rig.wobble.abs() > 0.005 {
            let pivot_local = vec3(0., 9.0, 0.);
            let q = rig.yaw_quat() * rig.upper_rot_local() * rig.yaw_quat().inverse();
            let pivot = s.origin + rig.yaw_quat() * pivot_local;
            for (i, m) in s.parts[torso_mark.0..].iter_mut().enumerate() {
                let skip = if i == 0 { torso_mark.1 } else { 0 };
                for v in m.vertices.iter_mut().skip(skip) {
                    v.position = pivot + q * (v.position - pivot);
                    v.normal = (q * v.normal.truncate()).extend(v.normal.w);
                }
            }
        }

        if (rig.total_scale - 1.).abs() > 0.001 {
            let pivot = rig.scale_pivot();
            for (i, m) in s.parts[mark.0..].iter_mut().enumerate() {
                let skip = if i == 0 { mark.1 } else { 0 };
                for v in m.vertices.iter_mut().skip(skip) {
                    v.position = pivot + (v.position - pivot) * rig.total_scale;
                }
            }
        }

        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}
