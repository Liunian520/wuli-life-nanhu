//! Immersion is independent of the walkable plane. Bridge contact, hulls and
//! bank traversal still use Game::h, and both cameras use the same waterline.
use super::*;

const AIR: f32 = 20.;
const RECOVERY: f32 = 4.;
const DAMAGE: f32 = 10.;
const SETTLE: f32 = 2.15;
const WATERLINE: f32 = 0.32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Breath {
    Enter,
    Exhale,
    Warning,
    Choke,
    Surface(f32),
    Last,
}

#[derive(Default)]
pub(crate) struct Dive {
    pub(crate) depth: f32,
    vertical: f32,
    used: f32,
    deprived: f32,
    next_breath: f32,
    pub(crate) cue: Option<Breath>,
    pub(super) death: Option<f32>,
}

// lake::depth is a shoreline weight, not a survey in metres. Leave space
// below the swimmer's feet and fade the playable volume into shallow water.
fn bed(p: Vec2) -> f32 {
    // Use the uncompressed bank distance. The wading weight saturates too
    // early and would turn the shallow shelf into a nearly vertical wall.
    -(lake::shore(p) * 0.68).clamp(0., 5.85)
}
fn limit(p: Vec2) -> f32 {
    (-bed(p) - 1.65).clamp(0., 3.8)
}

impl Dive {
    pub(crate) fn submerged(&self) -> bool {
        self.depth >= WATERLINE
    }
    pub(crate) fn drowned(&self) -> bool {
        self.death.is_some()
    }
    pub(super) fn animating(&self) -> bool {
        self.death.is_some_and(|t| t < SETTLE)
    }
    fn stress(&self) -> f32 {
        ease((self.used / AIR - 0.72) / 0.28)
    }
    fn slack(&self) -> f32 {
        self.death.map_or(0., |t| ease((t - 0.22) / 1.3))
    }
    pub(super) fn settle(&mut self, dt: f32, p: Vec2) -> bool {
        if !self.animating() {
            return false;
        }
        let t = self.death.as_mut().unwrap();
        *t = (*t + dt).min(SETTLE);
        // The last air escapes, then the body gradually loses lift.
        self.depth = (self.depth + dt * (0.18 + 0.4 * self.slack())).min(limit(p) + 0.46);
        true
    }

    fn tick(&mut self, dt: f32, room: f32, down: bool, up: bool) -> bool {
        let was = self.submerged();
        let target = if up {
            -2.25
        } else if down {
            1.55
        } else if self.depth < WATERLINE {
            -0.85
        } else {
            0.
        };
        self.vertical += (target - self.vertical) * (1. - (-dt * 10.).exp());
        self.depth = (self.depth + self.vertical * dt).clamp(0., room);
        if self.depth <= 0. || self.depth >= room {
            self.vertical = 0.;
        }
        if !self.submerged() {
            if was {
                self.cue = Some(Breath::Surface(self.used / AIR));
            }
            self.used = (self.used - dt * RECOVERY).max(0.);
            self.deprived = 0.;
            return false;
        }
        let previous = self.used;
        self.used = (previous + dt).min(AIR);
        self.deprived += (dt - (AIR - previous)).max(0.);
        self.next_breath -= dt;
        let hit = self.deprived + 0.0001 >= 1.;
        if hit {
            self.deprived = (self.deprived - 1.).max(0.);
        }
        if !was {
            self.cue = Some(Breath::Enter);
            self.next_breath = 2.6;
        } else if hit || (previous < AIR && self.used >= AIR) {
            self.cue = Some(Breath::Choke);
        } else if self.used < AIR
            && (self.next_breath <= 0. || (previous < 15. && self.used >= 15.))
        {
            self.cue = Some(if self.used >= 15. {
                Breath::Warning
            } else {
                Breath::Exhale
            });
            self.next_breath = 3.15 - 2.1 * self.stress();
        }
        hit
    }
}

impl Game {
    pub(crate) fn can_dive(&self) -> bool {
        !self.bike
            && !self.driving
            && !self.vehicle_action_active()
            && self.h <= 0.01
            && self.motion.grounded
            && !self.motion.climbing()
            && self.motion.water > 0.8
            && limit(self.p) > WATERLINE + 0.05
            && !self.event_active()
            && !self.raid.finished()
            && !self.raid.dropping()
    }

    pub(crate) fn step_dive(&mut self, dt: f32, down: bool, up: bool) {
        if self.event_active() || self.map || self.raid.finished() || self.raid.planning() {
            return;
        }
        let can = self.can_dive();
        let room = if can { limit(self.p) } else { 0. };
        let d = &mut self.motion.dive;
        if !down && d.depth == 0. && d.used == 0. {
            return;
        }
        let hit = d.tick(dt, room, down, up);
        if !d.submerged() {
            return;
        }
        self.bird = false;
        self.wildlife.watching = false;
        if !hit {
            return;
        }
        let dead = if self.mode == PlayMode::Invasion {
            self.raid.drowning_damage(DAMAGE)
        } else {
            self.lose_health(DAMAGE);
            self.health <= 0.
        };
        if dead {
            if self.raid.extracting() {
                self.settle_bag();
            }
            self.interrupt_for_collapse();
            self.velocity = Vec2::ZERO;
            self.motion.dive.death = Some(0.);
            self.motion.dive.cue = Some(Breath::Last);
        }
    }

    pub(crate) fn dive_camera(&self) -> Camera3D {
        let dive = &self.motion.dive;
        let first = self.eye_view();
        let eye = self.motion.head_height().min(-0.08);
        let at = xyz(self.p, eye - 0.19);
        let mut camera = if first {
            self.eye_camera()
        } else {
            let yaw = self.yaw + if dive.drowned() { 1.32 } else { 0. };
            let pitch = if dive.drowned() {
                0.12
            } else {
                (self.pitch + 0.21).clamp(-1.05, 1.05)
            };
            let offset = xyz(-dir(yaw) * pitch.cos(), pitch.sin()) * 3.15;
            let mut pos = at;
            // Keep the boom in the same volume even looking toward a bank.
            for i in 1..=18 {
                let mut q = at + offset * (i as f32 / 18.);
                q.y = q.y.min(-0.11);
                if q.y < bed(q.xz()) + 0.24 || lake::camera_hit(q.xz(), q.y) {
                    break;
                }
                pos = q;
            }
            if pos == at {
                pos.z += 0.04;
            }
            Camera3D {
                position: pos,
                target: at,
                up: Vec3::Y,
                fovy: 1.04,
                ..Default::default()
            }
        };
        let dy = eye - camera.position.y;
        if first {
            camera.position.y += dy;
            camera.target.y += dy;
        }
        camera.z_near = 0.045;
        camera.z_far = 32.;
        camera
    }

    pub(crate) fn breath_hud(&self, font: &Font) {
        let d = &self.motion.dive;
        if d.drowned()
            || self.event_active()
            || self.raid.finished()
            || (d.used <= 0. && !self.can_dive())
        {
            return;
        }
        let ui = overlay::Hud::new(font);
        let l = ui.layout;
        let x = l.w * 0.5;
        let y = l.h * 0.29;
        let left = AIR - d.used;
        let warn = d.submerged() && left <= 5.;
        let color = if warn {
            overlay::CORAL
        } else if d.submerged() {
            0x74e4f4
        } else {
            overlay::MINT
        };
        ui.surface(x - 122., y, 244., 55.);
        let status = if d.submerged() {
            if left <= 0. {
                "缺氧  立即上浮"
            } else if warn {
                "屏息  快上浮"
            } else {
                "屏息"
            }
        } else if d.used > 0. {
            "换气"
        } else {
            "可下潜"
        };
        let status =
            if !controls::touch_screen() && self.can_dive() && !d.submerged() && d.used == 0. {
                "J 下潜   空格 上浮"
            } else {
                status
            };
        ui.line(status, pt(x - 108., y + 23.), 17., color, 146., false);
        ui.center(
            &format!("{:.0} 秒", left.ceil()),
            x + 82.,
            y + 23.,
            17.,
            overlay::PAPER,
            62.,
        );
        ui.meter(x - 107., y + 34., 214., 8., left / AIR, color);
    }
}

impl Dive {
    pub(super) fn pose(&self, m: &Motion) -> Pose {
        let slack = self.slack();
        Pose {
            swim: 1.,
            submerged: true,
            stroke: m.fx.stroke,
            pace: 0.7 + 0.3 * m.fx.pace,
            slope: (self.vertical / 2.).clamp(-1., 1.) * (1. - slack),
            struggle: self.stress() * (1. - slack),
            slack,
            ..Default::default()
        }
    }
}

impl Game {
    pub(crate) fn underwater_scene(&self, s: &mut Scene, cam: &Camera3D) {
        // The campus ground extends beneath the flat lake. Replace that pass
        // with a small, world-anchored basin tied to the existing shoreline.
        let center = cam.position.xz().floor();
        let edge = if self.lite { 13 } else { 17 };
        let mut previous = [Vec3::ZERO; 35];
        for j in -edge..=edge {
            let mut left = Vec3::ZERO;
            let mut corner = Vec3::ZERO;
            for i in -edge..=edge {
                let p = center + pt(i as f32, j as f32);
                let here = xyz(p, bed(p));
                let old = &mut previous[(i + edge) as usize];
                if i > -edge && j > -edge {
                    s.quad([corner, left, here, *old], WHITE, 91.);
                }
                corner = *old;
                *old = here;
                left = here;
            }
        }
        let roof = |x, z| xyz(center + pt(x, z), 0.024);
        s.quad(
            [
                roof(-20., -20.),
                roof(20., -20.),
                roof(20., 20.),
                roof(-20., 20.),
            ],
            WHITE,
            92.,
        );
        let dive = &self.motion.dive;
        let eye = self.motion.head_height();
        let mut pos = self.p;
        if self.eye_view() {
            pos -= dir(self.face) * 0.25;
        }
        models::player_body(
            s,
            self,
            pos,
            -self.motion.immersion(),
            self.body_pose(),
            self.eye_view(),
        );
        // The character mesh leaves its skeleton transform on the scene.
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        // World-space exhalation: buoyancy, drift and a brief final burst.
        let f = dir(self.face);
        for i in 0..if self.lite { 8 } else { 16 } {
            let k = i as f32;
            let age = if let Some(t) = dive.death {
                t - 0.035 * k
            } else {
                (self.time + k * 0.22).rem_euclid(3.6)
            };
            let rise = age * (0.74 + 0.016 * k);
            let y = eye + rise - 0.12;
            if age < 0. || y >= 0. || age > 2.7 {
                continue;
            }
            let off = f.perp() * (0.16 * (k * 3.7 + age * 4.).sin() + 0.04 * age);
            let p = self.p + off + f * (if self.eye_view() { 0.43 } else { 0.65 })
                - self.velocity * age * 0.55;
            let radius = (0.018 + 0.011 * k.sin() + 0.004 * age) * ease(age * 9.);
            s.ball(xyz(p, y), vec3(radius, 0.88 * radius, radius), 0xa3eeee);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn swimmer(mode: PlayMode) -> Game {
        let mut g = Game {
            mode,
            p: pt(104., -371.),
            ..Default::default()
        };
        g.foot_step(1. / 60., false, false);
        assert!(g.can_dive());
        g
    }

    #[test]
    fn no_air_cost_on_surface_vehicle_bridge_or_bank() {
        let mut g = swimmer(PlayMode::Daily);
        for _ in 0..450 {
            g.step_dive(0.1, false, false);
        }
        assert_eq!(g.motion.dive.used, 0.);
        for (p, h, bike) in [
            (g.p, 0., true),
            (lake::CENTER, lake::deck(lake::CENTER), false),
            (START, 0., false),
        ] {
            g.p = p;
            g.h = h;
            g.bike = bike;
            g.motion.water = water(p, h);
            for _ in 0..450 {
                g.step_dive(0.1, true, false);
            }
            assert_eq!(
                (g.motion.dive.used, g.motion.dive.depth, g.health),
                (0., 0., 100.)
            );
        }
    }
    #[test]
    fn oxygen_survives_brief_surface_visits_and_stops_on_map() {
        let mut g = swimmer(PlayMode::Sightseeing);
        for _ in 0..120 {
            g.step_dive(0.1, true, false);
        }
        assert!(g.motion.dive.submerged());
        assert_eq!(g.motion.dive.depth, limit(g.p));
        let used = g.motion.dive.used;
        g.map = true;
        for _ in 0..250 {
            g.step_dive(0.1, false, true);
        }
        assert_eq!(g.motion.dive.used, used);
        g.map = false;
        for _ in 0..26 {
            g.step_dive(0.1, false, true);
        }
        assert!(matches!(g.motion.dive.cue, Some(Breath::Surface(_))));
        assert!(!g.motion.dive.submerged() && g.motion.dive.used > 5.);
        for _ in 0..40 {
            g.step_dive(0.1, false, false);
        }
        assert_eq!(g.motion.dive.used, 0.);
        assert_eq!(g.health, 100.);
    }
    #[test]
    fn drowning_damage_counts_only_whole_seconds_without_air() {
        for hz in [10, 30, 60, 144] {
            let mut g = swimmer(PlayMode::Daily);
            let dt = 1. / hz as f32;
            g.motion.dive.depth = 2.;
            for _ in 0..(20 * hz + hz / 2) {
                g.step_dive(dt, false, false);
            }
            assert_eq!(g.health, 100.);
            for _ in 0..3 * hz {
                g.step_dive(dt, false, false);
            }
            assert_eq!(g.health, 70.);
            assert_eq!(g.motion.dive.cue, Some(Breath::Choke));
            for _ in 0..(2 * hz) {
                g.step_dive(dt, false, true);
            }
            assert_eq!(g.health, 60.);
            for _ in 0..6 * hz {
                g.step_dive(dt, false, false);
            }
            assert_eq!((g.health, g.motion.dive.used), (60., 0.));
        }
    }
    #[test]
    fn drowned_body_sinks_then_normal_restart_clears_water() {
        for mode in [PlayMode::Sightseeing, PlayMode::Daily] {
            let mut g = swimmer(mode);
            g.first_person = true;
            for _ in 0..315 {
                g.step_dive(0.1, true, false);
            }
            assert!(g.fall_animating() && !g.eye_view() && g.downed > 0.);
            assert_eq!(g.down_reason(), "溺亡，生命耗尽");
            assert_eq!(g.motion.dive.cue, Some(Breath::Last));
            let before = g.motion.dive.depth;
            assert!(g.step_fall(1.4));
            assert!(g.motion.dive.depth > before);
            assert!(matches!(g.body_pose(),Ride::Action(p) if p.eye_closure()>0.98));
            assert!(g.step_fall(1.) && !g.step_fall(0.1));
            g.reset_round(false);
            assert!(g.eye_view() && !g.fell());
            assert_eq!(
                (g.health, g.motion.dive.used, g.motion.dive.depth),
                (100., 0., 0.)
            );
        }
    }
    #[test]
    fn dive_cameras_stay_inside_the_basin_and_shore_forces_air() {
        let mut g = swimmer(PlayMode::Daily);
        for first in [false, true] {
            g.first_person = first;
            for _ in 0..30 {
                g.step_dive(0.1, true, false);
                if !g.motion.dive.submerged() {
                    continue;
                }
                let cam = g.camera(&[]);
                assert!(cam.position.y < 0. && cam.position.y > bed(cam.position.xz()));
                assert!(cam.target.distance(cam.position) > 0.01);
            }
        }
        g.motion.water = 0.61;
        g.step_dive(0.1, true, false);
        assert_eq!(g.motion.dive.depth, 0.);
        assert!(matches!(g.motion.dive.cue, Some(Breath::Surface(_))));
        g.reset_motion();
        assert!(g.motion.dive.cue.is_none());
    }
}
