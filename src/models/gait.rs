//! Distance-driven foot contacts, pelvis and shoulder motion in actor space.
use super::*;
use crate::traversal::{Pose, ease};

pub(crate) fn cadence(speed: f32) -> f32 {
    PI / (0.54 + 0.148 * speed.min(8.6))
}

// A short visual follow-through. The difference from actual velocity gives
// the direction of acceleration, including braking and cornering.
#[derive(Default)]
pub(crate) struct Follow(Option<Vec2>);

impl Follow {
    pub(crate) fn step(&mut self, velocity: Vec2, dt: f32) {
        let previous = self.0.unwrap_or_default();
        let next = previous.lerp(velocity, 1. - (-18. * dt).exp());
        self.0 = Some(if next.length_squared() < 0.0001 {
            Vec2::ZERO
        } else {
            next
        });
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Gait {
    direction: Vec3,
    phase: f32,
    stride: f32,
    moving: f32,
    run: f32,
    pub offset: Vec3,
    turn: Quat,
    relax: f32,
    bank: f32,
    grips: Option<[Vec3; 2]>,
}

impl Gait {
    pub fn player(g: &Game, origin: Vec3, armed: bool) -> Self {
        let local = Quat::from_rotation_y(g.face);
        let grips = if armed {
            g.raid
                .carry_grips()
                .map(|pair| pair.map(|p| local * (p - origin)))
        } else {
            None
        };
        let v = g.motion.follow.0.unwrap_or(g.velocity);
        let mut gait = Self::new(local * xyz(v, 0.), g.phase, g.time, grips);
        if !armed {
            let load = local * xyz((g.velocity - v).clamp_length_max(3.), 0.);
            gait.bank = load.x * 0.041;
            gait.turn = Quat::from_rotation_z(-gait.bank)
                * Quat::from_rotation_x(load.z * 0.036)
                * gait.turn;
        }
        gait
    }

    pub(super) fn walker(phase: f32, weight: f32, time: f32) -> Self {
        // Route animations provide a normalized stride and their own clock.
        Self::new(-Vec3::Z * (weight * 3.5), phase, time, None)
    }

    fn new(v: Vec3, phase: f32, time: f32, grips: Option<[Vec3; 2]>) -> Self {
        let speed = v.length();
        let direction = v.normalize_or_zero();
        let moving = ease(speed / 2.8);
        let run = ease((speed - 3.8) / 4.);
        let stride = moving / cadence(speed);
        let armed = grips.is_some();
        let sway = moving * (phase - 0.13).cos();
        let push = moving * (phase - 0.18).sin() * -direction.z;
        let idle = 1. - moving;
        let breath = (time * 1.86).sin() * idle;
        let relax = (time * 1.13).sin() * idle;
        // Walking vaults over the planted foot. Running compresses on
        // support and rises in flight, reversing the vertical rhythm.
        let beat = (phase * 2. + 0.15).cos();
        let offset = vec3(
            (0.031 - 0.016 * run) * sway + 0.018 * relax,
            moving * ((0.023 - 0.055 * run) * beat - 0.024 - 0.014 * run) + 0.003 * breath
                - 0.003 * idle,
            0.,
        );
        let turn =
            Quat::from_rotation_z(-0.032 * sway - 0.065 * moving * direction.x + 0.025 * relax)
                * Quat::from_rotation_x(
                    (0.061 * moving + 0.113 * run) * direction.z - if armed { 0.064 } else { 0. }
                        + 0.012 * breath
                        + 0.017 * moving * (phase * 2. - 0.6).sin(),
                )
                * Quat::from_rotation_y(if armed {
                    -0.24 + 0.052 * push
                } else {
                    (0.155 + 0.049 * run) * push + 0.038 * relax
                });
        Self {
            direction,
            phase,
            stride,
            moving,
            run,
            offset,
            turn,
            relax,
            bank: 0.,
            grips,
        }
    }

    pub(crate) fn contacts(g: &Game) -> [Vec4; 2] {
        if g.bike
            || g.driving
            || g.bird
            || g.wildlife.watching
            || g.vehicle_action.is_some()
            || g.motion.immersion() > 0.
            || g.motion.climbing()
            || g.vy != 0.
            || g.motion.stance != traversal::Stance::Stand
        {
            return [Vec4::ZERO; 2];
        }
        let y = g.h + street::ground(g.p);
        let world = Quat::from_rotation_y(-g.face);
        let walk = Self::player(g, xyz(g.p, y + 0.048), false);
        [-1., 1.].map(|side| {
            let ankle = walk.leg(side).0[2];
            let p = g.p + (world * (ankle - Vec3::Z * 0.06)).xz();
            vec4(p.x, p.y, y, 1. - ease((ankle.y - 0.096) / 0.17))
        })
    }

    pub fn leg(self, side: f32) -> ([Vec3; 3], f32) {
        // Signed phase around mid-stance. Move back exactly one metre per
        // metre travelled while planted, then round both ends of the step.
        let phase = (self.phase + if side > 0. { PI } else { 0. }).rem_euclid(TAU) - PI;
        let a = phase.abs();
        let plant = 0.86 - 0.34 * self.run;
        let roll = 0.41 + 0.19 * self.run;
        let path = if a < plant {
            a
        } else if a < plant + roll {
            a - 0.5 * (a - plant).powi(2) / roll
        } else {
            let t = (PI - a) / (PI - plant - roll);
            (plant + 0.5 * roll) * t * (1.5 - 0.5 * t * t)
        };
        let swing = ease((a - plant) / (PI - plant));
        // At a run the heel recovers behind the knee before swinging through.
        let travel = self.stride * phase.signum() * path
            + 0.153 * self.run * swing * swing * self.direction.z.abs();
        // Roll off the toe, draw up the heel, then show the sole briefly
        // before landing. The toe and heel have different lever lengths.
        let cycle = if phase < 0. { phase + TAU } else { phase };
        let u = ((cycle - plant) / (TAU - 2. * plant)).clamp(0., 1.);
        let toe = ease(u / 0.27) * (1. - ease((u - 0.30) / 0.29));
        let heel = ease((u - 0.57) / 0.21) * (1. - ease((u - 0.78) / 0.22));
        let pitch = self.moving * self.direction.z * ((0.59 + 0.41 * self.run) * toe - 0.21 * heel);
        let (sin, cos) = pitch.sin_cos();
        let rock = (0.144 * (cos - 1.) + (0.09 * sin).max(-0.206 * sin)).max(0.);
        let lift = self.moving * swing * (0.133 + 0.136 * self.run) + rock;
        let mut ankle = vec3(
            side * (0.116 - 0.020 * self.moving),
            0.096 + lift,
            0.034 * side * (1. - self.moving),
        ) - self.direction * travel;
        ankle.z -= self.direction.x.abs() * (side * 0.092 + swing * 0.075) * self.moving;
        let hip = self.offset
            + vec3(
                0.094 * side,
                0.878 + 0.007 * side * self.relax + 0.011 * self.moving * phase.cos(),
                0.124 * ankle.z,
            );
        let length = 0.398 + 0.013 * self.moving + 0.006 * self.run;
        // Round the last few millimetres of extension. A hard IK limit
        // snaps the knee straight just before the heel touches down.
        let reach = 0.5 * hip.distance(ankle) + 0.001;
        let soft = (0.012 - (length - reach).abs()).max(0.);
        let length = length.max(reach) + soft * soft / 0.048;
        let knee = Pose::joint(hip, ankle, vec3(side * 0.102, 0., -1.), length);
        ([hip, knee, ankle], pitch)
    }

    pub fn arm(self, side: f32) -> [Vec3; 3] {
        let shoulder = self.offset + Vec3::Y * 0.878 + self.turn * vec3(side * 0.19, 0.485, -0.028);
        if let Some(pair) = self.grips {
            let hand = pair[usize::from(side > 0.)];
            let elbow = Pose::joint(shoulder, hand, vec3(0.38 * side, -1., 0.7), 0.315);
            return [shoulder, elbow, hand];
        }
        // Swing fixed-length segments rather than steering the palm in a
        // straight line. The forearm trails the elbow on both reversals.
        let drive = side * self.moving * -self.direction.z;
        let lead = drive * (self.phase - 0.08).sin();
        let trail = drive * (self.phase - 0.39).sin();
        let rest = side * self.relax;
        let upper = -0.14 - 0.34 * self.run + (0.49 + 0.39 * self.run) * lead + 0.045 * rest;
        let lower = 0.33
            + 0.16 * self.moving
            + 0.54 * self.run
            + (0.58 + 0.30 * self.run) * trail
            + 0.067 * rest;
        let segment = |angle: f32, spread: f32| {
            let (s, c) = angle.sin_cos();
            vec3(spread, -c, -s).normalize() * 0.305
        };
        let elbow = shoulder + segment(upper, side * (0.211 + 0.076 * self.run) - 0.47 * self.bank);
        let hand = elbow
            + segment(
                lower,
                -side * (0.035 + 0.21 * self.run * (0.55 + 0.45 * trail)),
            );
        [shoulder, elbow, hand]
    }

    // The head is built inside the torso mesh. Counter the pending torso
    // rotation at the neck, keeping a little nod and looking into turns.
    pub(super) fn gaze(self, glance: f32, nod: f32) -> Quat {
        self.turn.inverse()
            * Quat::from_rotation_y(glance - 1.25 * self.bank)
            * Quat::from_rotation_x(nod - 0.046 * self.run)
    }

    pub(super) fn curl(self, side: f32) -> f32 {
        let swing = side * self.moving * (self.phase - 0.48).sin();
        0.21 + 0.12 * self.moving + 0.48 * self.run + 0.085 * swing
    }

    pub(super) fn pack(self, s: &mut Scene, mark: street::Mark) {
        if self.moving == 0. {
            return;
        }
        // The top of the bag hangs from the straps. Its lower edge trails
        // the ribcage and swings away slightly with each footfall.
        let world = Quat::from_rotation_y(-s.yaw);
        let pivot = s.origin + world * vec3(0., 1.421, 0.14);
        let sway = self.moving * (self.phase - 0.62).cos();
        let lift = self.moving * (0.015 + 0.027 * self.run) * (1. - (2. * self.phase - 0.7).cos());
        let rot =
            Quat::from_rotation_z(-0.034 * sway - 0.22 * self.bank) * Quat::from_rotation_x(-lift);
        street::pose(s, mark, pivot, world * rot * world.inverse(), Vec3::ZERO);
    }

    pub fn torso(self, s: &mut Scene, mark: street::Mark, yaw: f32) {
        let world = Quat::from_rotation_y(-yaw);
        street::pose(
            s,
            mark,
            s.origin + Vec3::Y * 0.878,
            world * self.turn * world.inverse(),
            Vec3::ZERO,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_transfers_weight_without_drifting_or_lifting_shoes() {
        let idle = |time| Gait::new(Vec3::ZERO, 2.4, time, None);
        let (a, b) = (idle(1.), idle(4.));
        assert!((a.offset.x - b.offset.x).abs() > 0.025);
        for side in [-1., 1.] {
            assert_eq!(a.leg(side).0[2], b.leg(side).0[2]);
            assert_eq!(a.leg(side).1, 0.);
            assert!(a.arm(side)[2].distance(b.arm(side)[2]) > 0.03);
        }
    }

    #[test]
    fn full_support_tracks_the_ground_and_rolling_soles_clear_it() {
        for speed in [4.2, 7.7] {
            for dir in [Vec3::X, -Vec3::Z, Vec3::Z, vec3(-0.8, 0., -0.6)] {
                let frame = |phase| Gait::new(dir * speed, phase, 0., None);
                for side in [-1., 1.] {
                    let center = if side > 0. { 0. } else { PI };
                    let anchor = frame(center).leg(side).0[2];
                    for i in -10..=10 {
                        let p = i as f32 * 0.05;
                        let (leg, pitch) = frame(center + p).leg(side);
                        assert_eq!(pitch, 0.);
                        assert!(anchor.distance(leg[2] + dir * (p / cadence(speed))) < 1e-5);
                    }
                    for i in 0..360 {
                        let angle = i as f32 * TAU / 360.;
                        let gait = frame(angle);
                        let ([_, _, ankle], pitch) = gait.leg(side);
                        for z in [-0.206, 0.09] {
                            let sole = ankle + Quat::from_rotation_x(pitch) * vec3(0., -0.144, z);
                            assert!(sole.y >= -0.04801);
                        }
                        let [a, b, c] = gait.arm(side);
                        assert!((a.distance(b) - 0.305).abs() < 1e-5);
                        assert!((b.distance(c) - 0.305).abs() < 1e-5);
                        let next = frame(angle + TAU);
                        assert!(ankle.distance(next.leg(side).0[2]) < 1e-5);
                    }
                }
            }
        }
    }

    #[test]
    fn stopping_settles_and_turns_lead_with_the_head() {
        for fps in [13, 60, 91] {
            let mut g = Game::default();
            let dt = 1. / fps as f32;
            g.face = 0.;
            g.velocity = pt(0., -4.2);
            for _ in 0..fps {
                g.motion.follow.step(g.velocity, dt);
            }
            g.velocity = pt(3., -3.);
            g.motion.follow.step(g.velocity, dt);
            let turn = Gait::player(&g, Vec3::ZERO, false);
            assert!((turn.turn * turn.gaze(0., 0.) * -Vec3::Z).x > 0.);
            g.velocity = Vec2::ZERO;
            g.motion.follow.step(g.velocity, dt);
            assert!(Gait::player(&g, Vec3::ZERO, false).moving > 0.);
            for _ in 0..fps {
                g.motion.follow.step(g.velocity, dt);
            }
            assert_eq!(Gait::player(&g, Vec3::ZERO, false).moving, 0.);
        }
    }

    #[test]
    fn feet_trade_contact_and_grips_follow_the_gun() {
        let mut g = Game::default();
        g.velocity = dir(g.face) * 4.2;
        let [left, right] = Gait::contacts(&g);
        assert!(left.w < 0.1 && right.w > 0.99);
        g.phase = PI;
        let [left, right] = Gait::contacts(&g);
        assert!(right.w < 0.1 && left.w > 0.99);
        let grips = [vec3(0.12, 1.35, -0.55), vec3(0.15, 1.24, -0.19)];
        for i in 0..32 {
            let gait = Gait::new(-Vec3::Z * 4.2, i as f32 * TAU / 32., 0., Some(grips));
            for (side, grip) in [-1., 1.].into_iter().zip(grips) {
                let [a, b, c] = gait.arm(side);
                assert_eq!(c, grip);
                assert!(a.distance(b) < 0.335 && b.distance(c) < 0.335);
            }
        }
    }

    #[test]
    fn smooth_cadence_and_stationary_contact() {
        assert!((cadence(5.001) - cadence(4.999)).abs() < 0.001);
        for v in [-Vec3::Z * 4.2, Vec3::Z * 5., Vec3::X * 7.7] {
            let frame = |distance| Gait::new(v, distance * cadence(v.length()), 0., None);
            let ([_, _, foot], _) = frame(0.).leg(1.);
            let ([_, _, next], _) = frame(0.01).leg(1.);
            assert!((foot.y - 0.096).abs() < 0.0001);
            assert!((next - foot + v.normalize() * 0.01).length() < 0.0001);
            assert!(frame(0.).leg(-1.).0[2].y > foot.y + 0.12);
            for i in 0..120 {
                let pose = frame(i as f32 * 0.03);
                for side in [-1., 1.] {
                    let ([a, b, c], _) = pose.leg(side);
                    assert!(b.is_finite() && a.distance(b) < 0.445 && c.distance(b) < 0.445);
                    assert!(pose.arm(side).iter().all(|p| p.is_finite()));
                }
            }
        }
    }
}
