//! Three two-second clips at 30 fps. Replaying each input prefix from a fresh
//! sortie keeps both survey passes identical, even when seeking backwards.
use super::*;

const CLIP: usize = 60;
const DT: f32 = 1. / 120.;

impl Game {
    // Fixed third-person views reuse the live hero, rig and apparel meshes.
    pub(super) fn student_photo(&mut self, idx: usize, scene: &Scene) -> Camera3D {
        self.deploy_defense(0);
        self.step_insertion(0., scene, true);
        self.first_person = idx >= 8;
        self.yaw = 0.;
        self.face = 0.;
        self.head_pitch = if self.first_person {
            [0.74, 1.04, 1.25, 1.35][idx - 8]
        } else {
            0.
        };
        if matches!(idx, 1 | 4 | 5 | 6 | 7 | 11) {
            self.raid.select_sortie_weapon(Some(2), false);
            self.raid.step_blade(1., Input::default());
        }
        let cam = self.sortie_camera(scene);
        if self.first_person {
            return cam;
        }
        let (x, z, y, focus, angle) = [
            (1.4, -3.3, 1.2, 0.96, 0.64),
            (-1.6, 3.1, 1.17, 0.95, 0.66),
            (-3.3, 0.5, 1.26, 0.96, 0.68),
            (1.9, 2.2, 1.52, 1.11, 0.68),
            (0.36, -1.6, 1.68, 1.55, 0.48),
            (-1.1, -1.3, 1.68, 1.58, 0.46),
            (-0.9, 1.6, 1.72, 1.44, 0.55),
            (0., -3.2, 1.35, 0.97, 0.72),
        ][idx];
        Camera3D {
            position: xyz(self.p + pt(x, z), self.h + y),
            target: xyz(self.p, self.h + focus),
            fovy: angle,
            ..cam
        }
    }

    pub(super) fn movement_photo(&mut self, idx: usize, scene: &Scene) -> Camera3D {
        self.start_extraction();
        let clip = idx / CLIP;
        let ticks = (idx % CLIP) * 4;
        let seconds = ticks as f32 * DT;
        let mut bag = crate::armory::Armory::default().bag();
        bag.guns[0] = Some(23);
        (bag.blade, bag.glove, bag.skin) = (7, 7, 8);
        self.raid.apply_kit(bag);
        if clip == 0 {
            self.raid.equipped_firearm = None;
        }
        let vault = clip == 2;
        self.p = match clip {
            0 => approach::front(0),
            1 => library::CENTER + pt(0., -32.),
            // Run up to the actual stone planter at the west practice spot.
            _ => library::CENTER + pt(-10., 47.8),
        };
        self.h = if clip == 0 {
            traversal::surface_height(self.p, 99.)
        } else {
            library::DECK
        };
        self.yaw = if vault { 0. } else { std::f32::consts::PI };
        self.face = self.yaw;
        self.motion.grounded = true;
        let speed = if vault {
            2.1
        } else {
            self.motion.speed(true) * 1.24 * self.raid.carry_pace()
        };
        let forward = dir(self.yaw);
        self.velocity = forward * speed;
        self.raid.sortie.as_mut().unwrap().running = if vault { 0. } else { 1. };

        // At most 2.2 m between collision queries. The same hold threshold,
        // lip probe, clearance checks and landing apply as in live play.
        const JUMP: usize = 72;
        for tick in 0..ticks {
            if tick % 24 == 0 {
                self.nearby_solids(scene);
            }
            let wish = if vault && tick >= 129 {
                Vec2::ZERO
            } else {
                forward
            };
            self.velocity =
                chase::fps_velocity(self.velocity, wish, speed, self.motion.grounded, DT);
            self.foot_step_with_input(
                DT,
                vault && tick == JUMP,
                vault && (JUMP..114).contains(&tick),
                wish,
            );
        }
        self.pitch = if vault {
            let look = traversal::ease((seconds - 0.23) / 0.6);
            let recover = traversal::ease((seconds - 0.94) / 0.82);
            0.24 + 0.79 * look - 0.92 * recover
        } else {
            0.09
        };
        self.head_pitch = self.pitch - 0.06;
        let r = &mut self.raid;
        let elapsed = idx as f32 / 30.;
        r.time += elapsed;
        r.sortie.as_mut().unwrap().remaining -= elapsed;
        r.speed = self.velocity.length();
        r.stride = self.phase;
        r.player_airborne = !self.motion.grounded;
        r.mantle = self.motion.mantle_phase();
        r.player_eye_h = self.h + self.motion.head_height();
        self.sortie_camera(scene)
    }
}

#[cfg(test)]
#[test]
fn movement_reel_runs_then_catches_the_practice_ledge_repeatably() {
    let scene = campus::world();
    let mut g = Game::default();
    let store = g.store;
    for start in [0, CLIP] {
        g.movement_photo(start, &scene);
        let origin = g.p;
        g.movement_photo(start + CLIP - 1, &scene);
        assert_eq!(g.raid.blade_active(), start == 0);
        assert!(g.raid.run_pose() > 0.95 && (g.p - origin).y > 16.);
    }
    let mut contact = None;
    for idx in CLIP * 2..CLIP * 3 {
        let cam = g.movement_photo(idx, &scene);
        if let Some((t, rise, edge)) = g.raid.mantle {
            assert!(rise > 0.32 && (edge.y - library::DECK - 1.06).abs() < 0.01);
            if (0.33..=0.56).contains(&t) {
                let ray = (edge - cam.position).normalize();
                assert!(ray.dot((cam.target - cam.position).normalize()) > 0.87);
                contact = Some((idx, cam, g.raid.mantle, g.raid.stride));
            }
        }
    }
    assert!(g.motion.grounded && (g.h - library::DECK - 1.06).abs() < 0.01);
    let (idx, cam, mantle, stride) = contact.expect("no first-person hand plant");
    let replay = g.movement_photo(idx, &scene);
    assert_eq!((cam.position, cam.target), (replay.position, replay.target));
    assert_eq!((mantle, stride), (g.raid.mantle, g.raid.stride));
    assert_eq!(store, g.store);
}
