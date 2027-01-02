//! Third-person heading. Only the player's look input can steer an existing
//! movement command. Feeding auto-rotation back into WASD makes a held
//! diagonal describe a circle.
use super::*;

// Separate acceleration, braking and reversal. Exponential response keeps
// the same timing at different frame rates, including short taps.
pub(super) fn walk_velocity(current: Vec2, direction: Vec2, speed: f32, dt: f32) -> Vec2 {
    let target = direction.normalize_or_zero() * speed;
    let rate = if target == Vec2::ZERO {
        26.
    } else if target.dot(current) < 0. {
        28.
    } else {
        18.
    };
    let v = current.lerp(target, 1. - (-rate * dt).exp());
    if target == Vec2::ZERO && v.length_squared() < 0.0004 {
        Vec2::ZERO
    } else {
        v
    }
}

// In the solo mode, stop and reverse without a smoothing tail. Preserve momentum in the air.
pub(super) fn fps_velocity(
    current: Vec2,
    direction: Vec2,
    speed: f32,
    grounded: bool,
    dt: f32,
) -> Vec2 {
    let target = direction.normalize_or_zero() * speed;
    if !grounded {
        return current + (target - current).clamp_length_max(speed.max(1.) * 1.8 * dt);
    }
    // Releasing Shift or starting ADS must not weaken braking mid-step.
    // Spend just the time needed to stop, then accelerate the other way
    // for the rest of the frame. No bonus strafe speed on diagonals.
    const BRAKE: f32 = 164.;
    let mut v = current;
    let mut time = dt;
    if current.dot(target) < 0. || target == Vec2::ZERO {
        let stop = current.length() / BRAKE;
        if stop >= dt {
            return current - current.clamp_length_max(BRAKE * dt);
        }
        v = Vec2::ZERO;
        time -= stop;
    }
    let rate = if v.length_squared() > target.length_squared() {
        BRAKE
    } else {
        speed.max(1.) * 16.
    };
    v + (target - v).clamp_length_max(rate * time)
}

#[test]
fn releasing_sprint_does_not_extend_the_stop_or_delay_a_reversal() {
    for hz in [30, 60, 144] {
        let dt = 1. / hz as f32;
        let full = 7.7 * 1.24;
        let walk = 4.2 * 1.24;
        let mut v = Vec2::Y * full;
        let mut reversed = v;
        let mut drift = 0.;
        for _ in 0..hz / 5 {
            let held = fps_velocity(v, Vec2::ZERO, full, true, dt);
            v = fps_velocity(v, Vec2::ZERO, walk, true, dt);
            assert_eq!(v, held);
            drift += v.length() * dt;
            reversed = fps_velocity(reversed, -Vec2::Y, walk, true, dt);
        }
        assert!(drift < 0.29 && v == Vec2::ZERO);
        assert_eq!(reversed, -Vec2::Y * walk);
    }
}

#[test]
fn fps_stop_is_frame_rate_independent() {
    for hz in [30, 60, 144] {
        let mut v = Vec2::X * 6.;
        for _ in 0..(hz + 14) / 15 {
            v = fps_velocity(v, Vec2::ZERO, 6., true, 1. / hz as f32);
        }
        assert_eq!(v, Vec2::ZERO);
        assert!(fps_velocity(Vec2::X * 6., Vec2::ZERO, 6., false, 1. / hz as f32).x > 5.);
    }
}

#[derive(Default)]
pub(crate) struct Chase {
    pub free: bool,
    keys: Vec2,
    basis: f32,
    delay: f32,
    pub boom: Option<f32>,
    pub height_offset: f32,
    pub turn_load: f32,
}

impl Chase {
    pub fn reset(&mut self) {
        self.keys = Vec2::ZERO;
        self.delay = 0.;
        self.boom = None;
        self.height_offset = 0.;
        self.turn_load = 0.;
    }

    pub fn step_turn(&mut self, delta: f32, dt: f32) {
        let goal = (delta / (dt.max(0.001) * 3.6)).clamp(-1., 1.);
        self.turn_load += (goal - self.turn_load) * (1. - (-13. * dt).exp());
    }

    // Smooth stair risers in the camera only. Never lag jumps, teleports
    // or large drops, and never move the character collider.
    pub fn step_height(&mut self, delta: f32, grounded: bool, dt: f32) {
        self.height_offset = if grounded && delta.abs() <= 0.26 {
            ((self.height_offset - delta) * (-17. * dt).exp()).clamp(-0.22, 0.22)
        } else {
            0.
        };
    }

    pub fn direction(&mut self, keys: Vec2, yaw: f32, look: f32, manual: bool, dt: f32) -> Vec2 {
        self.delay = if manual {
            1.42
        } else {
            (self.delay - dt).max(0.)
        };
        if self.free || self.keys != keys {
            self.basis = yaw;
        } else {
            self.basis += look;
        }
        self.keys = keys;
        let forward = dir(self.basis);
        forward * keys.y + forward.perp() * keys.x
    }

    pub fn follow(&self, yaw: &mut f32, face: f32, speed: f32, dt: f32) {
        // Keep reverse and stationary views stable. Allow a coasting rider
        // to finish a turn, even after the keys have been released.
        if self.free || self.delay > 0.32 || speed < 0.65 || self.keys.y < 0. {
            return;
        }
        let delta = face - *yaw;
        let angle = delta.sin().atan2(delta.cos());
        // Ease back into follow after manual orbit, without a sudden yank.
        let rate = (3.5 + (speed * 0.15).min(2.3)) * (1. - self.delay.max(0.) / 0.32);
        *yaw += (angle * (1. - (-dt * rate).exp())).clamp(-3.5 * dt, 3.5 * dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stair_correction_decays_and_does_not_delay_jumps() {
        let mut cam = Chase::default();
        cam.step_height(0.2, true, 1. / 60.);
        assert!((-0.2..-0.12).contains(&cam.height_offset));
        for _ in 0..12 {
            cam.step_height(0., true, 1. / 60.);
        }
        assert!(cam.height_offset.abs() < 0.006);
        cam.step_height(0.13, false, 1. / 60.);
        assert_eq!(cam.height_offset, 0.);
    }

    #[test]
    fn releasing_and_reversing_do_not_leave_a_long_slide() {
        for fps in [30, 60, 120] {
            let mut v = Vec2::X * 6.;
            let dt = 1. / fps as f32;
            for _ in 0..fps / 10 {
                v = walk_velocity(v, Vec2::ZERO, 6., dt);
            }
            assert!(v.length() < 0.5);
            assert!(walk_velocity(Vec2::X * 6., -Vec2::X, 6., 0.04).x < 0.);
            assert!(walk_velocity(Vec2::ZERO, Vec2::ONE, 6., dt).length() <= 6.);
        }
    }

    #[test]
    fn held_strafe_and_diagonal_stay_straight_after_the_camera_turns() {
        for keys in [Vec2::X, pt(-1., 1.), pt(1., 1.)] {
            let mut cam = Chase::default();
            let mut yaw = 0.;
            let initial = pt(keys.x, -keys.y);
            for _ in 0..180 {
                let d = cam.direction(keys, yaw, 0., false, 1. / 60.);
                assert!(initial.distance(d) < 0.001);
                cam.follow(&mut yaw, d.x.atan2(-d.y), 7., 1. / 60.);
            }
            assert!(dir(yaw).dot(initial.normalize()) > 0.999);
            assert!(
                cam.direction(Vec2::Y, yaw, 0., false, 0.)
                    .distance(dir(yaw))
                    < 0.001
            );
        }
    }

    #[test]
    fn manual_pause_reverse_wrap_and_free_view() {
        let mut cam = Chase::default();
        let mut yaw = PI - 0.05;
        for keys in [-Vec2::Y, Vec2::Y] {
            cam.direction(keys, yaw, 0., keys.y > 0., 0.1);
            cam.follow(&mut yaw, -PI + 0.05, 10., 0.1);
            assert_eq!(yaw, PI - 0.05);
        }
        for _ in 0..10 {
            cam.direction(Vec2::Y, yaw, 0., false, 0.1);
            cam.follow(&mut yaw, -PI + 0.05, 10., 0.1);
        }
        assert_eq!(yaw, PI - 0.05);
        cam.direction(Vec2::Y, yaw, 0., false, 0.2);
        cam.follow(&mut yaw, -PI + 0.05, 10., 0.1);
        assert!(yaw > PI - 0.05 && yaw < PI + 0.05);
        let before = yaw;
        cam.free = true;
        cam.reset();
        cam.follow(&mut yaw, 0., 12., 0.1);
        assert_eq!(yaw, before);
    }
}
