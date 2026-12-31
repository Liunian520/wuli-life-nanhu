//! Optional precision ride. Keep ordinary exploration, check-ins and pursuit live.
use super::*;

const LIMIT: f32 = 12.;
const STOP: f32 = 4.4;
const FAST: f32 = 5.;
const SKIP: f32 = 12.;

// Include reaction time and front-wheel lead before the scoring line.
// The bike brakes at least this hard on dry pavement (street::ride).
fn brake_now(speed: f32, distance: f32, target: f32) -> bool {
    speed > target
        && distance <= 0.59 + 0.65 * speed + (speed * speed - target * target) / (2. * 7.4)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Result {
    Smooth,
    Fast,
    Skipped,
}

struct Band {
    id: usize,
    left: f32,
    result: Option<Result>,
}

pub(crate) struct Challenge {
    dorm: usize,
    dest: usize,
    bands: Vec<Band>,
    next: usize,
    elapsed: f32,
    stopped: f32,
    outside: bool,
}

impl Challenge {
    pub(crate) fn destination(&self) -> usize {
        self.dest
    }

    fn new(dorm: usize, dest: usize, path: &[Vec2]) -> Self {
        let length: f32 = path.windows(2).map(|v| v[0].distance(v[1])).sum();
        let bands = crossings(path[0], path)
            .into_iter()
            .map(|(id, d)| Band {
                id,
                left: length - d,
                result: None,
            })
            .collect();
        Self {
            dorm,
            dest,
            bands,
            next: 0,
            elapsed: 0.,
            stopped: 0.,
            outside: false,
        }
    }

    fn smooth(&self) -> usize {
        self.bands
            .iter()
            .filter(|b| b.result == Some(Result::Smooth))
            .count()
    }

    fn penalty(&self) -> f32 {
        self.bands
            .iter()
            .map(|b| match b.result {
                Some(Result::Fast) => FAST,
                Some(Result::Skipped) => SKIP,
                _ => 0.,
            })
            .sum()
    }

    // A crest counts at the bike centre, once per itinerary entry. Use swept
    // motion rather than sampling ground height, which misses fast crossings.
    fn step(&mut self, old: Vec2, p: Vec2, left: f32, dt: f32) -> Option<String> {
        let distance = p.distance(old);
        if self.elapsed > 0. || distance > 0. {
            self.elapsed += dt;
        }
        let mut feedback = None;
        while let Some(band) = self.bands.get_mut(self.next) {
            let h = street::HUMPS[band.id];
            let delta = left - band.left;
            let result = if delta.abs() < 10. && crossing(old, p, h).is_some() {
                let speed = distance * 3.6 / dt;
                if speed <= LIMIT + 0.005 {
                    feedback = Some(format!("平稳通过   /   {speed:.1} km/h"));
                    Result::Smooth
                } else {
                    feedback = Some(format!("过带偏快   /   {speed:.1} km/h   +{FAST} 秒"));
                    Result::Fast
                }
            } else if delta < -8. || left < STOP {
                feedback = Some(format!("漏过减速带   /   +{SKIP} 秒"));
                Result::Skipped
            } else {
                break;
            };
            band.result = Some(result);
            self.next += 1;
        }
        if p.distance(stop(self.dest)) <= STOP && distance <= 0.25 * dt && left <= STOP {
            self.stopped += dt;
        } else {
            self.stopped = 0.;
        }
        feedback
    }

    pub(crate) fn map(&self, mid: Vec2, k: f32) {
        for (i, band) in self.bands.iter().enumerate() {
            let p = mid + street::HUMPS[band.id].p * k;
            let color = match band.result {
                Some(Result::Smooth) => 0x16845f,
                Some(_) => 0xc14625,
                None if i == self.next => 0xffbb36,
                None => 0xb53a59,
            };
            if i == self.next {
                draw_circle_lines(p.x, p.y, 9., 2., c(INK));
            }
            draw_circle_lines(p.x, p.y, 5.5, 2.5, c(color));
        }
    }

    pub(crate) fn hud(&self, g: &Game, ui: &overlay::Hud, x: f32) {
        let left = g.path_length();
        let gold = c(0xffca56);
        let mint = c(0x65e3b2);
        let k = ui.layout.k;
        let font = ui.font;
        let text = |line: &str, x: f32, y: f32, size: u16, w: f32, color| {
            label(
                font,
                line,
                x * k,
                y * k,
                fitted_size(font, line, (size as f32 * k).round() as u16, w * k),
                color,
                false,
            );
        };
        let title = format!("{}   ·   {left:.0} 米", STOPS[self.dest].0);
        text(&title, x, 52., 18, 190., WHITE);
        let turn = next_turn(&g.path, g.p);
        let turn_hint = if self.outside {
            "偏离路线，请返回".to_owned()
        } else if left < 14. {
            if self.stopped > 0. {
                "停车中".into()
            } else {
                "在金圈内刹停".into()
            }
        } else if let Some((d, side)) = turn {
            format!("{d:.0} 米后{side}")
        } else {
            "直行到终点".into()
        };
        text(&turn_hint, x, 91., 17, 160., gold);
        if let Some(next) = g.path.get(1) {
            direction_arrow(*next - g.p, g.yaw, pt(x + 185., 85.) * k, gold);
        }

        ui.surface(22., 118., 226., 122.);
        text(
            &format!("{:.1} 秒", self.elapsed),
            41.,
            139.,
            19,
            102.,
            WHITE,
        );
        let penalty = self.penalty();
        text(
            &format!("+{penalty:.0} 秒"),
            155.,
            139.,
            16,
            68.,
            if penalty == 0. { mint } else { gold },
        );
        let n = self.bands.len();
        let width = 181. / n as f32;
        for (i, band) in self.bands.iter().enumerate() {
            let color = match band.result {
                Some(Result::Smooth) => mint,
                Some(Result::Fast) => c(0xff9565),
                Some(Result::Skipped) => c(0xf05c57),
                None if i == self.next => gold,
                None => c(0x47657a),
            };
            ui.tile(41. + width * i as f32, 150., width - 3., 5., 2., color);
        }
        let cue = if let Some(b) = self.bands.get(self.next) {
            let d = (left - b.left).max(0.);
            // Give riders advance notice when several crests follow in
            // quick succession, without merging their scoring windows.
            let close = self.bands[self.next..]
                .windows(2)
                .take_while(|w| w[0].left - w[1].left < 5.)
                .count()
                + 1;
            if close > 1 && d < 25. {
                format!("{d:.0} 米后连续 {close} 条")
            } else {
                format!("第 {} / {} 条   ·   {d:.0} 米", self.next + 1, n)
            }
        } else {
            format!("平稳通过   {} / {n}", self.smooth())
        };
        text(&cue, 41., 179., 16, 180., WHITE);
        let speed = g.velocity.length();
        let (cue, tint) = if let Some(b) = self.bands.get(self.next) {
            if brake_now(speed, left - b.left, LIMIT / 3.6) {
                ("空格刹车   ·   降至 12 km/h", c(0xffab64))
            } else {
                ("J 低速过带   ≤ 12 km/h", mint)
            }
        } else if brake_now(speed, left, 0.) {
            ("空格刹车   ·   停在金圈内", gold)
        } else {
            ("空格刹停   ·   保持 1 秒", mint)
        };
        text(cue, 41., 201., 14, 180., tint);
        let key = if self.dest == 1 { "F3" } else { "F4" };
        text(
            &format!("{key} 结束   ·   M 地图"),
            41.,
            224.,
            14,
            180.,
            c(0xc5dde6),
        );
    }
}

// Angles are measured in campus X/Z coordinates, with +Z pointing south.
fn next_turn(path: &[Vec2], p: Vec2) -> Option<(f32, &'static str)> {
    let mut distance = 0.;
    for (i, segment) in path.windows(3).enumerate() {
        let [a, b, c] = [segment[0], segment[1], segment[2]];
        distance += b.distance(if i == 0 { p } else { a });
        let (u, v) = ((b - a).normalize_or_zero(), (c - b).normalize_or_zero());
        if u.dot(v) < 0.75 {
            return Some((
                distance,
                if u.perp_dot(v) > 0. {
                    "右转"
                } else {
                    "左转"
                },
            ));
        }
    }
    None
}

impl Game {
    pub(crate) fn ride_shortcut(&mut self, w: &[Block]) -> bool {
        if self.mode == PlayMode::Invasion {
            return false;
        }
        let dest = if is_key_pressed(KeyCode::F3) {
            1
        } else if is_key_pressed(KeyCode::F4) {
            3
        } else {
            return false;
        };
        self.start_ride(w, dest);
        true
    }

    pub(crate) fn start_ride(&mut self, w: &[Block], dest: usize) {
        if !self.can_travel() || self.trial || self.running() {
            self.say("请在自由漫游时开始平稳通学".into());
            return;
        }
        if self.challenge.as_ref().is_some_and(|r| r.dest == dest) {
            self.end_ride();
            self.say("已结束通学挑战".into());
            return;
        }
        let dorm = self
            .challenge
            .as_ref()
            .map(|r| r.dorm)
            .or_else(|| origin(self.p))
            .unwrap_or(27);
        self.select_stop(dest);
        self.reset_motion();
        self.bird = false;
        self.wildlife.watching = false;
        self.bike = true;
        self.scooter = false;
        self.driving = false;
        self.suspension = Default::default();
        self.p = if dorm == 0 {
            pt(-395., 101.)
        } else {
            PLACES[dorm].approach()
        };
        self.h = traversal::vehicle_ground(self.p);
        self.path = ride(w, self.p, dorm, dest);
        self.commuting = true;
        self.car_path = false;
        let heading = self.path[1] - self.p;
        self.face = heading.x.atan2(-heading.y);
        self.yaw = self.face;
        self.pitch = 0.15;
        self.zoom = 4.9;
        self.challenge = Some(Challenge::new(dorm, dest, &self.path));
        self.say(format!(
            "{} 到 {}   /   起步计时",
            PLACES[dorm].name, STOPS[dest].0
        ));
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn preview_ride(&mut self, w: &[Block]) {
        let path = self.path.clone();
        for &point in path.iter().skip(1) {
            let target = if point == pt(82., 94.) {
                pt(82., 124.)
            } else {
                point
            };
            let a = self.p;
            let steps = (a.distance(target) * 4.).ceil() as usize;
            for i in 1..=steps {
                let old = self.p;
                self.p = a.lerp(target, i as f32 / steps as f32);
                let speed = if street::ground(self.p) > 0. || street::ground(old) > 0. {
                    2.4
                } else {
                    8.
                };
                self.score_ride(old, old.distance(self.p) / speed);
                self.navigate(w);
            }
            if target != point {
                break;
            }
        }
        self.p.x += 2.3;
        self.h = traversal::vehicle_ground(self.p);
        self.face = 0.;
        self.yaw = 0.;
        self.velocity = -Vec2::Y * 8.;
        self.ttl = 0.;
    }

    pub(crate) fn end_ride(&mut self) {
        if self.challenge.take().is_some() {
            self.path.clear();
            self.commuting = false;
        }
    }

    pub(crate) fn ride_navigation(&mut self) -> bool {
        if self.challenge.is_none() {
            return false;
        }
        if self.pursuit.is_some()
            || self.event_active()
            || self.vehicle_action_active()
            || !self.bike
            || self.scooter
            || self.path.len() < 2
            || self.wildlife.watching
        {
            self.end_ride();
            return false;
        }
        let outside = !advance(&mut self.path, self.p);
        if outside && deviation(&self.path, self.p) > 18. {
            self.end_ride();
            self.say("偏离路线过远，通学挑战结束".into());
            return false;
        }
        self.challenge.as_mut().unwrap().outside = outside;
        true
    }

    pub(crate) fn score_ride(&mut self, old: Vec2, dt: f32) {
        if self.challenge.is_none() || dt <= 0. || self.pursuit.is_some() || self.event_active() {
            return;
        }
        let remaining = self.path_length();
        let r = self.challenge.as_mut().unwrap();
        let feedback = r.step(old, self.p, remaining, dt);
        if r.stopped >= 1. {
            let score = r.elapsed + r.penalty();
            let best = self
                .ride_bests
                .entry((r.dorm, r.dest))
                .or_insert(f32::INFINITY);
            let record = score < *best;
            *best = best.min(score);
            let result = format!(
                "平稳 {}/{}   ·   {:.1} + {:.0} = {score:.1} 秒   ·   {}",
                r.smooth(),
                r.bands.len(),
                r.elapsed,
                r.penalty(),
                if record {
                    "本次最佳".into()
                } else {
                    format!("最佳 {:.1} 秒", *best)
                }
            );
            self.end_ride();
            self.say(result);
            self.ttl = 6.;
        } else if let Some(text) = feedback {
            self.say(text);
            self.ttl = 1.6;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dorm_and_the_zhiyuan_gate_allow_a_clean_finish() {
        let s = world();
        let mut count = 0;
        for i in std::iter::once(0).chain(starts()) {
            let place = PLACES[i];
            for dest in [1, 3] {
                let mut g = Game {
                    p: if i == 0 {
                        pt(-395., 101.)
                    } else {
                        place.approach()
                    },
                    visited: 127,
                    first_person: true,
                    ..Game::default()
                };
                g.start_ride(&s.walls, dest);
                assert_eq!(g.challenge.as_ref().unwrap().dorm, i);
                assert!(g.bike && g.eye_view());
                let path = g.path.clone();
                g.score_ride(g.p, 1.);
                assert_eq!(g.challenge.as_ref().unwrap().elapsed, 0.);
                for pair in path.windows(2) {
                    let n = (pair[0].distance(pair[1]) / 0.15).ceil() as usize;
                    for j in 1..=n {
                        let old = g.p;
                        g.p = pair[0].lerp(pair[1], j as f32 / n as f32);
                        g.score_ride(old, 0.05);
                        g.check_in();
                        g.navigate(&s.walls);
                    }
                }
                let r = g.challenge.as_ref().unwrap();
                assert_eq!(r.smooth(), r.bands.len(), "{i} to {dest}");
                assert_eq!(r.penalty(), 0.);
                for _ in 0..21 {
                    g.score_ride(g.p, 0.05);
                }
                assert!(g.challenge.is_none());
                assert!(g.ride_bests[&(i, dest)] > 0.);
                count += 1;
            }
        }
        assert_eq!(count, 80);
    }

    #[test]
    fn fast_pass_detour_and_double_back_do_not_award_extra_credit() {
        let p = street::HUMPS[2].p;
        let mut r = Challenge::new(27, 1, &[p + Vec2::Y * 20., p - Vec2::Y * 20.]);
        r.step(p + Vec2::Y * 0.3, p - Vec2::Y * 0.3, 19.7, 0.05);
        assert_eq!(r.penalty(), FAST);
        r.step(p - Vec2::Y * 0.02, p + Vec2::Y * 0.02, 20., 0.05);
        assert_eq!(r.penalty(), FAST);
        assert_eq!(r.smooth(), 0);
        let mut r = Challenge::new(27, 1, &[p + Vec2::Y * 20., p - Vec2::Y * 20.]);
        r.step(p + pt(6., 0.1), p + pt(6., -0.1), 20., 0.05);
        r.step(p + pt(0., -9.), p + pt(0., -9.1), 10.9, 0.05);
        assert_eq!(r.penalty(), SKIP);
    }

    #[test]
    fn braking_cue_and_finish_depend_on_speed() {
        assert!(brake_now(14., 18., LIMIT / 3.6));
        assert!(!brake_now(7., 18., LIMIT / 3.6));
        assert!(!brake_now(2.2, 1., LIMIT / 3.6));
        let mut g = Game::default();
        g.start_ride(&[], 1);
        let dest = stop(1);
        g.path = vec![dest + Vec2::Y * 20., dest];
        g.p = dest;
        g.score_ride(dest + Vec2::Y * 0.35, 0.05);
        for _ in 0..15 {
            g.score_ride(dest, 0.05);
        }
        g.p += Vec2::Y * 0.1;
        g.score_ride(dest, 0.05);
        for _ in 0..10 {
            g.score_ride(g.p, 0.05);
        }
        assert!(g.ride_bests.is_empty());
        for _ in 0..11 {
            g.score_ride(g.p, 0.05);
        }
        assert!(g.ride_bests[&(27, 1)] >= 5. * SKIP);
        g.reset_round(false);
        assert!(g.ride_bests.contains_key(&(27, 1)));
    }

    #[test]
    fn shortcuts_turns_and_interruptions() {
        let mut g = Game::default();
        g.start_ride(&[], 1);
        assert_eq!(g.challenge.as_ref().unwrap().bands.len(), 5);
        g.start_ride(&[], 3);
        assert_eq!(g.challenge.as_ref().unwrap().bands.len(), 8);
        g.start_ride(&[], 3);
        assert!(g.challenge.is_none());
        g.start_ride(&[], 1);
        g.select_stop(3);
        assert!(g.challenge.is_none());
        g.start_ride(&[], 1);
        g.bike = false;
        g.navigate(&[]);
        assert!(g.challenge.is_none());
        g.reset_round(true);
        let start = g.p;
        g.start_ride(&[], 1);
        assert!(g.challenge.is_none() && g.p == start);
        for (x, turn) in [(-1., "左转"), (1., "右转")] {
            let p = pt(84., 87.);
            assert_eq!(
                next_turn(
                    &[p + Vec2::Y * 20., p, p + Vec2::X * x * 30.],
                    p + Vec2::Y * 8.
                ),
                Some((8., turn))
            );
        }
    }
}
