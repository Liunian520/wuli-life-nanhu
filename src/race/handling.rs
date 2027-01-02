//! Race-only, metres and seconds. Body yaw and ground velocity evolve separately.
use super::*;

#[derive(Default)]
pub(crate) struct Chassis {
    pub(super) yaw_rate: f32,
    rear_lock: f32,
    pressure: f32,
    pub(crate) load: f32,
    pub(crate) slide: f32,
    pub(crate) impact: f32,
}

fn approach(x: f32, target: f32, rate: f32, dt: f32) -> f32 {
    target + (x - target) * (-rate * dt).exp()
}

impl Game {
    pub(super) fn drive_race(&mut self, dt: f32, gas: f32, steer: f32, handbrake: bool) {
        let r = &mut self.race;
        let c = &mut r.chassis;
        let speed = self.velocity.length();
        let forward = dir(self.face);
        let along = self.velocity.dot(forward);
        let side = self.velocity.dot(forward.perp());
        let reverse = along < -0.05;
        let sign = if reverse { -1. } else { 1. };
        let hot = r.boost > 0.;
        if gas >= 0. || handbrake {
            r.reverse_delay = 0.;
        } else if along > 0.15 {
            r.reverse_delay = 0.22;
        } else {
            r.reverse_delay = (r.reverse_delay - dt).max(0.);
        }
        let braking =
            gas < 0. && (along > 0.15 || r.reverse_delay > 0.) || (gas > 0. || hot) && reverse;
        let power = (gas != 0. || hot) && !handbrake && !braking;
        self.suspension
            .rider_input(if power { 1. } else { 0. }, braking || handbrake, speed, dt);

        // Driver rack, then chassis inertia. Reduce lock progressively at speed.
        let counter = steer * r.steer < 0.;
        let response = if counter {
            24.
        } else if steer == 0. {
            17.
        } else {
            12. - (speed * 0.14).min(5.)
        };
        r.steer = approach(r.steer, steer, response, dt);
        let lock = if handbrake { (speed / 9.).min(1.) } else { 0. };
        c.rear_lock = approach(c.rear_lock, lock, if handbrake { 13. } else { 6.8 }, dt);
        c.pressure = approach(c.pressure, if braking { 1. } else { 0. }, 21., dt);
        let slip = (sign * side).atan2(along.abs().max(0.5));
        let bite = (along.abs() / 6.).min(1.);
        // Bicycle model with a 2.52 m wheelbase and speed-dependent lateral limit.
        let rack = (0.50 / (1. + speed * speed * 0.004)) * r.steer;
        let yaw = along * rack.tan() / 2.52;
        let limit = (1.96 - speed * 0.032).clamp(0.62, 1.85);
        let turn = yaw.clamp(-limit, limit) * (1. - 0.19 * c.pressure)
            + sign * r.steer * bite * c.rear_lock * 0.69;
        // Opposite lock catches the tail. Self-alignment limits a sustained slide.
        let align = slip * (0.72 + 2.7 * c.rear_lock) * bite;
        c.yaw_rate = approach(
            c.yaw_rate,
            turn + align,
            if counter { 20. } else { 13. },
            dt,
        );
        self.face += c.yaw_rate * dt;

        // Apply tyre grip to *direction*, never cap the whole vector to its
        // forward projection. That projection used to bleed energy every frame.
        let delta = slip - c.yaw_rate * dt;
        let grip = (13.5 - 11.6 * c.rear_lock) * (1. - 0.24 * c.pressure);
        let turn_budget = (20.5 - 13. * c.rear_lock - 5. * c.pressure) / speed.max(4.);
        let correction =
            (-delta * (1. - (-grip * dt).exp())).clamp(-turn_budget * dt, turn_budget * dt);
        let start = if speed > 0.05 {
            self.velocity / speed
        } else {
            forward * sign
        };
        let heading = start.rotate(Vec2::from_angle(correction));
        // Trail braking shares grip with steering. Stronger low-speed assistance
        // keeps stop-and-reverse usable on the narrow campus hairpins.
        let (target, accel) = if braking {
            (0., (11.8 + (15. - speed).clamp(0., 4.) * 3.35) * c.pressure)
        } else if handbrake {
            (0., 8.3 + (9. - speed).max(0.) * 1.35)
        } else if gas < 0. {
            (8., 7.5)
        } else if power {
            let top = if hot { NITRO_TOP } else { BASE_TOP };
            (
                top,
                if speed > top {
                    5.8
                } else {
                    13.2 - (speed / top) * 7.5 + if hot { 11. } else { 0. }
                },
            )
        } else {
            (0., 1.35 + 0.0036 * speed * speed)
        };
        let scrub = speed * slip.sin().abs() * (0.42 + 0.65 * c.rear_lock);
        let next = (speed + (target - speed).clamp(-accel * dt, accel * dt) - scrub * dt).max(0.);
        let direction = if speed < 0.15 && power {
            dir(self.face) * if gas < 0. { -1. } else { 1. }
        } else {
            heading
        };
        self.velocity = direction * next;
        self.suspension.drive = if power {
            direction * ((next - speed) / dt.max(1e-5)).max(0.)
        } else {
            Vec2::ZERO
        };
        c.load = approach(
            c.load,
            (correction * speed / dt.max(1e-5) / 20.).clamp(-1., 1.),
            8.,
            dt,
        );
        c.slide = approach(c.slide, (slip * bite).clamp(-0.65, 0.65), 10., dt);
        c.impact *= (-12. * dt).exp();
    }
}
