//! A single shot retains its short-lived vapour trail even when the projectile
//! ended within the first frame. Only the projectile can award a hit.
use super::*;

pub(in crate::invasion) const WAKE_TIME: f32 = 1.05;
const CYCLE_END: f32 = 0.9;
const COMBO_WINDOW: f32 = 5.0;

pub(super) struct Impact {
    pub(super) age: f32,
    pub(super) range: f32,
    pub(super) killed: bool,
    pub(super) streak: usize,
}

#[derive(Clone, Copy)]
pub(in crate::invasion) struct Wake {
    pub(in crate::invasion) start: Vec3,
    pub(in crate::invasion) end: Vec3,
    pub(in crate::invasion) flight: f32,
    pub(in crate::invasion) fade: f32,
}
impl Wake {
    pub(in crate::invasion) fn from_shot(pr: &FirearmProj, end: Vec3) -> Self {
        // Straight flight only. Use muzzle, not the camera ray's near plane.
        let start = pr.pos - pr.vel * pr.age;
        let flight =
            ((end - start).dot(pr.vel) / pr.vel.length_squared().max(1.)).clamp(0., pr.age);
        Self {
            start,
            end,
            flight,
            fade: 0.,
        }
    }
}

#[derive(Default)]
pub(super) struct Sniper {
    cycle: Option<f32>,
    sound: u8,
    pending_reload: bool,
    optic: bool,
    drawn: Option<FirearmKind>,
    reload_phase: u8,
    combo: usize,
    window: f32,
    stopped: Vec<Wake>,
}
impl Sniper {
    pub(super) fn cancel_cycle(&mut self) {
        self.cycle = None;
        self.sound = 0;
        self.pending_reload = false;
    }
}

impl Raid {
    pub(in crate::invasion) fn begin_bolt(&mut self) {
        if let Some(run) = &mut self.sortie {
            run.sniper.cycle = Some(0.);
            run.sniper.sound = 0;
        }
    }
    pub(in crate::invasion) fn bolt_age(&self) -> Option<f32> {
        self.sortie.as_ref()?.sniper.cycle
    }
    pub(in crate::invasion) fn cycling_bolt(&self) -> bool {
        self.bolt_age().is_some()
    }
    pub(in crate::invasion) fn bolt_unscoped(&self) -> bool {
        self.bolt_age()
            .is_some_and(|age| (0.175..0.85).contains(&age))
    }
    pub(crate) fn sniper_report(&self) -> (bool, u16) {
        (
            hall::inside(self.player),
            self.ammo[FirearmKind::SniperRifle.index()],
        )
    }
    pub(crate) fn sniper_handling(&mut self) -> u8 {
        let Some(s) = self.sortie.as_mut() else {
            return 0;
        };
        let equipped = self.equipped_firearm == Some(FirearmKind::SniperRifle);
        let optic = equipped && self.ads > 0.77;
        let weapon = self.equipped_firearm;
        let phase = if self.equipped_firearm.is_some() {
            self.magazine
                .reload_remaining()
                .map_or(0, |t| if t > 0.34 { 1 } else { 2 })
        } else {
            0
        };
        let r = &mut s.sniper;
        let event = if phase != 0 && phase != r.reload_phase {
            phase + 1
        } else if phase == 0 && ((optic && !r.optic) || (weapon.is_some() && r.drawn != weapon)) {
            1
        } else {
            0
        };
        r.drawn = weapon;
        r.optic = optic;
        r.reload_phase = phase;
        event
    }
    pub(crate) fn take_bolt_sound(&mut self) -> u8 {
        self.sortie
            .as_mut()
            .map_or(0, |run| std::mem::take(&mut run.sniper.sound))
    }
    pub(in crate::invasion) fn sniper_wakes(&self) -> &[Wake] {
        self.sortie
            .as_ref()
            .map_or(&[], |run| run.sniper.stopped.as_slice())
    }
    pub(in crate::invasion) fn stop_wake(&mut self, wake: Wake) {
        if let Some(run) = &mut self.sortie {
            run.sniper.stopped.push(wake);
        }
    }
    pub(in crate::invasion) fn sniper_hit(&mut self, at: Vec3, killed: bool) {
        let Some(run) = &mut self.sortie else { return };
        let sniper = &mut run.sniper;
        if killed {
            sniper.combo = if sniper.window > 0. {
                sniper.combo + 1
            } else {
                1
            };
            sniper.window = COMBO_WINDOW;
        }
        run.impact = Some(Impact {
            age: 0.,
            range: xyz(self.player, self.player_eye_h).distance(at),
            killed,
            streak: sniper.combo,
        });
        self.hitmarker_timer = if killed { 0.20 } else { 0.15 };
    }
    pub(super) fn update_sniper(&mut self, dt: f32, reload: bool) -> bool {
        let Some(run) = &mut self.sortie else {
            return reload;
        };
        if let Some(impact) = &mut run.impact {
            impact.age += dt;
            if impact.age >= 1. {
                run.impact = None;
            }
        }
        let s = &mut run.sniper;
        s.window = (s.window - dt).max(0.);
        s.stopped.retain_mut(|wake| {
            wake.fade += dt;
            wake.fade < WAKE_TIME
        });
        let Some(age) = s.cycle else { return reload };
        let next = age + dt;
        if age < 0.28 && next >= 0.28 {
            s.sound = 1;
        }
        if age < 0.535 && next >= 0.535 {
            s.sound = 2;
        }
        s.pending_reload |= reload;
        if next < CYCLE_END {
            s.cycle = Some(next);
            return false;
        }
        s.cycle = None;
        let queued = std::mem::take(&mut s.pending_reload);
        if self.ammo[FirearmKind::SniperRifle.index()] == 0 {
            self.select_sortie_weapon(None, true);
            return false;
        }
        queued
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Game {
    // Replay the live input for each requested instant. A camera export
    // renders twice per view; it must never fire twice or award a second pack.
    pub(super) fn shot_photo(&mut self, scene: &Scene, ticks: i32) -> Camera3D {
        if std::env::args().any(|a| a == "--hall-shot") {
            self.hall_photo(1, scene);
            let r = &mut self.raid;
            let eye = xyz(self.p, r.player_eye_h);
            let delta = r
                .mini_frogs
                .iter()
                .find(|f| hall::inside(f.pos))
                .unwrap()
                .center()
                - eye;
            self.yaw = delta.x.atan2(-delta.z);
            self.face = self.yaw;
            self.head_pitch = -delta.y.atan2(delta.xz().length()) - 0.06;
            r.player_face = self.face;
            r.player_yaw = self.yaw;
            r.player_pitch = self.head_pitch;
            r.sortie.as_mut().unwrap().notice_time = 0.;
        } else if std::env::args().any(|a| a == "--shot-demo") {
            self.start_extraction_at(0);
            self.step_insertion(0., scene, true);
        } else {
            self.start_extraction();
            self.prepare_invasion_scene(scene);
        }
        let r = &mut self.raid;
        r.select_sortie_weapon(Some(1), false);
        r.equip_anim = 1.;
        r.firearm_cd = 0.;
        r.ads = 1.;
        r.ads_toggled = true;
        let dt = 1. / 120.;
        for i in 0..ticks {
            self.photo_step(
                scene,
                dt,
                Input {
                    fire: i == 0,
                    ..Default::default()
                },
            );
        }
        self.camera(&scene.walls)
    }

    pub(super) fn photo_step(&mut self, scene: &Scene, dt: f32, input: Input) {
        let cam = self.camera(&scene.walls);
        let forward = (cam.target - cam.position).normalize_or_zero();
        let right = forward.cross(cam.up).normalize_or_zero();
        let live = LivePlayer {
            pos: self.p,
            h: self.h,
            eye_h: cam.position.y,
            face: self.face,
            yaw: self.yaw,
            pitch: self.head_pitch,
            first_person: true,
            cam_pos: cam.position,
            cam_fwd: forward,
            cam_right: right,
            cam_up: right.cross(forward),
            ..Default::default()
        };
        self.raid
            .advance_with_player(dt, input, &scene.walls, self.lite, Some(live));
        self.head_pitch += self.raid.take_pitch_kick();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faster_sniper_rounds_are_limited_to_library_modes() {
        let mut g = Game::default();
        for mode in 0..3 {
            match mode {
                0 => g.start_invasion(0),
                1 => g.start_extraction(),
                _ => g.deploy_defense(0),
            }
            let r = &mut g.raid;
            let k = FirearmKind::SniperRifle;
            r.ammo[k.index()] = 5;
            r.fire_firearm(k);
            let p = r.firearm_projs[0];
            let speed = if mode == 0 { 225. } else { 900. };
            assert!((p.vel.length() - speed).abs() < 0.001);
            assert!((p.vel.length() * p.life - 371.25).abs() < 0.001);
        }
    }

    #[test]
    fn last_frame_sniper_sweep_stops_at_cover_range_or_enemy() {
        let mut g = Game::default();
        g.deploy_defense(0);
        g.step_insertion(0., &campus::world(), true);
        let r = &mut g.raid;
        r.mini_frogs.retain(|f| f.pos == pt(0., -136.));
        let target = r.mini_frogs[0].center();
        let hp = r.mini_frogs[0].hp;
        let mut fire = |distance: f32, range: f32| {
            let origin = target - Vec3::Z * distance;
            r.firearm_projs.push(FirearmProj {
                pos: origin,
                origin,
                vel: Vec3::Z * 900.,
                kind: FirearmKind::SniperRifle,
                age: 0.,
                life: range / 900.,
            });
            let count = r.sniper_wakes().len();
            r.step_firearms(0.05, 100);
            assert!(r.firearm_projs.is_empty());
            assert_eq!(r.sniper_wakes().len(), count + 1);
            (
                r.sniper_wakes()[count].end.z,
                r.mini_frogs.first().map_or(0., |f| f.hp),
            )
        };
        let (end, health) = fire(15., 20.);
        assert!((end + 145.52).abs() < 0.001);
        assert_eq!(health, hp);
        let (end, health) = fire(6., 2.);
        assert!((end - (target.z - 4.)).abs() < 0.001);
        assert_eq!(health, hp);
        let (end, health) = fire(6., 8.);
        assert!(end <= target.z && health < hp);
    }

    #[test]
    fn bolt_cycle_queues_reload_without_adding_or_wasting_a_round() {
        let mut g = Game::default();
        g.start_extraction();
        let r = &mut g.raid;
        r.select_sortie_weapon(Some(1), false);
        r.firearm_cd = 0.;
        let mut sounds = Vec::new();
        for i in 0..65 {
            r.step_sortie(
                1. / 60.,
                Input {
                    fire: true,
                    reload: i == 12,
                    ..Default::default()
                },
                100,
            );
            match r.take_bolt_sound() {
                0 => {}
                n => sounds.push(n),
            }
        }
        assert_eq!(sounds, [1, 2]);
        assert_eq!(r.ammo[WEAPONS[1].index()], 19);
        assert!(r.magazine.reloading());
        assert!(!r.cycling_bolt());
    }
    #[test]
    fn a_fast_ground_hit_leaves_only_a_short_trail_and_never_counts_as_a_kill() {
        let mut g = Game::default();
        g.start_extraction();
        let r = &mut g.raid;
        r.firearm_projs.push(FirearmProj {
            origin: xyz(ENTRY, 1.6),
            pos: xyz(ENTRY, 1.6),
            vel: vec3(0., -150., -150.),
            kind: FirearmKind::SniperRifle,
            age: 0.,
            life: 1.,
        });
        r.step_sortie(1. / 60., Input::default(), 100);
        assert!(r.firearm_projs.is_empty());
        assert_eq!(r.sniper_wakes().len(), 1);
        assert!(r.sortie.as_ref().unwrap().impact.is_none());
        assert_eq!(r.mini_frogs_defeated, 0);
        assert_eq!(r.hit_sfx, 6);
        for _ in 0..30 {
            r.step_sortie(1. / 60., Input::default(), 100);
        }
        assert_eq!(r.sniper_wakes().len(), 1);
        for _ in 0..36 {
            r.step_sortie(1. / 60., Input::default(), 100);
        }
        assert!(r.sniper_wakes().is_empty());
    }
    #[test]
    fn switching_during_bolt_does_not_cancel_the_shot_or_replay_sounds() {
        let fire = Input {
            fire: true,
            ..Default::default()
        };
        for hz in [30, 60, 144] {
            let mut g = Game::default();
            g.start_extraction();
            let r = &mut g.raid;
            let dt = 1. / hz as f32;
            let [primary, sniper] = WEAPONS.map(FirearmKind::index);
            r.select_sortie_weapon(Some(1), false);
            r.firearm_cd = 0.;
            r.step_sortie(dt, fire, 100);
            let interval = r.firearm_cd;
            assert!(interval > 1. && r.cycling_bolt());
            assert_eq!(r.ammo[sniper], 19);
            let traces = r.firearm_projs.len() + r.sniper_wakes().len();
            assert_eq!(traces, 1);
            r.select_sortie_weapon(Some(0), false);
            assert!(!r.cycling_bolt());
            assert_eq!(r.firearm_projs.len() + r.sniper_wakes().len(), traces);
            assert_eq!(r.firearm_cd, 0.17);
            let mut ticks = 0;
            while ticks as f32 * dt < 0.17 {
                assert_eq!(r.ammo[primary], 120);
                ticks += 1;
                r.step_sortie(dt, fire, 100);
            }
            assert_eq!(r.ammo[primary], 119);
            r.select_sortie_weapon(Some(1), false);
            assert!((r.firearm_cd - (interval - ticks as f32 * dt)).abs() < 1e-5);
            while (ticks as f32 + 1.) * dt < interval - 1e-5 {
                ticks += 1;
                r.step_sortie(dt, fire, 100);
                assert_eq!(r.take_bolt_sound(), 0);
                assert_eq!(r.ammo[sniper], 19);
            }
            // Float rounding can place an exact frame boundary one tick later.
            for _ in 0..2 {
                r.step_sortie(dt, fire, 100);
                assert_eq!(r.take_bolt_sound(), 0);
            }
            assert_eq!(r.ammo[sniper], 18);
            assert_eq!(r.ammo[primary], 119);
        }
    }

    #[test]
    fn revolver_and_heavy_strike_recover_independently_while_stowed() {
        let mut g = Game::default();
        g.start_extraction();
        let r = &mut g.raid;
        let mut bag = crate::armory::Armory::default().bag();
        bag.guns[0] = Some(9);
        bag.blade = 0;
        r.apply_kit(bag);
        let primary = WEAPONS[0].index();
        let start = r.ammo[primary];
        let fire = Input {
            fire: true,
            ..Default::default()
        };
        let heavy = Input {
            ads: true,
            ..Default::default()
        };
        r.inspect_gun();
        r.advance_inspect(0.8, false);
        assert!(r.inspection() > 0.);
        r.step_sortie(0.01, fire, 100);
        assert_eq!(r.inspection(), 0.);
        let shot = &r.firearm_projs[0];
        let muzzle = shot.pos - shot.vel * shot.age;
        assert!(muzzle.distance(r.weapon_muzzle_world(WEAPONS[0])) < 0.001);
        let pistol = r.firearm_cd;
        r.select_sortie_weapon(Some(2), false);
        assert_eq!(r.firearm_cd, 0.21);
        for _ in 0..10 {
            r.step_sortie(0.02, heavy, 100);
            assert_eq!(r.blade_pose().unwrap().phase, 0.);
        }
        r.step_sortie(0.02, heavy, 100);
        assert!(r.blade_pose().unwrap().phase > 0.);
        let knife = r.firearm_cd;
        r.select_sortie_weapon(Some(0), false);
        assert!((r.firearm_cd - (pistol - 0.22)).abs() < 1e-5);
        for _ in 0..9 {
            r.step_sortie(0.02, fire, 100);
            assert_eq!(r.ammo[primary], start - 1);
        }
        r.step_sortie(0.02, fire, 100);
        assert_eq!(r.ammo[primary], start - 2);
        r.select_sortie_weapon(Some(2), false);
        assert!((r.firearm_cd - (knife - 0.2)).abs() < 1e-5);
        for _ in 0..22 {
            r.step_sortie(0.02, heavy, 100);
            assert_eq!(r.blade_pose().unwrap().phase, 0.);
        }
        for _ in 0..2 {
            r.step_sortie(0.02, heavy, 100);
        }
        assert!(r.blade_pose().unwrap().phase > 0.);
    }

    #[test]
    fn last_round_does_not_shorten_the_next_draw() {
        let mut g = Game::default();
        g.start_extraction();
        let r = &mut g.raid;
        r.ammo[WEAPONS[0].index()] = 1;
        r.firearm_cd = 0.004;
        r.step_sortie(
            0.016,
            Input {
                fire: true,
                ..Default::default()
            },
            100,
        );
        assert!(r.blade_active());
        assert_eq!(r.firearm_cd, 0.21);
    }
}
