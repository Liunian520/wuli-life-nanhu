//! The camera and the rig follow one timeline. The gameplay pawn stays
//! grounded throughout; neither a skipped arrival nor slow frames can cause
//! fall damage, consume the clock, or simulate any combat before handoff.
use super::*;
use crate::overlay::{Hud, MINT, PAPER, SUN};
use crate::traversal::ease;

const DURATION_S: f32 = 4.1;
const LINES: [(Vec2, Vec2); DROP_NAMES.len()] = [
    (Vec2::new(0., -176.), Vec2::new(0., -136.)),
    (Vec2::new(-33., -152.), Vec2::new(-12., -138.)),
    (Vec2::new(33., -152.), Vec2::new(12., -138.)),
];

pub(super) struct Landing {
    elapsed: f32,
}
struct Pose {
    hook: Vec3,
    feet: Vec3,
    upper: Vec3,
    waist: Vec3,
    yaw: f32,
    bend: f32,
    handoff: f32,
}

impl Raid {
    pub(crate) fn insertion_time(&self) -> Option<f32> {
        Some(self.sortie.as_ref()?.landing.as_ref()?.elapsed)
    }
    pub(crate) fn dropping(&self) -> bool {
        self.insertion_time().is_some()
    }
    pub(crate) fn drop_index(&self) -> usize {
        self.sortie.as_ref().map_or(0, |s| s.drop_index)
    }
    pub(super) fn insertion_hud(&self, font: &Font, t: f32) {
        let ui = Hud::new(font);
        let l = ui.layout;
        ui.surface(20., 20., 262., 84.);
        ui.line("直升机索降", pt(36., 49.), 19., MINT, 113., false);
        ui.line(
            DROP_NAMES[self.drop_index()],
            pt(166., 49.),
            19.,
            PAPER,
            105.,
            false,
        );
        ui.line(
            "占领区   博学广场 · 图书馆",
            pt(36., 78.),
            16.,
            PAPER,
            227.,
            false,
        );
        ui.meter(36., 88., 230., 4., t / DURATION_S, SUN);
        if !controls::touch_screen() {
            ui.surface(l.w - 232., l.h - 65., 212., 43.);
            ui.center(
                "空格 / 回车   跳过入场",
                l.w - 126.,
                l.h - 37.,
                16.,
                PAPER,
                192.,
            );
        }
    }
}

impl Game {
    pub(crate) fn start_extraction_at(&mut self, index: usize) {
        self.start_extraction();
        let index = if index < LINES.len() { index } else { 0 };
        let (point, target) = LINES[index];
        self.p = point;
        self.h = traversal::surface_height(point, 99.);
        let d = target - point;
        self.yaw = d.x.atan2(-d.y);
        self.face = self.yaw;
        self.pitch = 1.1_f32.atan2(d.length());
        self.head_pitch = self.pitch - 0.06;
        let raid = &mut self.raid;
        raid.player = self.p;
        raid.player_h = self.h;
        raid.player_eye_h = self.h + 1.64;
        raid.player_face = self.face;
        raid.player_yaw = self.yaw;
        raid.player_pitch = self.head_pitch;
        let run = raid.sortie.as_mut().unwrap();
        run.drop_index = index;
        run.landing = Some(Landing { elapsed: 0. });
    }

    pub(crate) fn step_insertion(&mut self, dt: f32, scene: &Scene, skip: bool) {
        self.prepare_invasion_scene(scene);
        let Some(s) = self.raid.sortie.as_mut() else {
            return;
        };
        let Some(landing) = s.landing.as_mut() else {
            return;
        };
        landing.elapsed += dt;
        if skip || landing.elapsed >= DURATION_S {
            s.landing = None;
            // Let the viewmodel rise into frame on a normal landing. A skip
            // hands the player the ready weapon immediately.
            self.raid.equip_anim = if skip { 1. } else { 0. };
        }
    }

    fn descent_pose(&self, t: f32) -> Pose {
        let turn = Quat::from_rotation_y(-self.yaw);
        let local = |x, y, z| xyz(self.p, self.h) + turn * vec3(x, y, z);
        let release = ease((t - 0.50) / 0.46);
        let down = ease((t - 0.69) / 2.66);
        let handoff = ease((t - 3.22) / 0.88);
        let height = (1. - down) * 16.5;
        let swing = (t * 4.45).sin() * (1. - down);
        let hook = local(
            0.14 + 0.15 * (t * 2.).sin(),
            18.65 + 0.085 * (t * 4.).cos() + handoff * 1.8,
            -0.295 + (t * 2.4).cos() * 0.17,
        );
        let feet = local(
            swing * 0.24,
            height + 0.105 * (1. - release),
            (1. - down) * (-0.39 * (1. - release) + 0.16 * swing),
        );
        Pose {
            hook,
            feet,
            yaw: self.yaw + std::f32::consts::FRAC_PI_2,
            upper: feet + turn * vec3(0.14, 1.833, -0.295),
            waist: feet + turn * vec3(0.024, 1.096, -0.222),
            bend: 1. - ease((t - 3.02) / 0.36),
            handoff,
        }
    }

    pub(crate) fn insertion_camera(&self) -> Option<Camera3D> {
        let t = self.raid.insertion_time()?;
        let pose = self.descent_pose(t);
        let turn = Quat::from_rotation_y(-self.yaw);
        let follow = ease((t - 0.35) / 1.64);
        let back = ease((t - 1.73) / 1.62);
        let eye = self.eye_camera();
        let open = pose.hook + turn * vec3(-6.8 + t * 1.45, 2.78, 10.9);
        let above =
            pose.feet + turn * vec3(-3.15 + back * 2.32, 3.4 - 1.57 * back, 3.7 - 1.03 * back);
        let start_aim = pose.hook + turn * vec3(1.6, -1.36, -1.6);
        let body_aim = pose.feet + turn * vec3(0., 1.06 + back * 0.28, -0.15 - back * 1.05);
        let position = open.lerp(above, follow);
        let forward = (start_aim.lerp(body_aim, follow) - position).normalize();
        let direction = forward
            .lerp((eye.target - eye.position).normalize(), pose.handoff)
            .normalize();
        // Pass the left shoulder before centring on the eye. A straight
        // camera push would intersect the backpack and the back of the head.
        let arc = (pose.handoff * std::f32::consts::PI).sin();
        let position = position.lerp(eye.position, pose.handoff)
            + turn * vec3(-0.65 * arc, -0.079 * arc, -0.96 * arc);
        let angle = 0.78 + 0.19 * follow;
        Some(Camera3D {
            position,
            target: position + direction * 4.,
            fovy: angle + (eye.fovy - angle) * pose.handoff,
            ..eye
        })
    }

    pub(crate) fn draw_insertion(&self, s: &mut Scene) {
        let Some(t) = self.raid.insertion_time() else {
            return;
        };
        let pose = self.descent_pose(t);
        if pose.handoff > 0.86 {
            return;
        }
        let old = (s.origin, s.yaw);
        helicopter::draw(s, pose.hook, pose.yaw, t);
        models::rappeller(s, pose.feet, self.yaw, pose.bend, self.look);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        let rope = 0x463b2a;
        let turn = Quat::from_rotation_y(-self.yaw);
        s.rod(pose.hook, pose.upper, 0.027, 0.027, rope, 6);
        s.rod(pose.upper, pose.waist, 0.027, 0.027, rope, 6);
        s.rod(
            pose.waist,
            pose.waist + Vec3::Y * 0.14,
            0.052,
            0.044,
            0xffaf27,
            6,
        );
        for side in [-1., 1.] {
            s.rod(
                pose.waist,
                pose.feet + turn * vec3(0.15 * side, 0.957, 0.),
                0.026,
                0.043,
                0x263339,
                6,
            );
        }
        let mut prev = pose.waist;
        for i in 1..=12 {
            let u = i as f32 / 12.;
            let y = (pose.waist.y - self.h - 0.06) * u;
            let sway = u * (t * 3.7 - u * 5.).sin() * 0.28;
            let next = pose.waist + turn * vec3(-0.3 * u + sway, -y, -0.19 * u);
            s.rod(prev, next, 0.027, 0.027, rope, 5);
            prev = next;
        }
        (s.origin, s.yaw) = old;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn insertion_photo(&mut self, idx: usize, scene: &Scene) -> Camera3D {
        let (drop, t) = if std::env::args().any(|a| a == "--film") {
            (0, idx as f32 / 30.)
        } else {
            (idx / 7, [0.15, 1.18, 1.98, 2.78, 3.29, 3.78, 4.4][idx % 7])
        };
        self.start_extraction_at(drop);
        self.step_insertion(t, scene, false);
        if !self.raid.dropping() {
            self.raid.equip_anim = ((t - DURATION_S) * 4.4).clamp(0., 1.);
        }
        self.camera(&scene.walls)
    }
}

#[test]
fn arrival_is_safe_and_clock_starts_on_the_ground() {
    let scene = campus::world();
    let mut game = Game::default();
    for (i, (p, goal)) in LINES.into_iter().enumerate() {
        for skip in [false, true] {
            game.start_extraction_at(i);
            assert!(clear(&scene.walls, p, 0.6), "obstructed {p:?}");
            assert!(game.h.abs() < 0.5, "height {} at {p:?}", game.h);
            assert!(dir(game.yaw).dot((goal - p).normalize()) > 0.9999);
            for _ in 0..125 {
                let Some(cam) = game.insertion_camera() else {
                    break;
                };
                assert!(cam.position.is_finite() && cam.target.is_finite());
                game.step_insertion(1. / 30., &scene, skip);
                if skip {
                    break;
                }
            }
            assert!(!game.raid.dropping());
            assert_eq!(game.raid.drop_index(), i);
            assert_eq!(game.p, p);
            assert_eq!(game.raid.player, p);
            assert_eq!(game.raid.mini_frogs.len(), 18);
            assert_eq!(game.raid.sortie.as_ref().unwrap().remaining, DURATION);
            assert!(game.raid.mini_frogs.iter().all(|f| f.pos.distance(p) > 18.));
        }
    }
}
