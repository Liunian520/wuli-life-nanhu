//! Fictional faculty walking between landmarks. Keep routes in the common
//! pedestrian pool so collision, avoidance and rendering use the same sample.
use super::*;

struct Lane {
    name: &'static str,
    greeting: &'static str,
    start: Vec2,
    end: Vec2,
}
const fn lane(name: &'static str, greeting: &'static str, x: f32, z: f32, u: f32, v: f32) -> Lane {
    Lane {
        name,
        greeting,
        start: Vec2::new(x, z),
        end: Vec2::new(u, v),
    }
}
const LANES: [Lane; 6] = [
    lane(
        "讲解师",
        "同学好，欢迎来到南湖校区！",
        -10.4,
        -113.,
        -10.4,
        -115.5,
    ),
    lane("林老师", "早八别迟到呀。", -8., -151., 8., -151.),
    lane("周老师", "上课记得带上实验报告。", -7., -254., 7., -254.),
    lane("徐老师", "下课来找我答疑吧。", 15., -239., 15., -227.),
    lane("张老师", "自习记得带校园卡。", -1.4, 68., -1.4, 79.),
    lane("吴老师", "图书馆里记得调成静音。", -12., 70., -5., 70.),
];
pub(super) const TOTAL: usize = LANES.len();

pub(super) fn sample(id: usize, time: f32) -> Student {
    let route = &LANES[id];
    let delta = route.end - route.start;
    let speed = 1.1 + id as f32 * 0.044;
    let duration = delta.length() / speed;
    // Pause to greet passers-by, turn, then accelerate over half a second.
    let pause = if id == 0 { 10. } else { 4. + (id % 3) as f32 };
    let ramp = 0.5;
    let leg = pause + duration + ramp;
    let local = (time + id as f32 * 3.1).rem_euclid(2. * leg);
    let reverse = local >= leg;
    let t = local % leg;
    let turn = ((t - pause + 0.85) / 0.85).clamp(0., 1.);
    let move_t = (t - pause).clamp(0., duration + ramp);
    let during = move_t.min(duration + ramp - move_t);
    let stride = (during / ramp).min(1.);
    let traveled = if move_t < ramp {
        move_t * move_t / (2. * ramp)
    } else if move_t > duration {
        duration - during * during / (2. * ramp)
    } else {
        move_t - 0.5 * ramp
    };
    let progress = traveled / duration;
    let look = models::Walker::Teacher(id);
    let (phase, step) = look.steps(traveled * speed, speed);
    Student {
        p: route.start + delta * if reverse { 1. - progress } else { progress },
        face: delta.x.atan2(-delta.y)
            + PI * (if reverse { 1. } else { 0. } + 1. - turn * turn * (3. - 2. * turn)),
        look,
        phase,
        stride: stride * step,
        reaction: 0.,
        away: Vec2::ZERO,
    }
}

impl Game {
    pub(crate) fn can_ask_lecturer(&self, scene: &Scene) -> bool {
        if !self.can_travel()
            || self.bird
            || self.bike
            || self.driving
            || self.trial
            || self.mode == PlayMode::Invasion
            || self.running()
            || self.challenge.is_some()
            || self.wildlife.watching
            || self.journal.active.is_some()
            || self.deliveries.tracking.is_some()
            || self.crowd.people[FACULTY_START].is_some()
        {
            return false;
        }
        let target = sample(0, self.time).p;
        target.distance_squared(self.p) <= 9.0 * 9.0
            && clear_segment(&scene.walls, self.p, target, 0.02)
    }

    pub(crate) fn teacher_labels(&self, font: &Font, cam: &Camera3D, scene: &Scene) {
        #[cfg(pro_edition)]
        if crate::pro_hook::ui::aiming(self) {
            return;
        }
        if self.bird
            || self.wildlife.watching
            || self.pursuit.is_some()
            || self.event_active()
            || self.challenge.is_some()
            || self.trial
            || self.running()
        {
            return;
        }
        let matrix = cam.matrix();
        let eye = cam.position.xz();
        for (id, route) in LANES.iter().enumerate() {
            let i = FACULTY_START + id;
            if self.crowd.people[i].is_some() {
                continue;
            }
            let who = sample(id, self.time);
            let distance = who.p.distance(self.p);
            if distance > 11. || eye.distance_squared(who.p) < 0.4 {
                continue;
            }
            let ground = floor(who.p);
            let head = xyz(who.p, ground + who.look.height() * 1.88 + 0.14);
            let clip = matrix * head.extend(1.);
            if clip.w <= 0.
                || !clear_segment(&scene.walls, eye, who.p, 0.02)
                || self
                    .motion
                    .solids
                    .iter()
                    .any(|s| s.between(eye, who.p, ground))
            {
                continue;
            }
            let x = (0.5 + 0.5 * clip.x / clip.w) * screen_width();
            let y = (0.5 - 0.5 * clip.y / clip.w) * screen_height();
            let hello = distance < 3.8
                && !self.driving
                && !self.bike
                && (self.p - who.p).dot(dir(who.face)) > 0.;
            let text = if hello && id != 0 {
                route.greeting
            } else {
                route.name
            };
            let width = text_width(font, text, 16) + 24.;
            if x < width * 0.5
                || x > screen_width() - width * 0.5
                || y < 32.
                || y > screen_height() - 90.
            {
                continue;
            }
            let left = x - 0.5 * width;
            #[cfg(pro_edition)]
            if crate::pro_hook::ui::behind_freeplay_hud(
                self,
                scene,
                Rect::new(left, y - 28., width, 31.),
            ) {
                continue;
            }
            let bg = Color::new(0.025, 0.125, 0.19, 0.88);
            overlay::rounded(Rect::new(left, y - 28., width, 27.), 10., bg);
            if id == 0 {
                draw_circle(x, y + 3., 3., c(overlay::MINT));
            }
            label(
                font,
                text,
                x,
                y - 9.,
                16,
                if hello { WHITE } else { c(0xffdf99) },
                true,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lecturer_is_available_at_spawn_without_intercepting_other_actions() {
        let s = world();
        let mut g = Game::default();
        for t in [0., 5., 10., 18., 60.] {
            g.time = t;
            assert!(g.can_ask_lecturer(&s));
        }
        g.bike = true;
        assert!(!g.can_ask_lecturer(&s));
        g.bike = false;
        g.trial = true;
        assert!(!g.can_ask_lecturer(&s));
        g.trial = false;
        g.p = stop(0);
        assert!(!g.can_ask_lecturer(&s));
    }
    #[test]
    fn staff_stay_on_walkable_ground_and_turn_without_teleporting() {
        let world = world();
        let space = ContactSpace {
            walls: &world.walls,
            solids: world.solids.as_deref().unwrap_or_default(),
            feet: 0.,
        };
        for i in 0..TOTAL {
            let mut last = sample(i, 0.);
            let mut walking = false;
            let mut waiting = false;
            for step in 1..=600 {
                let who = student(FACULTY_START + i, step as f32 * 0.1);
                assert!(
                    who.p.distance(last.p) <= 0.14 && dir(who.face).dot(dir(last.face)) > 0.84,
                    "{i} {step}"
                );
                if step <= 400 && step % 3 == 0 {
                    assert!(
                        clear(&world.walls, who.p, 0.31) && !space.obstructed(who.p),
                        "lane {i} at {:?}",
                        who.p
                    );
                }
                walking |= who.stride > 0.5;
                waiting |= who.stride == 0.;
                last = who;
            }
            assert!(walking && waiting);
        }
        assert!(sample(0, 0.).p.distance(START) < 8.);
        for destination in [1, 2, 3] {
            assert!(
                LANES
                    .iter()
                    .any(|r| r.start.distance(stop(destination)) < 12.)
            );
        }
    }
}
