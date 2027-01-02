use super::*;

impl Game {
    // Keep the preference independent of temporary cameras and scripted events.
    pub fn eye_view(&self) -> bool {
        (self.first_person || self.raid.driving_cart())
            && !self.bird
            && !self.wildlife.watching
            && !self.event_active()
            && !self.motion.crash.knocked()
    }

    // Keep people visible at arm's length, even when they block a step.
    pub(crate) fn actor_clearance_squared(&self) -> f32 {
        if self.eye_view() { 0.16 } else { 1.96 }
    }

    pub fn toggle_view(&mut self) {
        if self.race.active {
            // The race is driven from the seat; a third-person view would clip the dash.
            self.say("比赛中固定座舱视角".into());
            return;
        }
        let leaving_eyes = self.eye_view();
        let on_foot = !self.bike && !self.driving && !self.bird && !self.wildlife.watching;
        self.first_person = !leaving_eyes;
        self.bird = false;
        self.wildlife.watching = false;
        self.chase.reset();
        self.suspension.center_steering();
        if self.first_person {
            self.head_pitch = if on_foot {
                (self.pitch - 0.06).clamp(-1.35, 1.18)
            } else {
                0.
            };
            if self.bike || self.driving {
                self.yaw = self.face;
            }
        } else if on_foot && self.firearms_mode() {
            self.pitch = (self.head_pitch + 0.06).clamp(-0.82, 1.24);
        }
        self.say(
            if self.first_person {
                "第一人称   /   F1"
            } else {
                "第三人称   /   F1"
            }
            .into(),
        );
    }

    pub fn view_vehicle(&self) -> Option<VehicleKind> {
        self.vehicle_action
            .map(|a| a.kind)
            .or_else(|| self.current_vehicle())
    }

    pub fn eye_camera(&self) -> Camera3D {
        let seated = if let Some(a) = self.vehicle_action {
            let t = traversal::ease(a.timer / VEHICLE_ACTION_TIME);
            if a.entering { t } else { 1. - t }
        } else {
            1.
        };
        let motion = if self.calm { 0.22 } else { 1. };
        let wheel = &self.suspension;
        let forward = dir(self.face);
        let speed = self.velocity.length();
        let mut height = self.motion.head_height() + street::ground(self.p);
        let mut pitch = 0.06 + self.head_pitch;
        let mut roll = 0.;
        let mut offset = Vec2::ZERO;
        let mut fovy = 1.17;
        let mut shake_scale = 1.0;
        let shuttle = self.raid.driving_cart();
        if !shuttle
            && self.firearms_mode()
            && (self.mode == PlayMode::Invasion || self.raid.has_equipped_firearm())
            && self.view_vehicle().is_none()
        {
            let ads_k = traversal::ease(self.raid.ads);
            let ir_k = traversal::ease(self.raid.ir_blend());
            fovy = self.raid.view_fov(true);
            shake_scale = (1.0 - 0.88 * ads_k) * (1.0 - 0.72 * ir_k);
        }
        if let Some(kind) = if shuttle {
            Some(VehicleKind::Car)
        } else {
            self.view_vehicle()
        } {
            let (eye, tilt, lift) = match kind {
                VehicleKind::Car => (1.26, 0.045, wheel.lift),
                VehicleKind::Scooter => (1.69, 0.20, wheel.rider_lift),
                // Leave the near hand and cuff in view at full steering lock.
                VehicleKind::Bike if self.borrowed.is_some() => (1.51, 0.286, wheel.rider_lift),
                VehicleKind::Bike => (1.51, 0.238, wheel.rider_lift),
            };
            height +=
                (eye - height + wheel.road_lift + lift * motion - self.motion.fx.sink) * seated;
            height += wheel.bump.x * motion * seated;
            pitch += (tilt - 0.06 - (wheel.head_pitch + wheel.bump.y) * motion) * seated;
            fovy += seated * (0.055 + 0.085 * motion * traversal::ease(speed / 15.));
            if kind == VehicleKind::Car {
                pitch -= wheel.pitch * 0.36 * motion;
                if self.race.active || shuttle {
                    if shuttle {
                        height += 0.34;
                        offset += forward * 1.36;
                    }
                    // Driver seat left of the centreline, slightly lower eyes and
                    // a wider lens that opens up with speed.
                    offset += forward.perp() * (-0.36 * seated);
                    height -= 0.06 * seated;
                    let chassis = &self.race.chassis;
                    // Keep the horizon readable while communicating weight transfer.
                    roll += chassis.load * 0.018 * motion;
                    pitch += 0.012 + (wheel.brake * 0.026 + chassis.impact * 0.039) * motion;
                    offset += (forward * chassis.impact * 0.10
                        - forward.perp() * chassis.load * 0.052)
                        * motion;
                    fovy += seated * (0.10 + 0.16 * traversal::ease(speed / 34.));
                }
            } else {
                // The rider's elbows absorb more of the fork travel than the saddle.
                let power = if kind == VehicleKind::Bike {
                    wheel.throttle
                } else {
                    0.
                };
                offset = forward.perp() * (wheel.lean * 1.28)
                    + forward * (0.038 * wheel.brake - 0.016 * power);
                height += wheel.seat_lift * motion * seated;
                height -= 0.041 * wheel.brake + 0.64 * wheel.lean.powi(2);
                pitch += (0.031 * wheel.brake - wheel.rider_pitch) * motion;
                roll = wheel.lean * 0.34 * motion;
            }
        } else if self.motion.water < 0.12 && !self.motion.climbing() && !self.event_active() {
            // Follow the same distance clock as the planted feet. Sample only,
            // since a frame can render the camera several times (e.g. mirrors).
            let speed = self.motion.follow.speed();
            let run = traversal::ease((speed - 3.8) / 4.);
            let stance = match self.motion.stance {
                traversal::Stance::Stand => 1.,
                traversal::Stance::Squat => 0.56,
                traversal::Stance::Crawl => 0.25,
            };
            let amount = traversal::ease(speed / 2.8)
                * stance
                * motion
                * shake_scale
                * (1. - self.motion.air.weight);
            let sway = (self.phase - 0.18).cos();
            let beat = (2. * self.phase - 0.27).sin();
            let turn = self.chase.turn_load;
            roll = amount * (sway * (0.009 + 0.005 * run) + 0.012 * turn);
            // Keep the optical axis and ray origin stable in ranged combat.
            if !self.firearms_mode() {
                height += amount * beat * (0.019 + run * 0.012);
                offset = dir(self.yaw).perp() * (amount * (sway * 0.019 + turn * 0.009));
                pitch += amount * (0.004 + 0.003 * run) * (self.phase * 2. + 0.53).sin()
                    + motion * self.motion.air.absorb * 0.028;
            }
        }
        let shake = if self.firearms_mode() {
            self.raid.camera_shake(self.calm) * 0.45 * shake_scale
        } else {
            Vec3::ZERO
        };
        let position = xyz(self.p + offset, self.h + height + self.chase.height_offset)
            + self.motion.fx.shake() * 0.32 * motion * shake_scale
            + shake;
        let (s, c) = pitch.clamp(-1.36, 1.4).sin_cos();
        let look = if self.race.active || shuttle {
            self.yaw + self.race.chassis.slide * 0.22 * motion
        } else {
            self.yaw
        };
        let sight = xyz(dir(look) * c, -s);
        Camera3D {
            position,
            target: position + sight,
            up: Quat::from_axis_angle(sight, roll) * Vec3::Y,
            // Preserve close cockpit and hand geometry. Ordinary walking
            // can spend more of the depth buffer on distant facades.
            z_near: if self.view_vehicle() == Some(VehicleKind::Car) || self.has_firearm_rig() {
                0.04
            } else {
                0.155
            },
            z_far: 1080.,
            fovy,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stride_sway_respects_calm_and_preserves_the_ranged_aim_line() {
        let mut g = Game {
            first_person: true,
            velocity: Vec2::Y * 4.2,
            ..Default::default()
        };
        for _ in 0..24 {
            g.foot_step(1. / 60., false, false);
        }
        g.phase = 0.;
        for _ in 0..12 {
            g.chase.step_turn(0.04, 1. / 60.);
        }
        let ordinary = g.eye_camera();
        assert!(ordinary.up.x.abs() > 0.011);
        g.calm = true;
        assert!(g.eye_camera().up.x.abs() < 0.26 * ordinary.up.x.abs());
        g.mode = PlayMode::Invasion;
        g.calm = false;
        let aim = g.eye_camera();
        g.phase = PI * 0.75;
        assert_eq!(aim.position, g.eye_camera().position);
        assert_eq!(aim.target, g.eye_camera().target);
        g.reset_motion();
        assert_eq!(g.chase.turn_load, 0.);
    }
    #[test]
    fn motion_review_steps_move_the_eye_and_settle_without_aim_drift() {
        let mut g = Game {
            first_person: true,
            ..Default::default()
        };
        let mut rise = 0_f32;
        let mut sway = 0_f32;
        let mut roll = 0_f32;
        for _ in 0..60 {
            g.velocity = dir(g.yaw) * 4.2;
            g.foot_step(1. / 60., false, false);
            let cam = g.eye_camera();
            rise = rise
                .max((cam.position.y - g.h - street::ground(g.p) - g.motion.head_height()).abs());
            sway = sway.max(cam.position.xz().distance(g.p));
            roll = roll.max(cam.up.x.abs());
            assert_eq!(cam.position, g.eye_camera().position);
        }
        assert!(
            (0.009..0.044).contains(&rise)
                && (0.008..0.04).contains(&sway)
                && (0.003..0.025).contains(&roll),
            "{rise} {sway} {roll}"
        );
        g.velocity = Vec2::ZERO;
        for _ in 0..48 {
            g.foot_step(1. / 60., false, false);
        }
        let cam = g.eye_camera();
        assert!(cam.position.xz().distance(g.p) < 0.0001 && cam.up.distance(Vec3::Y) < 0.0001);
        assert_eq!((g.yaw, g.head_pitch), (0., 0.));
    }

    #[test]
    fn combat_view_swap_preserves_the_aim_direction() {
        let mut g = Game {
            mode: PlayMode::Invasion,
            pitch: -0.65,
            yaw: 1.8,
            ..Default::default()
        };
        let direction = |g: &Game| {
            let c = g.camera(&[]);
            (c.target - c.position).normalize()
        };
        let before = direction(&g);
        g.toggle_view();
        assert!(direction(&g).dot(before) > 0.99999);
        g.head_pitch = 0.26;
        let before = direction(&g);
        g.toggle_view();
        assert!(direction(&g).dot(before) > 0.99999);
    }

    #[test]
    fn wall_retracts_immediately_and_recovers_without_snapping() {
        let mut g = Game::default();
        let wall = Block {
            p: g.p + pt(0., 1.6),
            r: pt(2., 0.1),
        };
        let (_, r) = g.orbit_camera(&[wall], 0.016);
        assert!(r < 1.4 && r > 1.);
        g.chase.boom = Some(r);
        let (_, next) = g.orbit_camera(&[], 0.016);
        assert!(next > r && next < r + 0.65);
        let first = g.camera(&[]);
        assert!((first.position.distance(first.target) - r).abs() < 0.001);
        assert_eq!(first.position, g.camera(&[]).position);
    }

    #[test]
    fn eye_view_follows_stance_and_preserves_orbit_settings() {
        let mut g = Game {
            yaw: 0.8,
            pitch: 0.31,
            zoom: 9.,
            ..Default::default()
        };
        let outside = g.camera(&[]);
        g.toggle_view();
        let standing = g.camera(&[]);
        assert_eq!(standing.position.xz(), g.p);
        assert!((standing.position.y - 1.66).abs() < 0.01);
        assert!(
            (standing.target - standing.position)
                .xz()
                .normalize()
                .dot(dir(g.yaw))
                > 0.999
        );
        g.head_pitch = -0.5;
        assert!(g.camera(&[]).target.y > standing.position.y);
        g.bird = true;
        assert!(g.camera(&[]).position.y > 100.);
        g.bird = false;
        g.toggle_view();
        assert_eq!(g.camera(&[]).position, outside.position);
        g.toggle_view();
        for (pose, height) in [
            (traversal::Stance::Squat, 1.07),
            (traversal::Stance::Crawl, 0.37),
        ] {
            g.change_stance(pose);
            for _ in 0..20 {
                g.foot_step(1. / 60., false, false);
            }
            assert!((g.camera(&[]).position.y - g.h - height).abs() < 0.01);
        }
        g.motion.water = 1.;
        assert!((0.16..0.32).contains(&(g.camera(&[]).position.y - g.h)));
    }

    #[test]
    fn view_survives_mount_travel_and_trial() {
        let mut g = Game {
            yaw: 0.9,
            ..Default::default()
        };
        g.toggle_view();
        g.request_vehicle(VehicleKind::Bike, &Scene::default());
        assert_eq!(g.face, g.yaw);
        g.step_vehicle_action(VEHICLE_ACTION_TIME * 0.5);
        assert!((1.53..1.66).contains(&g.camera(&[]).position.y));
        g.step_vehicle_action(VEHICLE_ACTION_TIME);
        assert!(g.bike && g.eye_view());
        g.visit_zhiyuan();
        assert_eq!(g.camera(&[]).position.xz(), g.p);
        g.reset_round(true);
        assert!(g.eye_view() && g.bike);
        g.velocity = -Vec2::Y * 8.;
        g.toggle_view();
        assert!(!g.eye_view() && g.camera(&[]).position.xz().distance(g.p) > 3.);
        assert_eq!(g.velocity, -Vec2::Y * 8.);
    }

    #[test]
    fn steering_is_independent_of_look_and_throttle_returns_on_release() {
        let mut g = Game {
            bike: true,
            first_person: true,
            yaw: -1.2,
            ..Default::default()
        };
        let dt = 1. / 60.;
        let step = |g: &mut Game, keys: Vec2, brake: bool| {
            let prev = g.face;
            g.steer_bike(keys, street::Drive::Normal, brake, true, dt);
            let speed = g.velocity.length();
            g.suspension.bank(g.face - prev, speed, dt);
            g.suspension
                .step(g.p, g.p + g.velocity * dt, g.face, dt, false, false);
        };
        for _ in 0..180 {
            step(&mut g, Vec2::Y, false);
        }
        assert!(g.velocity.distance(-Vec2::Y * 9.5) < 0.01);
        for _ in 0..25 {
            step(&mut g, Vec2::X, false);
        }
        assert!(g.velocity.x > 1. && g.velocity.y < -4.);
        assert!(g.suspension.lean > 0.1 && g.suspension.steer > 0.);
        for _ in 0..35 {
            step(&mut g, Vec2::ZERO, false);
        }
        let spin = g.suspension.spin;
        for _ in 0..10 {
            step(&mut g, Vec2::ZERO, false);
        }
        assert!(g.suspension.throttle < 0.001);
        assert!((g.suspension.spin - spin).abs() > 0.5);
        for _ in 0..90 {
            step(&mut g, Vec2::ZERO, true);
        }
        assert_eq!(g.velocity, Vec2::ZERO);
        assert!(g.suspension.lean.abs() < 0.001);
    }
}
