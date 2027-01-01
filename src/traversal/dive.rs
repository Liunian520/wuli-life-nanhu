//! Immersion is independent of the walkable plane. Bridge contact, hulls and
//! bank traversal still use Game::h, and both cameras use the same waterline.
use super::*;

const AIR: f32 = 20.;
const RECOVERY: f32 = 4.;
const DAMAGE: f32 = 10.;
const SETTLE: f32 = 2.15;
const ASCENT: f32 = 2.25;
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

// Store the emission, not individual particles. A turn, camera change or
// sudden stop cannot pull a previous breath back towards the swimmer.
#[derive(Default, Clone, Copy)]
struct Exhale {
    mouth: Vec3,
    forward: Vec2,
    drift: Vec2,
    age: f32,
    count: u8,
}

impl Exhale {
    fn bubble(&self, i: u8) -> Option<(Vec3, f32)> {
        let k = i as f32;
        let t = self.age - 0.033 * k;
        if !(0.0..2.5).contains(&t) {
            return None;
        }
        let phase = 3.7 * k;
        let r = (0.018 + 0.009 * phase.sin() + 0.004 * t) * ease(t * 10.) * ease((2.5 - t) * 4.);
        let rise = (0.78 + 0.18 * phase.sin()) * t;
        let spread = (0.018 + t * 0.085) * (phase + t * 4.).sin();
        let drift = self.drift * (1. - (-t * 3.).exp()) + self.forward.perp() * spread;
        let center = self.mouth + xyz(drift, rise);
        (r > 0.001 && center.y + r < 0.).then_some((center, r))
    }
}

#[derive(Default)]
pub(crate) struct Dive {
    bursts: [Exhale; 3],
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
// Keep just the current integer-aligned patch. Shoreline height, normals
// and UVs are invariant inside a cell. Animation stays in the water shader.
#[derive(Default)]
pub(crate) struct Basin {
    key: Option<(Vec2, bool)>,
    patch: Option<Box<Scene>>,
}

impl Basin {
    pub(crate) fn mesh(&mut self, camera: Vec2, lite: bool) -> &Scene {
        let center = camera.floor();
        let s = self
            .patch
            .get_or_insert_with(|| Box::new(Scene::render_only()));
        if self.key == Some((center, lite)) {
            return s;
        }
        self.key = Some((center, lite));
        s.reset_render(0.);
        // The campus ground extends beneath the flat lake. Replace that pass
        // with a small, world-anchored basin tied to the existing shoreline.
        let edge = if lite { 13 } else { 17 };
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
        s
    }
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
    fn return_air(&self) -> f32 {
        // Integrating the ascent velocity gives a conservative upper bound.
        ((self.depth - WATERLINE) + (ASCENT + self.vertical) * 0.1) / ASCENT + 0.6
    }
    fn stress(&self) -> f32 {
        ease((self.used / AIR - 0.72) / 0.28)
    }
    fn slack(&self) -> f32 {
        self.death.map_or(0., |t| ease((t - 0.22) / 1.3))
    }
    fn age_bubbles(&mut self, dt: f32) {
        for burst in &mut self.bursts {
            burst.age += dt;
            if burst.age > 3. {
                burst.count = 0;
            }
        }
    }

    pub(super) fn settle(&mut self, dt: f32, p: Vec2) -> bool {
        if !self.animating() {
            return false;
        }
        self.age_bubbles(dt);
        let t = self.death.as_mut().unwrap();
        *t = (*t + dt).min(SETTLE);
        // The last air escapes, then the body gradually loses lift.
        self.depth = (self.depth + dt * (0.18 + 0.4 * self.slack())).min(limit(p) + 0.46);
        true
    }

    fn tick(&mut self, dt: f32, room: f32, down: bool, up: bool) -> (bool, Option<Breath>) {
        let was = self.submerged();
        let target = if up {
            -ASCENT
        } else if down {
            1.55
        } else if self.depth < WATERLINE {
            -0.85
        } else {
            0.
        };
        // Integrate the same exponential stroke at low and high frame rates.
        // Arrest the glide quickly on release, but keep an eased pose.
        let rate = if target == 0. { 26. } else { 10. };
        let dv = (target - self.vertical) * (1. - (-dt * rate).exp());
        self.depth = (self.depth + target * dt - dv / rate).clamp(0., room);
        self.vertical += dv;
        if self.depth <= 0. || self.depth >= room {
            self.vertical = 0.;
        }
        if !self.submerged() {
            let cue = was.then_some(Breath::Surface(self.used / AIR));
            if was {
                self.bursts = Default::default();
            }
            self.used = (self.used - dt * RECOVERY).max(0.);
            self.deprived = 0.;
            return (false, cue);
        }
        self.age_bubbles(dt);
        let previous = self.used;
        self.used = (previous + dt).min(AIR);
        self.deprived += (dt - (AIR - previous)).max(0.);
        self.next_breath -= dt;
        let hit = self.deprived + 0.0001 >= 1.;
        if hit {
            self.deprived = (self.deprived - 1.).max(0.);
        }
        let cue = if !was {
            self.next_breath = 2.6;
            Some(Breath::Enter)
        } else if hit || (previous < AIR && self.used >= AIR) {
            Some(Breath::Choke)
        } else if self.used < AIR
            && (self.next_breath <= 0. || (previous < 15. && self.used >= 15.))
        {
            self.next_breath = 3.15 - 2.1 * self.stress();
            Some(if self.used >= 15. {
                Breath::Warning
            } else {
                Breath::Exhale
            })
        } else {
            None
        };
        (hit, cue)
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
        let (hit, cue) = d.tick(dt, room, down, up);
        // Audio can be consumed later than this tick. Only emit once.
        d.cue = cue.or(d.cue);
        if !d.submerged() {
            return;
        }
        self.bird = false;
        self.wildlife.watching = false;
        let dead = if !hit {
            false
        } else if self.mode == PlayMode::Invasion {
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
        if let Some(breath) = if dead { Some(Breath::Last) } else { cue } {
            let forward = dir(self.face);
            let mouth = xyz(
                self.p + forward * if self.eye_view() { 0.43 } else { 0.65 },
                self.motion.head_height() - 0.10,
            );
            let bursts = &mut self.motion.dive.bursts;
            bursts.rotate_right(1);
            bursts[0] = Exhale {
                mouth,
                forward,
                drift: forward * 0.21 + self.velocity.clamp_length_max(3.) * 0.11,
                age: 0.,
                count: match breath {
                    Breath::Last => 14,
                    Breath::Enter | Breath::Warning => 8,
                    Breath::Exhale => 6,
                    Breath::Choke => 3,
                    Breath::Surface(_) => 0,
                },
            };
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
        let half = if d.submerged() { 152. } else { 122. };
        ui.surface(x - half, y, half * 2., 55.);
        let status = if d.submerged() {
            if left <= 0. {
                "缺氧  立即上浮"
            } else if left <= d.return_air() {
                "立即上浮"
            } else if warn {
                "屏息  快上浮"
            } else if controls::touch_screen() {
                "屏息"
            } else {
                "屏息  空格上浮"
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
        if d.submerged() {
            // Display stable depth below the waterline, excluding head bob.
            ui.center(
                &format!("{:.1} 米", d.depth - 0.24),
                x + 37.,
                y + 23.,
                16.,
                overlay::PAPER,
                68.,
            );
        }
        ui.line(status, pt(x - half + 14., y + 23.), 17., color, 136., false);
        ui.center(
            &format!("{:.0} 秒", left.ceil()),
            x + half - 40.,
            y + 23.,
            17.,
            overlay::PAPER,
            62.,
        );
        let width = half * 2. - 30.;
        ui.meter(x - width * 0.5, y + 34., width, 8., left / AIR, color);
        if d.submerged() && left > 0. {
            // Moving notch estimates the air needed to reverse and ascend.
            let reserve = width * d.return_air() / AIR;
            ui.tile(
                x - width * 0.5 + reserve - 1.,
                y + 32.,
                2.,
                12.,
                1.,
                c(overlay::PAPER),
            );
        }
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
        let dive = &self.motion.dive;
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
        // One facing quad per bubble. The lake shader reconstructs its rim
        // and reflection from UVs, without affecting bright clothing.
        let facing = (cam.position - cam.target).normalize_or_zero();
        let side = cam.up.cross(facing).normalize_or_zero();
        let up = facing.cross(side);
        let mut budget = if self.lite { 8 } else { 16 };
        for burst in &dive.bursts {
            for i in 0..burst.count {
                let Some((p, r)) = burst.bubble(i) else {
                    continue;
                };
                let x = side * r;
                let y = up * (r * 0.91);
                s.emit_quad(
                    [p - x - y, p + x - y, p + x + y, p - x + y],
                    WHITE,
                    93.,
                    [facing; 4],
                );
                budget -= 1;
                if budget == 0 {
                    return;
                }
            }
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
    fn basin_tracks_camera_cells_and_quality_without_stale_geometry() {
        let mut basin = Basin::default();
        let p = pt(104.1, -370.9);
        let patch = basin.mesh(p, false);
        let count = |s: &Scene| s.parts.iter().map(|m| m.vertices.len()).sum::<usize>();
        let first = |s: &Scene| s.parts[0].vertices[0].position;
        assert_eq!(count(patch), (34 * 34 + 1) * 4);
        let original = first(patch);
        let corner = p.floor() - Vec2::splat(17.);
        assert_eq!(original, xyz(corner, bed(corner)));
        let buffer = patch.parts[0].vertices.as_ptr();
        assert_eq!(
            basin.mesh(p + Vec2::splat(0.6), false).parts[0]
                .vertices
                .as_ptr(),
            buffer
        );
        assert_eq!(first(basin.mesh(p - Vec2::Y, false)).xz(), corner - Vec2::Y);
        let lite = basin.mesh(p, true);
        assert_eq!(count(lite), (26 * 26 + 1) * 4);
        assert_eq!(first(lite).xz(), p.floor() - Vec2::splat(13.));
        assert_eq!(first(basin.mesh(p, false)), original);
    }

    #[test]
    fn bubbles_keep_their_origin_and_follow_the_simulation_clock() {
        let mut g = swimmer(PlayMode::Daily);
        // Entry bubbles already breach the surface before the next
        // exhale. Sample deep water for the pause and turn assertions.
        for _ in 0..10 {
            g.step_dive(0.1, true, false);
        }
        assert!(g.motion.dive.bursts[0].bubble(0).is_none());
        for _ in 0..25 {
            g.step_dive(0.1, true, false);
        }
        let burst = g.motion.dive.bursts[0];
        assert_eq!(g.motion.dive.cue, Some(Breath::Exhale));
        let (before, _) = burst.bubble(0).unwrap();
        g.face += PI;
        g.velocity = pt(2., 0.);
        g.p += pt(0.4, 0.);
        g.first_person = !g.first_person;
        g.map = true;
        g.step_dive(0.1, false, false);
        assert_eq!(g.motion.dive.bursts[0].bubble(0).unwrap().0, before);
        g.map = false;
        g.step_dive(0.1, true, false);
        let after = g.motion.dive.bursts[0];
        assert_eq!(after.mouth, burst.mouth);
        assert!(after.age > burst.age);
        let (risen, _) = after.bubble(0).unwrap();
        assert!(risen.y > before.y && risen.xz().distance(before.xz()) < 0.1);
        assert_eq!(g.motion.dive.bursts[1].count, 0);
        g.motion.dive.age_bubbles(3.);
        assert!(g.motion.dive.bursts.iter().all(|b| b.count == 0));
    }

    #[test]
    fn stroke_distance_and_ascent_reserve_hold_at_different_frame_rates() {
        for hz in [10, 30, 60, 144] {
            let dt = 1. / hz as f32;
            let mut d = Dive::default();
            for _ in 0..hz {
                d.tick(dt, 3.8, true, false);
            }
            assert!((d.depth - 1.395).abs() < 0.001);
            for _ in 0..hz {
                d.tick(dt, 3.8, false, false);
            }
            assert!((d.depth - 1.455).abs() < 0.001);
            for _ in 0..(2 * hz) {
                d.tick(dt, 3.8, true, false);
            }
            d.used = AIR - d.return_air();
            for _ in 0..(2 * hz) {
                d.tick(dt, 3.8, false, true);
            }
            assert!(!d.submerged() && d.used < AIR);
            assert!(d.bursts.iter().all(|b| b.count == 0));
        }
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
