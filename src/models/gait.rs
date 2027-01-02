//! Distance-driven foot contacts, pelvis and shoulder motion in actor space.
use super::*;
use crate::traversal::{Pose, ease};

pub(super) const MAX_STEP: f32 = 0.78;

pub(crate) fn cadence(speed: f32) -> f32 {
    PI / (0.54 + 0.148 * speed.min(8.6))
}

// A short visual follow-through. The difference from actual velocity gives
// the direction of acceleration, including braking and cornering.
#[derive(Default)]
pub(crate) struct Follow(Option<Vec2>);

impl Follow {
    pub(crate) fn speed(&self) -> f32 {
        self.0.unwrap_or_default().length()
    }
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
    pub(super) pedestrian: bool,
    moving: f32,
    run: f32,
    pub offset: Vec3,
    turn: Quat,
    relax: f32,
    bank: f32,
    grips: Option<[Vec3; 2]>,
    air: traversal::AirPose,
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
        let mut air = g.motion.air;
        if air.weight > 0. {
            // Both shoulders and the pelvis follow the same root transform.
            // Blend targets, not resolved joints, to preserve the bone lengths.
            // Hold the contact point in world space while the hips continue
            // forward, including a landing across a change of heading.
            air.plant_delta = (local * xyz(air.plant_delta, 0.)).xz();
            gait.air = air;
            let drop = vec3(
                0.,
                -0.102 * air.tuck - 0.143 * air.absorb,
                0.061 * air.absorb,
            );
            gait.offset = gait.offset.lerp(drop, air.weight);
            let turn = Quat::from_rotation_x(air.lean()) * Quat::from_rotation_y(air.twist());
            gait.turn = gait.turn.slerp(turn, air.weight);
        }
        gait
    }

    pub(super) fn walker(phase: f32, weight: f32, time: f32) -> Self {
        // Route animations provide a normalized stride and their own clock.
        Self::new(-Vec3::Z * (weight * 3.5), phase, time, None)
    }

    pub(super) fn pedestrian(phase: f32, weight: f32, time: f32) -> Self {
        let mut walk = Self::new(Vec3::ZERO, phase, time, None);
        let moving = ease(weight / 0.77);
        let shift = 0.032 * (phase - 0.15).cos();
        let drive = phase.sin();
        let beat = (2. * phase - 0.17).cos();
        walk.direction = -Vec3::Z;
        walk.pedestrian = true;
        walk.stride = MAX_STEP * weight / PI;
        walk.moving = moving;
        walk.relax *= 1. - moving;
        walk.offset = walk
            .offset
            .lerp(vec3(shift, 0.017 * beat - 0.014, 0.), moving);
        // Pelvis and shoulders counter-rotate. The head stays level.
        walk.turn = walk.turn.slerp(
            Quat::from_rotation_z(-0.022 * (phase - 0.28).cos())
                * Quat::from_rotation_x(-0.034 + 0.008 * beat)
                * Quat::from_rotation_y(0.097 * drive),
            moving,
        );
        walk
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
            pedestrian: false,
            moving,
            run,
            offset,
            turn,
            relax,
            bank: 0.,
            grips,
            air: Default::default(),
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
        if self.pedestrian {
            return self.walk_leg(side, phase);
        }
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
        let mut hip = self.offset
            + vec3(
                0.094 * side,
                0.878 + 0.007 * side * self.relax + 0.011 * self.moving * phase.cos(),
                0.124 * ankle.z,
            );
        let mut length = 0.398 + 0.013 * self.moving + 0.006 * self.run;
        let mut pitch = pitch;
        let w = self.air.weight;
        if w > 0. {
            hip = hip.lerp(self.offset + vec3(0.098 * side, 0.878, 0.), w);
            ankle = ankle.lerp(self.air.ankle(side) + xyz(self.air.plant_delta, 0.), w);
            pitch += (self.air.shoe(side) - pitch) * w;
            length += (0.397 - length) * w;
        }
        let knee = Self::knee(hip, ankle, length, side * 0.102);
        ([hip, knee, ankle], pitch)
    }

    fn knee(hip: Vec3, ankle: Vec3, length: f32, lateral: f32) -> Vec3 {
        // Round the last few millimetres of extension. A hard IK limit
        // snaps the knee straight just before the heel touches down.
        let reach = 0.5 * hip.distance(ankle) + 0.001;
        let soft = (0.012 - (length - reach).abs()).max(0.);
        let length = length.max(reach) + soft * soft / 0.048;
        Pose::joint(hip, ankle, vec3(lateral, 0., -1.), length)
    }

    fn walk_leg(self, side: f32, phase: f32) -> ([Vec3; 3], f32) {
        // Heel strike precedes opposite toe-off by about 4% of a cycle. During
        // support keep the active heel, sole or toe fixed in world space.
        const HEEL: f32 = -1.51;
        const TOE: f32 = 1.90;
        let p = if phase < HEEL { phase + TAU } else { phase };
        let air = (p - TOE).max(0.) / (TAU + HEEL - TOE);
        let m = self.moving;
        let (travel, pitch, lift) = if p <= TOE {
            let heel = 1. - ease((p - HEEL) / 0.52);
            let toe = ((p - 1.).max(0.) / (TOE - 1.)).powi(2);
            (self.stride * p, 0.22 * heel - 0.59 * toe, 0.)
        } else {
            // Hermite return with matching foot velocity at both ends.
            let t = air;
            let travel = self.stride
                * (TOE
                    + (HEEL - TOE) * ease(t)
                    + (TAU + HEEL - TOE) * t * (1. - t) * (1. - 2. * t));
            // Carry the heel's angular velocity into the air. The knee
            // folds early, then opens gradually before the next heel strike.
            let roll = (1. - t / 0.15).max(0.);
            let pitch = -0.87 + 0.28 * roll * roll + 1.09 * ease((t - 0.15) / 0.70);
            let lift = 0.031 * (PI * t).sin().powi(2) + 0.029 * (TAU * t).sin().powi(2);
            (travel, pitch, lift)
        };
        let pitch = m * pitch;
        let (sin, cos) = pitch.sin_cos();
        // Use the lower sole corner for support. Smooth the heel/toe
        // transition only in flight, even during a slow start or stop.
        let pivot = if pitch > 0. { 0.09 } else { -0.206 };
        let blend = 0.06 * m * (PI * air).sin().powi(2);
        let rock = 0.144 * (cos - 1.) - 0.058 * sin + 0.148 * (sin * sin + blend * blend).sqrt();
        let ankle = vec3(
            side * (0.116 - 0.033 * m),
            0.096 + lift * m + rock,
            travel + pivot * (1. - cos) + 0.144 * sin + 0.034 * side * (1. - m),
        );
        let hip = self.offset
            + vec3(
                side * 0.094,
                0.878 + 0.007 * side * self.relax + 0.006 * m * phase.cos(),
                0.039 * m * phase.sin(),
            );
        let knee = Self::knee(hip, ankle, 0.396, side * 0.046);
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
        let drive = side * self.moving * (-self.direction.z);
        let lead = drive * (self.phase - 0.08).sin();
        let trail = drive * (self.phase - 0.39).sin();
        let rest = side * self.relax;
        let upper = -0.14 - 0.34 * self.run + (0.49 + 0.39 * self.run) * lead + 0.045 * rest;
        let lower = 0.33
            + 0.16 * self.moving
            + 0.54 * self.run
            + (0.58 + 0.30 * self.run) * trail
            + 0.067 * rest;
        // The wrist changes direction a little after the elbow. Keep the arm
        // softly flexed even at full backswing. IK grips exit above unchanged.
        let follow = (self.phase - 0.66).cos() * drive;
        let lower = lower + 0.073 * follow + 0.032 * self.relax;
        let lower = upper + (lower - upper).clamp(0.17, 1.83);
        let (upper, lower) = if self.pedestrian {
            (
                -0.13 + 0.335 * lead + 0.036 * rest,
                0.235 + 0.42 * trail + 0.05 * rest,
            )
        } else {
            (upper, lower)
        };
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
        if self.air.weight > 0. {
            let hand = hand.lerp(shoulder + self.air.hand(side), self.air.weight);
            let hand = shoulder + (hand - shoulder).clamp_length_max(0.608);
            let elbow = Pose::joint(shoulder, hand, vec3(side * 0.40, -0.72, 0.89), 0.305);
            return [shoulder, elbow, hand];
        }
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
        0.21 + 0.12 * self.moving + 0.48 * self.run + 0.085 * swing + 0.047 * side * self.relax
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
    fn running_jump_keeps_the_support_foot_moving_relative_to_the_hips() {
        let mut g = Game {
            velocity: -Vec2::Y * 4.2,
            ..Default::default()
        };
        for _ in 0..60 {
            g.foot_step(1. / 60., false, false);
        }
        g.foot_step(1. / 60., true, false);
        while !g.motion.grounded {
            g.foot_step(1. / 60., false, false);
        }
        let mut history = Vec::new();
        for _ in 0..4 {
            let pose = Gait::player(&g, Vec3::ZERO, false);
            history.push([-1., 1.].map(|s| pose.leg(s).0[2].z + g.p.y));
            g.foot_step(1. / 60., false, false);
        }
        assert!(
            (0..2).any(|i| (history[0][i] - history[3][i]).abs() < 0.06),
            "{history:?}"
        );
    }

    #[test]
    fn jumping_rig_keeps_joints_connected_through_takeoff_and_recovery() {
        for phase in [0., PI, 1.2, 4.6] {
            let mut g = Game {
                velocity: -Vec2::Y * 6.8,
                phase,
                ..Default::default()
            };
            for _ in 0..30 {
                g.motion.follow.step(g.velocity, 1. / 60.);
            }
            let mut last = Gait::player(&g, Vec3::ZERO, false);
            for i in 0..164 {
                g.foot_step(1. / 144., i == 0, false);
                let pose = Gait::player(&g, Vec3::ZERO, false);
                for side in [-1., 1.] {
                    let [a, b, c] = pose.arm(side);
                    assert!(
                        b.distance(last.arm(side)[1]) < 0.11,
                        "elbow snap at {i} {phase} {side}"
                    );
                    assert!(
                        (a.distance(b) - 0.305).abs() < 0.001
                            && (c.distance(b) - 0.305).abs() < 0.001
                    );
                    let [hip, knee, ankle] = pose.leg(side).0;
                    for length in [hip.distance(knee), knee.distance(ankle)] {
                        assert!((0.395..0.448).contains(&length), "{length}");
                    }
                }
                last = pose;
            }
            assert_eq!(g.motion.air.weight, 0.);
        }
    }
    #[test]
    fn walking_soles_stay_planted_at_route_speed() {
        for (walker, width) in [(Walker::Student(3), 0.875), (Walker::Teacher(2), 1.1)] {
            for speed in [1.06, 1.28, 1.56] {
                for fps in [13, 60, 91] {
                    for i in -fps..=fps {
                        let time = i as f32 / fps as f32;
                        let distance = time * speed;
                        let (phase, weight) = walker.steps(distance, speed);
                        if !(-1.51..=1.90).contains(&phase) {
                            continue;
                        }
                        let ([_, _, ankle], pitch) = Gait::pedestrian(phase, weight, time).leg(1.);
                        let pivot = if pitch > 0. { 0.09 } else { -0.206 };
                        let sole = ankle + Quat::from_rotation_x(pitch) * vec3(0., -0.144, pivot);
                        assert!((sole.y + 0.048).abs() < 1e-5);
                        assert!(((sole.z - pivot) * width - distance).abs() < 1e-5);
                    }
                }
            }
        }
    }

    #[test]
    fn walking_transfers_weight_before_toe_off_and_swings_opposite_arm() {
        for weight in [0.05, 0.35, 0.78, 0.88] {
            let mut both = 0;
            for i in 0..360 {
                let phase = i as f32 * TAU / 360.;
                let gait = Gait::pedestrian(phase, weight, 0.);
                let mut planted = 0;
                for side in [-1., 1.] {
                    let ([hip, knee, ankle], pitch) = gait.leg(side);
                    let floor = [-0.206, 0.09].map(|z| {
                        (ankle + Quat::from_rotation_x(pitch) * vec3(0., -0.144, z)).y + 0.048
                    });
                    let gap = floor[0].min(floor[1]);
                    assert!(gap >= -1e-5);
                    planted += usize::from(gap < 1e-5);
                    if weight >= 0.78 {
                        let bend = (knee - hip).angle_between(ankle - knee).to_degrees();
                        if i == 0 && side > 0. {
                            assert!(bend < 20., "{bend}");
                        }
                        if i == 90 {
                            assert!(gait.arm(side)[2].z * ankle.z < 0.);
                        }
                        assert!(bend < 75., "{bend}");
                    }
                }
                assert!(planted > 0);
                both += usize::from(planted == 2);
            }
            if weight >= 0.78 {
                assert!((26..=38).contains(&both), "{both}");
            }
        }
    }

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
