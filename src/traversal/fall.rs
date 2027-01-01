//! Foot contact, damage and the brief unskippable part of a fatal landing.
use super::*;

const SETTLE: f32 = 0.96;

fn damage(height: f32, water: f32) -> f32 {
    // A jump from rest peaks at 1.16 m. Water uses the same immersion
    // thresholds as wading and swimming, including the shallow bank.
    let hard = 1. - ease((water - 0.12) / 0.50);
    if height <= 3.001 || hard == 0. {
        return 0.;
    }
    let x = (height - 3.) / 7.;
    (50. * x * (1. + x) * hard).round().clamp(1., 100.)
}

impl Game {
    pub(super) fn land_from_height(&mut self, height: f32) {
        let amount = damage(height, self.motion.water);
        if amount == 0.
            || self.event_active()
            || self.bike
            || self.driving
            || self.vehicle_action_active()
            || self.motion.climbing()
        {
            return;
        }
        if self.mode == PlayMode::Invasion {
            if !self.raid.fall_impact(amount) {
                return;
            }
            if self.raid.extracting() {
                self.settle_bag();
            }
        } else {
            let loss = self.lose_health(amount);
            if self.health > 0. {
                self.say(format!("高处落地，生命 -{loss:.0}"));
                return;
            }
        }
        self.begin_collapse();
    }

    pub(crate) fn begin_collapse(&mut self) {
        self.motion.fatal_fall = Some(0.001);
        self.interrupt_for_collapse();
        self.velocity = Vec2::ZERO;
    }

    pub(crate) fn interrupt_for_collapse(&mut self) {
        self.motion.jump_buffer = 0.;
        self.motion.air_grab = 0.;
        self.motion.step_speed = 0.;
        self.dodge_timer = 0.;
        self.attack_timer = 0.;
        self.attack_buffer = 0.;
        self.bird = false;
        self.chase.reset();
        self.raid.clear_ads();
        self.raid.ir_blend = 0.;
        self.raid.ads = 0.;
        self.raid.lean = 0.;
    }

    pub(crate) fn fell(&self) -> bool {
        self.motion.fatal_fall.is_some() || self.motion.dive.drowned()
    }

    pub(crate) fn fall_animating(&self) -> bool {
        self.motion.fatal_fall.is_some_and(|t| t < SETTLE) || self.motion.dive.animating()
    }

    pub(crate) fn step_fall(&mut self, dt: f32) -> bool {
        if self.motion.dive.settle(dt, self.p) {
            self.motion.fx.stroke += dt * 3.6;
            self.time += dt;
            return true;
        }
        if let Some(t) = &mut self.motion.fatal_fall
            && *t < SETTLE
        {
            *t = (*t + dt).min(SETTLE);
            return true;
        }
        false
    }

    // Choose an oblique view with clearance for the entire descent of the
    // camera target. Keep the chosen side fixed, including at a wall.
    pub(crate) fn fall_camera(&self, walls: &[Block]) -> Camera3D {
        let t = self
            .motion
            .fatal_fall
            .unwrap_or_else(|| self.motion.crash.fall_phase());
        let k = if self.calm { 1. } else { ease(t / 0.59) };
        let at = xyz(self.p, self.h + street::ground(self.p));
        let (distance, height) = match self.motion.spill {
            Some(spill) if spill.kind == VehicleKind::Car => (6.1, 2.85),
            Some(_) => (3.75, 2.48),
            None => (3.05, 1.42),
        };
        let target = at + Vec3::Y * (0.82 - 0.54 * k);
        let mut offset = Vec3::Y * 1.6;
        let mut reach = 0;
        for angle in [1.2, -1.2, 2.4, -2.4, 0., PI] {
            let ray = xyz(dir(self.face + angle) * distance, height);
            let mut steps = 0;
            for i in 1..=24 {
                let q = at + ray * (i as f32 / 24.);
                if self.motion.camera_hit(q.xz(), q.y + 0.28)
                    || self.motion.camera_hit(q.xz(), q.y + 0.82)
                    || (self.motion.solids.is_empty() && !clear(walls, q.xz(), 0.14))
                {
                    break;
                }
                steps = i;
            }
            // A closer camera would cull the whole avatar in the actor pass.
            if steps >= 7 && steps > reach {
                reach = steps;
                offset = ray * (steps as f32 / 24.);
            }
            if steps == 24 {
                break;
            }
        }
        Camera3D {
            position: target + offset,
            target,
            up: if reach == 0 { Vec3::Z } else { Vec3::Y },
            fovy: 0.88,
            z_near: 0.05,
            z_far: 1080.,
            ..Default::default()
        }
    }
}

// Joint coordinates are in the existing rig's frame, with -Z forward.
// Knees flex first, hands catch the upper body, then the arms yield.
impl Pose {
    pub(crate) fn eye_closure(self) -> f32 {
        ease((self.fall - 0.27) / 0.14).max(ease(self.slack * 2.))
    }

    pub(super) fn fall_hip(self) -> Vec3 {
        if let Some(tumble) = self.tumble {
            return tumble.hip(self.fall);
        }
        let t = self.fall;
        let bend = ease(t / 0.155);
        let fold = ease((t - 0.12) / 0.33);
        let rest = ease((t - 0.44) / 0.25);
        vec3(
            0.035 * fold,
            0.84 - 0.38 * bend - 0.337 * fold + 0.012 * rest,
            0.105 * bend - 0.17 * fold - 0.065 * rest,
        )
    }

    pub(super) fn fall_rotation(self) -> Quat {
        if let Some(tumble) = self.tumble {
            return tumble.rotation(self.fall);
        }
        let t = self.fall;
        let brace = ease(t / 0.18);
        let tip = ease((t - 0.15) / 0.34);
        let relax = ease((t - 0.475) / 0.24);
        Quat::from_rotation_x(-0.12 - 0.55 * brace - 0.91 * tip + 0.019 * relax)
            * Quat::from_rotation_y(0.16 * tip - 0.25 * relax)
    }

    pub(super) fn fall_leg(self, hip: Vec3, side: f32) -> [Vec3; 3] {
        if let Some(tumble) = self.tumble {
            return tumble.leg(self.fall, hip, side);
        }
        let slide = ease((self.fall - 0.125 - side * 0.02) / 0.36);
        let settle = ease((self.fall - 0.43) / 0.27);
        let ankle = vec3(
            side * (0.128 + 0.10 * slide) + 0.032 * settle,
            0.122 + 0.071 * slide - (0.115 + side * 0.008) * settle,
            0.034 * side + 0.61 * slide - 0.027 * settle,
        );
        let ankle = hip + (ankle - hip).clamp_length_max(0.79);
        let pole = vec3(side * (0.16 + slide), -0.20 * settle, slide - 1.);
        [hip, Self::joint(hip, ankle, pole, 0.395), ankle]
    }

    pub(super) fn fall_arm(self, shoulder: Vec3, side: f32) -> [Vec3; 3] {
        if let Some(tumble) = self.tumble {
            return tumble.arm(self.fall, shoulder, side);
        }
        let t = self.fall;
        let brace = ease(t / 0.22);
        let plant = ease((t - 0.18 + 0.018 * side) / 0.17);
        let yield_arm = ease((t - 0.34) / 0.29);
        let palm = vec3(
            side * (0.27 + 0.072 * brace + (0.17 + 0.115 * side) * yield_arm),
            0.89 - 0.53 * brace - 0.328 * plant,
            -0.16 - 0.508 * brace - 0.275 * yield_arm + 0.083 * side * brace,
        );
        let palm = shoulder + (palm - shoulder).clamp_length_max(0.60);
        let pole = vec3(side * 0.81, 0.02 - 0.15 * yield_arm, 0.88);
        [shoulder, Self::joint(shoulder, palm, pole, 0.30), palm]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drop_to_floor(g: &mut Game, height: f32, dt: f32) {
        g.h = support(&g.motion.solids, g.p, 99.) + height;
        g.vy = 0.;
        for _ in 0..480 {
            g.foot_step(dt, false, false);
            if g.motion.grounded {
                return;
            }
        }
        panic!("failed to touch down");
    }

    #[test]
    fn hard_landings_use_contact_speed_once_at_every_frame_rate() {
        for mode in [PlayMode::Daily, PlayMode::Sightseeing] {
            for dt in [1. / 144., 1. / 60., 1. / 30., 0.1] {
                for (height, loss) in [(0.25, 0.), (3., 0.), (5., 18.), (7., 45.), (10., 100.)] {
                    let mut g = Game {
                        mode,
                        ..Default::default()
                    };
                    drop_to_floor(&mut g, height, dt);
                    assert_eq!(g.health, 100. - loss, "{height} m, dt={dt}");
                    assert_eq!(g.fell(), loss == 100.);
                    assert_eq!(g.damage_flash > 0., loss > 0.);
                    if !g.fell() {
                        for _ in 0..10 {
                            g.foot_step(dt, false, false);
                        }
                        assert_eq!(g.health, 100. - loss);
                    }
                }
            }
        }
    }

    #[test]
    fn jump_intermediate_platform_and_teleport_do_not_accumulate_height() {
        let mut g = Game::default();
        g.foot_step(0.05, true, false);
        assert!(g.vy > 0.);
        for _ in 0..24 {
            g.foot_step(0.05, false, false);
        }
        assert!(g.motion.grounded);
        assert_eq!(g.health, 100.);
        g.motion
            .solids
            .push(Solid::new(g.p, 0., pt(3., 3.), 8., 9.));
        drop_to_floor(&mut g, 2., 0.05);
        assert_eq!((g.h, g.health), (9., 100.));
        g.motion.solids.clear();
        for _ in 0..50 {
            g.foot_step(0.01, false, false);
        }
        assert!(g.vy < -7.);
        g.reset_motion();
        g.foot_step(0.05, false, false);
        assert_eq!(g.health, 100.);
    }

    #[test]
    fn swimming_cushions_a_fall_but_a_solid_deck_does_not() {
        let mut g = Game {
            p: lake::CENTER + Vec2::X * 25.,
            ..Default::default()
        };
        assert!(lake::depth(g.p) >= 0.62);
        drop_to_floor(&mut g, 14., 0.05);
        assert_eq!(g.health, 100.);
        assert!(g.motion.water >= 0.62 && !g.fell());
        assert!(damage(6., 0.36) < damage(6., 0.));
        // CENTER is the bridge crown. The shoreline field is deep there too.
        g.p = lake::CENTER;
        assert!(lake::depth(g.p) >= 0.62);
        drop_to_floor(&mut g, 5., 0.05);
        assert_eq!((g.h, g.health), (lake::deck(g.p), 82.));
    }

    #[test]
    fn walking_off_a_roof_hurts_but_mounting_and_riding_do_not() {
        let mut g = Game {
            h: 5.,
            ..Default::default()
        };
        g.motion
            .solids
            .push(Solid::new(g.p, 0., pt(2., 2.), 4., 5.));
        for _ in 0..45 {
            g.velocity = Vec2::X * 4.;
            g.foot_step(1. / 30., false, false);
        }
        assert!(g.motion.grounded && g.h == 0.);
        assert_eq!(g.health, 82.);
        for kind in [VehicleKind::Bike, VehicleKind::Car] {
            let mut g = Game::default();
            g.begin_vehicle_action(kind, true);
            g.land_from_height(15.);
            assert!(!g.step_vehicle_action(2.));
            assert_eq!(g.current_vehicle(), Some(kind));
            g.land_from_height(15.);
            g.begin_vehicle_action(kind, false);
            g.land_from_height(15.);
            assert_eq!(g.health, 100.);
        }
    }

    #[test]
    fn jump_buffer_cannot_cancel_a_hard_contact_near_the_floor() {
        let mut g = Game {
            h: 0.004,
            vy: -18.,
            ..Default::default()
        };
        g.foot_step(1. / 60., true, true);
        assert!(g.fell() && g.motion.grounded);
        assert_eq!((g.vy, g.health), (0., 0.));
    }

    #[test]
    fn low_health_landing_plays_before_restart_and_keeps_the_view_preference() {
        let mut g = Game {
            health: 12.,
            first_person: true,
            ..Default::default()
        };
        drop_to_floor(&mut g, 5., 0.05);
        assert!(g.fall_animating() && g.downed > 0. && !g.eye_view());
        assert_eq!(g.velocity, Vec2::ZERO);
        let cam = g.camera(&[]);
        assert!(cam.position.distance(cam.target) > 1.5);
        assert!(g.step_fall(0.35));
        assert!(matches!(g.body_pose(), Ride::Action(p) if p.fall > 0.34));
        assert!(g.step_fall(0.7) && !g.step_fall(0.1));
        assert!(g.fell() && !g.fall_animating());
        g.step_ending(0.7, true);
        g.step_ending(0., true);
        assert!(g.eye_view() && !g.fell());
        assert_eq!(g.health, 100.);
    }

    #[test]
    fn fatal_pose_has_joint_contacts_and_comes_to_rest() {
        for i in 1..=96 {
            let pose = Pose {
                fall: i as f32 * 0.01,
                ..Default::default()
            };
            for side in [-1., 1.] {
                let arm = pose.arm(side, 0., 0.);
                let leg = pose.leg(side, 0., 0.);
                for (limb, length) in [(arm, 0.30), (leg, 0.395)] {
                    assert!(
                        limb.iter().all(|v| v.is_finite() && v.y >= 0.),
                        "frame {i}: {limb:?}"
                    );
                    for pair in limb.windows(2) {
                        assert!((pair[0].distance(pair[1]) - length).abs() < 0.001);
                    }
                }
                if i >= 72 {
                    assert!(arm[2].y < 0.06 && leg[0].y < 0.17);
                    assert!(pose.body(Vec3::Y * 1.63).y < 0.25);
                }
            }
        }
    }
}
