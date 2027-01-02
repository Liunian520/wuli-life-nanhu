//! Big frog only. The performance, audio cursor, visible gas and hit volumes
//! share one clock. Individual clouds keep their launch direction as he turns.
use super::*;

pub(crate) const RATE: u32 = 24_000;
pub(crate) const DURATION: f32 = 18.088;
pub(crate) fn recording() -> &'static [u8] {
    raid_asset!("frog_song.ulaw")
}

const PHRASES: [f32; 5] = [0., 4.365, 8.72, 13.065, DURATION];
const SHOT_DT: f32 = 1. / 22.;
const LIFE: f32 = 1.36;
pub(super) const MAX_CLOUDS: usize = 32;
// Let the first song fit before the opening sonic laugh. The cooldown runs
// from the start of a performance, not the end of its four phrases.
const FIRST_CAST: f32 = INTRO + 5.;
const CAST_INTERVAL: f32 = 52.;
const CAST_RANGE: f32 = 80.;
const RANGE: f32 = CAST_RANGE + 22.;

#[derive(Default, Clone, Copy)]
pub(super) struct Pose {
    pub weight: f32,
    pub yaw: f32,
    pub lean: f32,
    pub dip: f32,
    pub kick: f32,
    pub pitch: f32,
    pub step: f32,
    pub mouth: f32,
    pub lids: f32,
    // Width, signed brow slope, tooth exposure, blend with ordinary face.
    pub expression: Vec4,
}

// Measured mouth shapes and eye changes, sampled through the four phrases
// of the supplied clip. Columns: seconds, aperture, width, brow, lids, teeth.
const FACE: &[[f32; 6]] = &[
    [0., 0., 1., 0., 0., 0.],
    [0.16, 0.55, 0.54, 0., 0., 0.],
    [0.36, 0.16, 0.71, 0., 0., 0.],
    [0.55, 0.09, 0.64, 0., 0., 0.],
    [0.80, 0.59, 1.06, 0., 0., 0.66],
    [1.12, 0.31, 1.15, 0., 0., 0.9],
    [1.45, 0., 0.84, 0., 0., 0.],
    [1.82, 0.59, 1.12, -0.5, 0., 0.66],
    [2.42, 0.41, 1.1, -0.4, 0.12, 0.85],
    [2.76, 0.49, 0.82, 0., 0., 0.],
    [3.01, 0.04, 0.94, 0.52, 0.05, 0.],
    [3.18, 0.45, 1.04, 0.85, 0.09, 0.7],
    [3.48, 0.32, 0.58, 1., 0.06, 0.],
    [3.83, 0.14, 1.09, 1., 0.12, 1.],
    [4.13, 0.42, 0.61, 0.98, 0.07, 0.],
    [4.43, 0.33, 1.07, 1., 0.14, 0.76],
    [4.82, 0.52, 0.60, 1., 0.22, 0.],
    [5.12, 0.02, 0.91, 0.92, 0.27, 0.],
    [5.49, 0.72, 0.93, 0.71, 0.31, 0.23],
    [5.82, 0.35, 1.09, -0.92, 0.43, 0.97],
    [6.18, 0.26, 1.04, -1., 0.34, 1.],
    [6.51, 0.16, 0.97, -0.6, 0.27, 0.],
    [6.78, 0.59, 0.76, -0.2, 0., 0.],
    [7.12, 0.4, 1.01, 0.62, 0., 0.55],
    [7.31, 0.1, 0.68, 1., 0., 0.],
    [7.64, 0.46, 0.55, 1., 0., 0.],
    [7.86, 0.19, 1., 1., 0.06, 0.98],
    [8.18, 0.12, 0.4, 1., 0.1, 0.],
    [8.51, 0.14, 1.06, 1., 0.1, 1.],
    [8.82, 0.67, 0.6, 1., 0., 0.],
    [9.12, 0.05, 0.92, 1., 0.2, 0.],
    [9.32, 0.75, 1., 0.21, 0.29, 0.23],
    [9.79, 0.4, 1.1, -1., 0.22, 0.72],
    [10.29, 0.19, 1.1, -1., 0.35, 0.86],
    [10.66, 0.63, 0.71, -0.12, 0., 0.],
    [11.16, 0.78, 1.02, 0., 0., 0.1],
    [11.5, 0.27, 0.76, 0.85, 0.96, 0.55],
    [11.89, 0.19, 1.13, 1., 1., 1.],
    [12.32, 0.22, 1.23, 0.91, 1., 1.],
    [12.58, 0.59, 1.17, 0.79, 0.92, 0.74],
    [12.83, 0.67, 0.61, 0.86, 1., 0.],
    [13.15, 0.03, 0.84, 0.81, 1., 0.],
    [13.52, 0.51, 1.01, 0.48, 0.95, 0.55],
    [13.84, 0.34, 0.89, -0.93, 0.4, 0.],
    [14.15, 0.2, 1.02, -1., 0.44, 0.21],
    [14.48, 0.24, 1., -0.87, 0.28, 0.89],
    [15.03, 0.04, 0.76, -1., 0.48, 0.],
    [15.43, 0.31, 1.11, -1., 0.46, 0.97],
    [15.85, 0.72, 0.65, -0.96, 0.38, 0.],
    [16.13, 0.19, 1.14, -0.75, 0.37, 1.],
    [16.51, 0.73, 1.1, 0., 0., 0.32],
    [16.89, 0.22, 1.2, -0.15, 0., 1.],
    [17.63, 0.36, 1.1, -0.74, 0., 0.75],
    [18.088, 0., 1., 0., 0., 0.],
];

fn phase(t: f32) -> (usize, f32) {
    let i = PHRASES
        .partition_point(|&p| p <= t)
        .saturating_sub(1)
        .min(3);
    (
        i,
        4.31 * unit((t - PHRASES[i]) / (PHRASES[i + 1] - PHRASES[i])),
    )
}
pub(crate) fn pulse(t: f32) -> f32 {
    let (_, u) = phase(t);
    // The GIF breaks off into a loose ball and reconnects in short jets.
    let mut power = 0.0_f32;
    for (a, b) in [
        (0.68, 1.10),
        (1.18, 1.96),
        (2.04, 2.38),
        (2.47, 3.06),
        (3.16, 3.61),
    ] {
        power = power.max(ease((u - a) / 0.08) * ease((b - u) / 0.085));
    }
    power
}

impl Pose {
    fn at(t: f32) -> Self {
        let (i, u) = phase(t);
        let index = FACE
            .partition_point(|key| key[0] < t)
            .clamp(1, FACE.len() - 1);
        let (a, b) = (FACE[index - 1], FACE[index]);
        let f = ease((t - a[0]) / (b[0] - a[0]));
        let value = |j: usize| a[j] + (b[j] - a[j]) * f;
        let weight = ease(t / 0.59) * ease((DURATION - t) / 0.65);
        let kick = pulse(t);
        let wind = ease((u - 0.12) / 0.66);
        let release = ease((u - 3.54) / 0.63);
        let sweep = ease((u - 0.66) / 1.97);
        let sign = if i.is_multiple_of(2) { 1. } else { -1. };
        let yaw = sign * (wind * (PI - 0.98) + 1.96 * sweep + (PI - 0.98) * release);
        let lift = ease((u - 0.9) / 0.36) * ease((2.67 - u) / 0.49);
        // Tip the chin up on the sustained vowels, then settle back on the beat.
        let high = |peak: f32| ease(1. - (t - peak).abs() / 0.66);
        let chin = 0.27 * high(4.03) + 0.23 * high(8.21) + 0.32 * high(12.74);
        Self {
            weight,
            yaw,
            kick,
            lean: weight * (0.111 * sign * (1. - 2. * sweep) + 0.038 * (t * 9.).sin()),
            dip: weight * (1.20 + 1.38 * lift + 0.48 * kick + 0.23 * (t * 12.).sin()),
            pitch: weight * (0.09 + 0.17 * kick - 0.20 * lift - chin + 0.065 * (t * 6.1).sin()),
            step: (wind * (1. - wind) + release * (1. - release)) * 3.6,
            mouth: value(1),
            lids: value(4),
            expression: vec4(value(2), value(3), value(5), weight),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Cloud {
    origin: Vec3,
    velocity: Vec3,
    pub pos: Vec3,
    pub radius: f32,
    pub age: f32,
    pub seed: f32,
}
impl Cloud {
    pub fn progress(self) -> f32 {
        unit(self.age / LIFE)
    }
    fn advance(&mut self, dt: f32) {
        self.age += dt;
        let u = self.progress();
        let t = self.age * (1. - 0.24 * u);
        self.radius = 0.96 + 1.24 * ease(u * 7.) + 2.07 * ease(u * 1.91) + 0.79 * u;
        self.pos = self.origin + self.velocity * t;
        self.pos.y = (self.origin.y - 10.8 * ease(u * 3.1))
            .max(ground(self.pos.xz()) + self.radius * 0.61)
            + 2.0 * u * u;
    }
}

#[derive(Default)]
pub(super) struct Chorus {
    pub elapsed: Option<f32>,
    next_cast: f32,
    shot: usize,
    hit_cd: f32,
    pub clouds: Vec<Cloud>,
}
impl Chorus {
    pub(super) fn stop(&mut self) {
        self.elapsed = None;
        self.clouds.clear();
    }
}

impl Raid {
    pub(super) fn singing(&self) -> bool {
        self.song.elapsed.is_some() && !self.finished() && !self.extracting()
    }
    pub(super) fn song_pose(&self) -> Pose {
        if self.singing() {
            Pose::at(self.song.elapsed.unwrap())
        } else {
            Pose::default()
        }
    }
    pub(crate) fn nearby_song(&self) -> Option<(f32, f32)> {
        if !self.singing() || self.career.freeze > 0. {
            return None;
        }
        let d = self.frog_pos.distance(self.player);
        let t = self.song.elapsed?;
        let level = ease((RANGE - d) / (RANGE - 21.))
            * ease(t / 0.09)
            * ease((DURATION - t) / 0.18)
            * if self.in_cover { 0.42 } else { 1. };
        (level > 0.001).then_some((t, level))
    }
    // Fixed-time developer capture uses the gameplay pose and cloud simulation.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn song_camera(&mut self, t: f32) -> Camera3D {
        if self.song.elapsed.is_none_or(|at| at > t) {
            self.setup_model_showcase(false, false);
            self.player = CENTER + Vec2::Y * 62.;
            self.start_song();
        }
        while let Some(at) = self.song.elapsed
            && at < t - 0.00001
        {
            let dt = (t - at).min(1. / 60.);
            self.time += dt;
            self.step_song(dt, &[], true);
        }
        let rig = self.frog_rig();
        let (i, u) = phase(t);
        let (position, target, fovy) =
            if !(0.48..=3.87).contains(&u) || (i == 2 && (2.5..=3.52).contains(&u)) {
                let p = rig.upper_point(vec3(0., 22.9, 2.));
                (
                    p + rig.yaw_quat() * vec3(0.12 * (t * 1.6).sin(), -0.066, 1.) * 14.,
                    p,
                    0.77,
                )
            } else {
                let side = if i.is_multiple_of(2) { 1. } else { -1. };
                let offset = if i == 1 {
                    vec3(-34., 15., 35.)
                } else {
                    vec3(side * 39., 14., 25.)
                };
                (
                    xyz(CENTER, 0.) + offset,
                    xyz(CENTER, 13.8) + Vec3::Z * 8.,
                    0.98,
                )
            };
        Camera3D {
            position,
            target,
            up: Vec3::Y,
            z_near: 0.18,
            z_far: 1200.,
            fovy,
            ..Default::default()
        }
    }

    fn start_song(&mut self) {
        self.song.elapsed = Some(0.);
        self.song.next_cast = self.time + CAST_INTERVAL;
        self.song.shot = 0;
        self.song.hit_cd = 0.;
        self.song.clouds.clear();
        self.frog_walk_weight = 0.;
        self.laugh_timer = 0.;
        self.laugh_audio = 0.;
        self.tell("奶蛙放屁！避开黄绿色气团");
    }

    pub(super) fn step_song(&mut self, dt: f32, walls: &[Block], can_move: bool) {
        if self.finished()
            || self.extracting()
            || self.mobility != BossMobility::None
            || self.sonic_laugh_timer > 0.
            || self.stagger_timer > 0.
        {
            self.song.stop();
            return;
        }
        if self.song.elapsed.is_none()
            && can_move
            && !self.interrupted
            && self.time >= self.song.next_cast.max(FIRST_CAST)
            // Smash and beam telegraphs start at 0.65. Never replace a warned attack.
            && self.cycle < 0.65
            && self.laugh_timer <= 0.
            && self.frog_pos.distance_squared(self.player) <= CAST_RANGE * CAST_RANGE
        {
            self.start_song();
        }
        let Some(t) = self.song.elapsed else { return };
        if !can_move {
            return;
        }
        let now = (t + dt).min(DURATION);
        if now >= DURATION {
            self.song.stop();
            self.sonic_laugh_cd = self.sonic_laugh_cd.max(3.);
            return;
        }
        let look = self.player - self.frog_pos;
        if look.length_squared() > 0.1 {
            let delta = (-look.x).atan2(look.y) - self.facing;
            self.facing += delta.sin().atan2(delta.cos()).clamp(-dt * 2.8, dt * 2.8);
        }
        self.song.hit_cd = (self.song.hit_cd - dt).max(0.);
        // Sample on the performance clock, not the display frame rate.
        while self.song.shot as f32 * SHOT_DT <= now {
            let at = self.song.shot as f32 * SHOT_DT;
            self.song.shot += 1;
            if pulse(at) < 0.16 || self.song.clouds.len() >= MAX_CLOUDS {
                continue;
            }
            self.song.elapsed = Some(at);
            let rig = self.frog_rig();
            let origin = rig.upper_point(vec3(0., 9.22, -4.32));
            let seed = self.song.shot as f32 * 2.39996;
            let v = rig.yaw_quat() * vec3(seed.sin() * 2.1, 0., -42. - seed.cos() * 3.);
            self.song.clouds.push(Cloud {
                origin,
                velocity: v,
                pos: origin,
                radius: 0.68,
                age: t - at,
                seed,
            });
        }
        self.song.elapsed = Some(now);
        let mut hit = None;
        let player = xyz(self.player, self.player_h + 1.);
        let center = self.frog_pos;
        let footing = &self.footing;
        self.song.clouds.retain_mut(|cloud| {
            let old = cloud.pos;
            cloud.advance(dt);
            if cloud.age >= LIFE || !footing.visible(old.xz(), cloud.pos.xz()) {
                return false;
            }
            if hit.is_none() && cloud.pos.distance_squared(player) < (cloud.radius + 0.6).powi(2) {
                hit = Some(cloud.velocity.xz().normalize_or_zero());
            }
            true
        });
        if self.song.hit_cd <= 0.
            && let Some(dir) = hit
            && !has_building_cover(center, self.player, walls, &self.buildings)
        {
            self.song.hit_cd = 1.15;
            let launch = self.can_be_launched();
            self.hurt_typed(
                if self.enraged() { 15. } else { 12. },
                DamageType::Magic,
                "奶蛙放屁",
            );
            if launch {
                self.pending_shock = Some(PlayerShock {
                    knockback: dir * 8.,
                    up_vel: 1.55,
                    shake: 0.46,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cast() -> Raid {
        let mut r = Raid {
            time: INTRO + 16.,
            player: CENTER + pt(0., 22.),
            player_h: ground(CENTER + pt(0., 22.)),
            ..Default::default()
        };
        r.start_song();
        r
    }

    #[test]
    fn ordinary_raid_schedules_the_attack_and_respects_cooldown() {
        let mut r = Raid {
            briefing_open: false,
            ..Default::default()
        };
        for _ in 0..(60 * 46) {
            r.life = 100.;
            r.player = r.frog_pos + pt(0., 24.);
            r.step(1. / 60., Input::default());
            if r.singing() {
                break;
            }
        }
        assert!(r.singing() && (FIRST_CAST..17.).contains(&r.time));
        let started = r.time;
        let cycle = r.cycle;
        r.hitstop = 0.05;
        let before = r.song.elapsed.unwrap();
        r.step(0.02, Input::default());
        assert!((r.song.elapsed.unwrap() - before - 0.02).abs() < 0.001);
        assert_eq!(r.cycle, cycle);
        r.start_sonic_laugh();
        assert!(!r.singing() && r.nearby_song().is_none());
        r.sonic_laugh_timer = 0.;
        r.time = started + 51.99;
        r.step_song(0.1, &[], true);
        assert!(!r.singing());
        r.time = started + 52.;
        r.step_song(0.1, &[], true);
        assert!(r.singing());
    }

    #[test]
    fn opening_song_reaches_players_before_the_first_sonic_laugh() {
        for fps in [15, 30, 60, 144] {
            let mut r = Raid {
                briefing_open: false,
                ..Default::default()
            };
            for _ in 0..(fps * 12) {
                r.player = r.frog_pos + pt(0., 36.);
                r.step(1. / fps as f32, Input::default());
                if r.singing() {
                    break;
                }
            }
            println!("first song at {fps} fps: {:.3}s", r.time);
            assert!(r.singing() && (8.0..12.0).contains(&r.time), "{fps}");
        }
    }

    #[test]
    fn song_waits_for_a_safe_opening_and_is_audible_at_the_new_boundary() {
        let mut r = Raid {
            time: 7.99,
            player: CENTER + pt(0., 80.),
            cycle: 0.6,
            ..Default::default()
        };
        r.step_song(0.01, &[], true);
        assert!(!r.singing());
        r.time = 8.;
        r.player.y += 0.1;
        r.step_song(0.1, &[], true);
        assert!(!r.singing());
        r.player = CENTER + pt(0., 80.);
        r.cycle = 0.65;
        r.step_song(0.1, &[], true);
        assert!(!r.singing());
        r.cycle = 0.6;
        r.step_song(0.1, &[], false);
        assert!(!r.singing());
        r.step_song(0.1, &[], true);
        assert!(r.singing() && r.nearby_song().unwrap().1 > 0.15);
    }

    #[test]
    fn expanding_plume_connects_once_per_sweep_across_frame_rates() {
        for fps in [15, 30, 60, 144] {
            let mut r = cast();
            let mut hits = 0;
            for _ in 0..(fps * 19) {
                let dt = 1. / fps as f32;
                r.time += dt;
                r.step_song(dt, &[], true);
                if r.pending_shock.take().is_some() {
                    hits += 1;
                }
                assert!(r.song.clouds.len() <= MAX_CLOUDS);
            }
            assert_eq!(hits, 4, "{fps} fps");
            assert!(r.life > 0. && r.life < Raid::default().life);
            assert!(!r.singing() && r.song.clouds.is_empty() && r.nearby_song().is_none());
        }
    }

    #[test]
    fn dodge_block_counter_cover_and_altitude_prevent_damage_and_launch() {
        let wall = Block {
            p: CENTER + pt(0., 12.),
            r: pt(50., 1.),
        };
        for defense in 0..5 {
            let mut r = cast();
            match defense {
                0 => r.player_dodging = true,
                1 => r.active[0] = 1.,
                2 => r.career.counter = 1.,
                3 => r.footing = footing::Footing::new(&[wall]),
                _ => r.player_h += 24.,
            }
            let initial = (r.life, r.armor);
            for _ in 0..240 {
                r.time += 1. / 60.;
                r.step_song(1. / 60., &[], true);
            }
            assert_eq!((r.life, r.armor), initial, "defense {defense}");
            assert!(r.pending_shock.is_none());
        }
    }

    #[test]
    fn sound_and_expression_follow_the_same_clock_during_freeze_and_reentry() {
        let mut r = cast();
        for _ in 0..72 {
            r.step_song(1. / 60., &[], true);
        }
        let (time, near) = r.nearby_song().unwrap();
        let center = r.song.clouds[0].pos;
        let rig = r.frog_rig();
        assert!(rig.song.kick > 0. && rig.song.expression.z > 0.5);
        r.career.freeze = 1.;
        r.step_song(0.1, &[], false);
        assert!(r.nearby_song().is_none());
        assert_eq!(r.song.clouds[0].pos, center);
        r.career.freeze = 0.;
        r.player = CENTER + pt(0., RANGE + 1.);
        assert!(r.nearby_song().is_none());
        r.player = CENTER + pt(0., 45.);
        let (resumed, far) = r.nearby_song().unwrap();
        assert_eq!(time, resumed);
        assert!(far < near && far > 0.);
        r.in_cover = true;
        assert!(r.nearby_song().unwrap().1 < far);
        assert!(Pose::at(11.94).lids > 0.95);
        r.outcome = Result::Won;
        r.step_song(0.02, &[], true);
        assert!(r.nearby_song().is_none() && r.song.clouds.is_empty());
    }
}
