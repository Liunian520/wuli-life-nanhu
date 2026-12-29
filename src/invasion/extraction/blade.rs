//! The blade shares the empty firearm slot with other modes, but only a
//! deployed solo raid is allowed to use it. Strike at the crossing of the
//! animation's contact frame, even if a slow render skips that frame.
use super::*;
mod claw;
mod flourish;
mod styles;

fn timing(kind: u8) -> (f32, f32) {
    match kind {
        1 => (flourish::DRAW, flourish::SHOW),
        7 | 14 => claw::timing(kind),
        _ => styles::timing(kind),
    }
}

#[derive(Default)]
pub(super) struct Blade {
    pub(super) phase: f32,
    pub(super) duration: f32,
    heavy: bool,
    reverse: bool,
    sound: u8,
    flip: f32,
    inspect: f32,
}

impl Blade {
    pub(super) fn draw(&mut self, index: u8) {
        *self = Self {
            flip: timing(index).0,
            sound: if index == 1 { 2 } else { 1 },
            ..Default::default()
        };
    }
}

// Variants share the three existing attack rhythms. Cosmetic choices cannot
// create a stronger fourth tier in the shop.
fn style(kind: u8) -> u8 {
    match kind {
        1 | 3 | 6 | 7 | 10 | 12 | 14 | 20 => 1,
        2 | 5 | 8 | 9 | 11 | 15 | 21 => 2,
        _ => 0,
    }
}

pub(in crate::invasion) struct Pose {
    pub kind: u8,
    pub phase: f32,
    pub heavy: bool,
    pub side: f32,
    #[cfg(test)]
    pub flip: f32,
    #[cfg(test)]
    pub inspect: f32,
    pub flourish: flourish::Motion,
    pub offhand: Vec3,
}

impl Raid {
    pub(crate) fn inspection_time(blade: u8) -> f32 {
        timing(blade).1
    }
    // Isolate the fitting room from the player's gear, enemies and timers.
    // Sample the same motion curves used during a sortie at the given second.
    pub(crate) fn fitting(blade: u8, glove: u8, skin: u8, elapsed: Option<f32>) -> Self {
        let mut r = Self {
            sortie: Some(Box::new(Sortie::new(0, true))),
            player_first_person: true,
            equip_anim: 1.,
            time: INTRO + 0.5,
            ..Self::default()
        };
        r.apply_kit(crate::armory::Bag {
            blade,
            glove,
            skin,
            ..Default::default()
        });
        let state = &mut r.sortie.as_mut().unwrap().blade;
        state.flip = 0.;
        state.inspect =
            elapsed.map_or(0., |seconds| (1. - seconds / timing(blade).1).clamp(0., 1.));
        r
    }
    pub(crate) fn blade_active(&self) -> bool {
        self.extracting() && self.equipped_firearm.is_none()
    }

    pub(in crate::invasion) fn blade_pose(&self) -> Option<Pose> {
        if self.equipped_firearm.is_some() {
            return None;
        }
        let run = self.sortie.as_ref()?;
        let blade = &run.blade;
        let kind = run.kit.blade;
        let flip = (blade.flip / timing(kind).0).min(1.);
        Some(Pose {
            kind,
            phase: blade.phase,
            #[cfg(test)]
            inspect: blade.inspect,
            heavy: blade.heavy,
            side: if blade.reverse { -1. } else { 1. },
            #[cfg(test)]
            flip,
            flourish: match kind {
                1 => flourish::motion(flip, blade.inspect),
                7 | 14 => claw::motion(kind, flip, blade.inspect),
                _ => styles::motion(kind, flip, blade.inspect),
            },
            offhand: if kind == 10 {
                styles::twin(flip, blade.inspect)
            } else {
                Vec3::ZERO
            },
        })
    }

    pub(in crate::invasion) fn looping_inspect(&self) -> bool {
        self.blade_active()
            && self
                .sortie
                .as_ref()
                .is_some_and(|s| s.blade.inspect <= 0. && s.blade.duration <= 0.)
    }
    pub(crate) fn take_blade_sound(&mut self) -> u8 {
        self.sortie
            .as_mut()
            .map_or(0, |run| std::mem::take(&mut run.blade.sound))
    }

    pub(super) fn step_blade(&mut self, dt: f32, input: Input) {
        let run = self.sortie.as_mut().unwrap();
        let blade = &mut run.blade;
        let kind = run.kit.blade;
        blade.flourish(kind, dt, input.inspect);
        if blade.duration <= 0. && self.firearm_cd <= 0. && (input.fire || input.ads) {
            blade.heavy = input.ads;
            blade.inspect = 0.;
            blade.phase = 0.;
            blade.flip = 0.;
            blade.reverse = !blade.reverse;
            blade.duration = match (style(kind), blade.heavy) {
                (1, false) => 0.275,
                (2, false) => 0.59,
                (_, false) => 0.35,
                (1, true) => 0.54,
                (2, true) => 0.94,
                (_, true) => 0.66,
            };
            self.firearm_cd = blade.duration;
        }
        if blade.duration <= 0. {
            return;
        }
        let old = blade.phase;
        blade.phase = (old + dt / blade.duration).min(1.);
        if old < 0.22 && blade.phase >= 0.22 {
            blade.sound = if blade.heavy { 5 } else { 4 };
        }
        let strike = old < 0.42 && blade.phase >= 0.42;
        let heavy = blade.heavy;
        if blade.phase >= 1. {
            blade.duration = 0.;
            blade.phase = 0.;
        }
        if strike {
            self.blade_contact(kind, heavy);
        }
    }

    fn blade_contact(&mut self, kind: u8, heavy: bool) {
        let (reach, arc, damage, color) = match style(kind) {
            1 => (1.95, 0.48, if heavy { 76. } else { 35. }, 0x72eee1),
            2 => (2.52, 0.24, if heavy { 176. } else { 85. }, 0xffba52),
            _ => (2.18, 0.62, if heavy { 115. } else { 54. }, 0xd9efff),
        };
        let facing = self.aim_ray().1.xz().normalize_or_zero();
        let origin = xyz(self.player, self.player_h + 1.);
        let mut targets = Vec::new();
        for (i, frog) in self.mini_frogs.iter().enumerate() {
            let d = frog.pos - self.player;
            let dist = d.length();
            if dist > reach
                || d.dot(facing) < arc * dist
                || (frog.floor() - self.player_h).abs() > 1.28
                || (frog.center().y - origin.y).abs() > 1.45
                || self
                    .sortie
                    .as_ref()
                    .and_then(|s| s.indoor_grid(frog.pos))
                    .or(self.mini_walls.as_ref())
                    .is_some_and(|g| !g.can_hit(self.player, frog.pos))
                || self.hall_hit(origin, frog.center()).is_some()
            {
                continue;
            }
            targets.push((i, dist));
        }
        targets.sort_by(|a, b| a.1.total_cmp(&b.1));
        targets.truncate(if style(kind) == 2 { 3 } else { 1 });
        // Higher indices first: each kill can swap_remove from the live list.
        targets.sort_by_key(|t| std::cmp::Reverse(t.0));
        if !targets.is_empty() {
            self.hitmarker_crit = false;
            self.hitmarker_timer = 0.18;
            self.hitstop = self.hitstop.max(if heavy { 0.055 } else { 0.025 });
        }
        for (i, _) in targets {
            let at = self.mini_frogs[i].center();
            let dead = self.damage_mini_frog(i, damage);
            self.hit_sfx = self.hit_sfx.max(if dead { 2 } else { 1 });
            self.spawn_hit_sparks(at, color, if heavy { 5 } else { 3 });
            self.push_burst(at, 0.13, 0.5, color, BurstKind::Starburst);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Game {
    /// Play the same switch and F inputs on a 120 Hz simulation clock.
    /// Recreate the input prefix for repeatable screenshots in either pass.
    pub(super) fn knife_photo(&mut self, kind: u8, idx: usize) {
        self.kit_photo(kind, 0, 0, idx);
    }

    pub(super) fn kit_photo(&mut self, blade: u8, glove: u8, skin: u8, idx: usize) {
        self.start_extraction();
        let r = &mut self.raid;
        let mut bag = crate::armory::Armory::default().bag();
        (bag.blade, bag.glove, bag.skin) = (blade, glove, skin);
        r.apply_kit(bag);
        r.select_sortie_weapon(Some(2), false);
        let dt = 1. / 120.;
        for t in 0..=idx * 2 {
            r.equip_anim = (r.equip_anim + dt * 4.4).min(1.);
            r.firearm_cd = (r.firearm_cd - dt).max(0.);
            r.step_blade(
                dt,
                Input {
                    inspect: t == 136,
                    ..Default::default()
                },
            );
        }
    }
    pub(super) fn blade_photo(&mut self, idx: usize) {
        self.start_extraction();
        let r = &mut self.raid;
        let rack = std::env::args().any(|s| s == "--rack");
        r.sortie.as_mut().unwrap().kit.blade = if rack {
            (idx % crate::armory::KNIVES.len()) as u8
        } else {
            (idx % 3) as u8
        };
        r.select_sortie_weapon(Some(2), false);
        let blade = &mut r.sortie.as_mut().unwrap().blade;
        blade.flip = 0.;
        if rack {
            blade.inspect = if idx == 1 { 0.475 } else { 0.68 };
        } else if idx >= 3 {
            blade.phase = 0.36;
            blade.heavy = idx == 5;
            if idx == 4 {
                blade.phase = 0.;
                blade.flip = 0.16;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wield(kind: u8) -> Game {
        let mut game = Game::default();
        game.start_extraction();
        let r = &mut game.raid;
        r.sortie.as_mut().unwrap().kit.blade = kind;
        r.select_sortie_weapon(Some(2), false);
        r.firearm_cd = 0.;
        r.player = pt(0., -133.);
        r.player_h = ground(r.player);
        r.aim_cam_fwd = Vec3::Z;
        r.mini_frogs.clear();
        game
    }
    fn add(r: &mut Raid, x: f32, z: f32) {
        r.mini_frogs.push(MiniFrog {
            id: r.mini_frogs.len() as u32 + 1,
            student: usize::MAX,
            pos: r.player + pt(x, z),
            y: 0.,
            yaw: 0.,
            hp: 60.,
            max_hp: 60.,
            hop_phase: 0.,
            attack_cd: 1.,
            elite: false,
            hit_flash: 0.,
        });
    }
    fn light() -> Input {
        Input {
            fire: true,
            ..Default::default()
        }
    }
    #[test]
    fn contact_happens_once_at_the_swing_not_on_press() {
        let g = &mut wield(0);
        let r = &mut g.raid;
        let ammo = r.ammo;
        add(r, 0., 1.5);
        r.step_blade(0.09, light());
        assert_eq!(r.mini_frogs[0].hp, 60.);
        r.step_blade(0.09, light());
        assert_eq!(r.mini_frogs[0].hp, 6.);
        r.step_blade(0.18, light());
        assert_eq!(r.mini_frogs[0].hp, 6.);
        assert_eq!(ammo, r.ammo);
        assert_eq!(r.mini_frogs_defeated, 0);
    }
    #[test]
    fn heavy_sweep_keeps_cover_facing_and_height_rules() {
        let g = &mut wield(2);
        let r = &mut g.raid;
        let p = r.player;
        let mut scene = Scene::default();
        scene.wall(p.x, p.y + 1., 0.42, 0.12);
        r.mini_walls = Some(mini_walls::Grid::from_walls(&scene.walls));
        for (x, z) in [
            (0., 1.7),
            (-1.3, 1.),
            (1.4, 1.1),
            (0., -1.3),
            (1., 3.),
            (-1.2, 0.8),
        ] {
            add(r, x, z);
        }
        r.mini_frogs[5].y = 5.;
        let input = Input {
            ads: true,
            ..Default::default()
        };
        for _ in 0..11 {
            r.step_blade(0.09, input);
        }
        assert_eq!(r.mini_frogs_defeated, 2);
        assert_eq!(r.sortie.as_ref().unwrap().loot.len(), SUPPLIES.len() + 2);
        for id in [1, 4, 5, 6] {
            assert!(r.mini_frogs.iter().any(|f| f.id == id));
        }
    }
    #[test]
    fn absent_guns_stay_absent_and_inspection_can_be_interrupted() {
        let g = &mut wield(1);
        let r = &mut g.raid;
        r.unlocked.fill(false);
        r.ammo.fill(0);
        r.player = SUPPLIES[0];
        r.player_h = floor(r.player);
        r.collect_sortie();
        r.select_sortie_weapon(None, true);
        assert!(r.ammo.iter().all(|&n| n == 0));
        assert!(r.blade_active());
        r.step_blade(
            0.03,
            Input {
                inspect: true,
                ..Default::default()
            },
        );
        assert!(r.blade_pose().unwrap().inspect > 0.);
        r.step_blade(0.06, light());
        assert_eq!(r.blade_pose().unwrap().inspect, 0.);
        r.unlocked[WEAPONS[0].index()] = true;
        r.ammo[WEAPONS[0].index()] = 4;
        r.select_sortie_weapon(None, true);
        assert!(!r.blade_active());
    }
    #[test]
    fn butterfly_draw_then_queued_inspect_has_frame_independent_contacts() {
        for hz in [24, 30, 60, 90, 144] {
            let g = &mut wield(1);
            let r = &mut g.raid;
            let dt = 1. / hz as f32;
            let mut sounds = vec![r.take_blade_sound()];
            let mut angles = Vec::new();
            for frame in 0..hz * 4 {
                r.step_blade(
                    dt,
                    Input {
                        inspect: frame == 1,
                        ..Default::default()
                    },
                );
                let b = r.blade_pose().unwrap();
                if b.flip > 0. && frame > 0 {
                    assert_eq!(b.inspect, 1.);
                }
                if b.inspect > 0. && b.flip == 0. {
                    angles.push(b.flourish.turn);
                }
                let cue = r.take_blade_sound();
                if cue != 0 {
                    sounds.push(cue);
                }
            }
            assert_eq!(sounds, [2, 7, 6, 8, 3, 7, 6, 8, 7, 8, 9, 7, 8, 7, 6, 8, 3]);
            let travel = angles.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f32>();
            assert!((travel - 3. * std::f32::consts::TAU).abs() < 0.03);
            let rest = r.blade_pose().unwrap();
            assert_eq!((rest.flip, rest.inspect), (0., 0.));
            assert_eq!(rest.flourish.shift, Vec3::ZERO);
            assert!(r.looping_inspect());
        }
    }

    #[test]
    fn butterfly_hold_loops_but_a_weapon_switch_or_attack_cancels_the_show() {
        let g = &mut wield(1);
        let r = &mut g.raid;
        let dt = 1. / 60.;
        let mut starts = 0;
        for _ in 0..400 {
            let inspect = r.looping_inspect();
            if inspect {
                starts += 1;
            }
            r.step_blade(
                dt,
                Input {
                    inspect,
                    ..Default::default()
                },
            );
        }
        assert_eq!(starts, 3);
        r.step_blade(dt, light());
        assert_eq!(r.blade_pose().unwrap().inspect, 0.);
        r.select_sortie_weapon(Some(0), false);
        assert!(!r.looping_inspect());
        assert_eq!(r.take_blade_sound(), 0);
        let r = &mut wield(2).raid;
        assert!(r.looping_inspect());
        r.step_blade(
            0.1,
            Input {
                inspect: true,
                ..Default::default()
            },
        );
        assert!(r.blade_pose().unwrap().inspect > 0.);
    }
    #[test]
    fn butterfly_meshes_remain_finite_for_the_full_performance() {
        let g = &mut wield(1);
        let r = &mut g.raid;
        let eye = Vec3::new(0., 1.64, 0.);
        let cam = Some((eye, Vec3::NEG_Z, Vec3::X, Vec3::Y));
        for frame in 0..270 {
            r.step_blade(
                1. / 60.,
                Input {
                    inspect: frame == 68,
                    ..Default::default()
                },
            );
            let blades = vfx::build_fp_viewmodel_meshes(r, None, cam);
            let arms = vfx::build_fp_arms_meshes(r, None, cam);
            assert!(!blades.is_empty() && !arms.is_empty());
            for v in blades.iter().chain(&arms).flat_map(|m| &m.vertices) {
                assert!(v.position.is_finite() && v.normal.is_finite());
            }
            if frame > 8 {
                for v in blades.iter().flat_map(|m| &m.vertices) {
                    let p = v.position - eye;
                    assert!(p.z < -0.135, "too close at frame {frame}: {p:?}");
                }
            }
        }
    }
    #[test]
    fn ring_knives_draw_once_reverse_on_inspect_and_interrupt_on_attack() {
        use std::f32::consts::TAU;
        for kind in [7, 14] {
            for hz in [24, 60, 144] {
                let r = &mut wield(kind).raid;
                let dt = 1. / hz as f32;
                let mut cues = vec![r.take_blade_sound()];
                let mut travel = [0.; 2];
                let mut previous = [0.; 2];
                for tick in 0..hz * 4 {
                    r.step_blade(
                        dt,
                        Input {
                            inspect: tick == 1,
                            ..Default::default()
                        },
                    );
                    let b = r.blade_pose().unwrap();
                    let cue = r.take_blade_sound();
                    if cue != 0 {
                        cues.push(cue);
                    }
                    if b.flip > 0. || b.inspect > 0. {
                        let i = usize::from(b.flip <= 0.);
                        travel[i] += (previous[i] - b.flourish.turn).abs();
                        previous[i] = b.flourish.turn;
                    }
                }
                assert!((travel[0] - TAU).abs() < 0.001);
                assert!((travel[1] - 3. * TAU).abs() < 0.001);
                assert_eq!(
                    cues,
                    if kind == 7 {
                        [1, 10, 11, 10, 10, 11, 10, 11]
                    } else {
                        [1, 12, 11, 12, 11, 10, 10, 11]
                    }
                );
                assert!(r.looping_inspect());
                r.step_blade(
                    0.4,
                    Input {
                        inspect: true,
                        ..Default::default()
                    },
                );
                assert!(r.blade_pose().unwrap().flourish.release > 0.);
                r.step_blade(dt, light());
                let b = r.blade_pose().unwrap();
                assert!(b.phase > 0.);
                assert_eq!(
                    (b.flourish.turn, b.flourish.release, b.inspect),
                    (0., 0., 0.)
                );
                r.select_sortie_weapon(Some(0), false);
                assert!(!r.looping_inspect() && r.blade_pose().is_none());
            }
        }
    }
    #[test]
    fn ring_knives_stay_in_frame_during_a_full_inspection() {
        for kind in [7, 14] {
            let r = &mut wield(kind).raid;
            let cam = Some((Vec3::ZERO, Vec3::NEG_Z, Vec3::X, Vec3::Y));
            let vertical = (r.view_fov(true) * 0.5).tan();
            for frame in 0..240 {
                r.step_blade(
                    1. / 60.,
                    Input {
                        inspect: frame == 60,
                        ..Default::default()
                    },
                );
                if frame < 10 {
                    continue;
                }
                for v in vfx::build_fp_viewmodel_meshes(r, None, cam)
                    .iter()
                    .flat_map(|m| &m.vertices)
                {
                    let p = v.position;
                    let h = -vertical * p.z;
                    assert!(
                        p.z < -0.135 && p.x.abs() < h * 16. / 9. && p.y.abs() < h,
                        "kind={kind}, frame={frame}, point={p:?}"
                    );
                }
            }
        }
    }
    #[test]
    fn gloved_hands_follow_every_draw_inspect_and_strike() {
        let cam = Some((vec3(0., 1.66, -210.), Vec3::NEG_Z, Vec3::X, Vec3::Y));
        for id in 0..crate::armory::KNIVES.len() {
            let r = &mut wield(id as u8).raid;
            for tick in 0..120 {
                r.step_blade(
                    1. / 24.,
                    Input {
                        inspect: tick == 6,
                        fire: tick == 96,
                        ..Default::default()
                    },
                );
                let hands = vfx::build_fp_arms_meshes(r, None, cam);
                assert!(!hands.is_empty());
                for m in hands {
                    assert!(
                        m.vertices
                            .iter()
                            .all(|v| v.position.is_finite() && v.normal.is_finite())
                    );
                    assert!(m.indices.iter().all(|&i| usize::from(i) < m.vertices.len()));
                }
            }
        }
    }

    #[test]
    fn every_equippable_blade_has_finite_inspection_meshes() {
        for id in 0..crate::armory::KNIVES.len() {
            let g = &mut wield(id as u8);
            let r = &mut g.raid;
            r.step_blade(
                0.23,
                Input {
                    inspect: true,
                    ..Default::default()
                },
            );
            let meshes = vfx::build_fp_viewmodel_meshes(r, None, None);
            assert!(!meshes.is_empty());
            assert!(
                meshes
                    .iter()
                    .flat_map(|mesh| &mesh.vertices)
                    .all(|v| v.position.is_finite() && v.normal.is_finite())
            );
        }
    }
}
