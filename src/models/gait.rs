//! Distance-driven foot contacts, pelvis and shoulder motion in actor space.
use super::*;
use crate::traversal::{Pose, ease};

pub(crate) fn cadence(speed: f32) -> f32 {
    PI / (0.54 + 0.148 * speed.min(8.6))
}

#[derive(Clone, Copy)]
pub(crate) struct Gait {
    direction: Vec3,
    phase: f32,
    stride: f32,
    moving: f32,
    run: f32,
    pub offset: Vec3,
    pub turn: Quat,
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
        Self::new(local * xyz(g.velocity, 0.), g.phase, g.time, grips)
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
        let breath = (time * 1.86).sin() * (1. - moving);
        let offset = vec3(
            (0.029 - 0.014 * run) * sway,
            (0.019 + 0.012 * run) * moving * (phase * 2. - 0.22).cos()
                - 0.016 * moving
                - 0.012 * run
                + 0.0045 * breath,
            0.,
        );
        let turn = Quat::from_rotation_z(-0.031 * sway - 0.065 * moving * direction.x)
            * Quat::from_rotation_x(
                0.054 * moving * direction.z - 0.095 * run - if armed { 0.064 } else { 0. }
                    + 0.005 * breath,
            )
            * Quat::from_rotation_y(if armed {
                -0.24 + 0.052 * push
            } else {
                0.147 * push
            });
        Self {
            direction,
            phase,
            stride,
            moving,
            run,
            offset,
            turn,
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
        let (s, c) = self.phase.sin_cos();
        let wave = s * side;
        // The stance path is nearly linear at contact. Shorten ground time
        // when sprinting without speeding up the return stroke abruptly.
        let travel = self.stride * wave * (1. + 0.15 * wave * wave)
            / (1. + (0.25 + 0.58 * self.run) * wave * wave);
        let release = -0.06 + 0.53 * self.run;
        let swing = ease((release - c * side) / (1. + release));
        let lift = self.moving * swing * (0.135 + 0.115 * self.run);
        let pitch = self.moving * swing * (0.58 * wave + 0.18) * self.direction.z;
        let mut ankle =
            vec3(side * (0.116 - 0.02 * self.moving), 0.096 + lift, 0.) - self.direction * travel;
        // Outward arc clears the planted ankle on lateral cross-steps.
        ankle.z -= self.direction.x.abs() * (side * 0.092 + swing * 0.075) * self.moving;
        let hip = self.offset + vec3(0.094 * side, 0.878, ankle.z * 0.105);
        // Let the leg straighten at rest and keep a small bend through contact.
        let length = 0.397 + 0.011 * self.moving + 0.009 * self.run;
        let knee = Pose::joint(hip, ankle, vec3(side * 0.075, 0., -1.), length);
        ([hip, knee, ankle], pitch)
    }

    pub fn arm(self, side: f32) -> [Vec3; 3] {
        let shoulder = self.offset + Vec3::Y * 0.878 + self.turn * vec3(side * 0.19, 0.485, -0.028);
        let hand = if let Some(pair) = self.grips {
            pair[usize::from(side > 0.)]
        } else {
            let swing = (self.phase - 0.23).sin() * side * self.moving;
            let reach = swing * -self.direction.z * (0.228 + 0.045 * self.run);
            let flex = 0.088 + 0.16 * self.run;
            shoulder
                + vec3(
                    0.068 * side + self.direction.x * swing * 0.046,
                    -0.555 + 0.18 * self.run + reach * reach * 0.85 + flex * reach,
                    -flex - reach,
                )
        };
        let elbow = Pose::joint(shoulder, hand, vec3(0.38 * side, -1., 0.7), 0.315);
        [shoulder, elbow, hand]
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
