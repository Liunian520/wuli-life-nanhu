//! Invasion-only civilians and friendly responders. No pursuit state is used.
use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Guard(usize),
    Ally(usize),
    Evacuating(usize),
}

struct Actor {
    route: navigation::Route,
    role: Role,
    p: Vec2,
    yaw: f32,
    stride: (f32, f32),
    cooldown: f32,
    age: f32,
}

impl Actor {
    fn new(role: Role, p: Vec2) -> Self {
        Self {
            route: Default::default(),
            role,
            p,
            yaw: PI,
            stride: (0., 0.),
            cooldown: 0.6,
            age: 0.,
        }
    }
}

#[derive(Default)]
pub(super) struct Support {
    actors: Vec<Actor>,
    pub(super) linked: f32,
}

impl Raid {
    pub(super) fn prepare_scene(&mut self, scene: &Scene) {
        if self.mini_walls.is_some() {
            return;
        }
        let grid = mini_walls::Grid::bake(scene, self.defending());
        self.footing = footing::Footing::bake(scene);
        if self.frog_pos == CENTER
            && let Some(start) = self.footing.forecourt_spawn()
        {
            self.frog_pos = start;
            self.frog_walk_target = start;
            self.mobility_from = start;
            self.mobility_to = start;
        }
        // These guards respond to the roaming boss only. Neither library
        // mission uses campus responders, even while the player is landing.
        if !self.extracting() {
            let mut posts = std::array::from_fn::<_, { street::POSTS.len() }, _>(|i| i);
            posts.sort_by(|&a, &b| {
                street::door(a)
                    .distance_squared(self.frog_pos)
                    .total_cmp(&street::door(b).distance_squared(self.frog_pos))
            });
            for id in posts.into_iter().take(2) {
                if let Some(p) = grid.spawn(street::door(id), false) {
                    self.support.actors.push(Actor::new(Role::Guard(id), p));
                }
            }
        }
        self.mini_walls = Some(grid);
    }

    pub(crate) fn support_positions(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.support.actors.iter().map(|a| a.p)
    }

    pub(crate) fn responder(&self, id: usize) -> Option<(Vec2, f32, (f32, f32))> {
        self.support
            .actors
            .iter()
            .find(|a| a.role == Role::Guard(id))
            .map(|a| (a.p, a.yaw, a.stride))
    }

    pub(crate) fn student_displaced(&self, id: usize) -> bool {
        self.mini_frogs.iter().any(|m| m.student == id)
            || self
                .support
                .actors
                .iter()
                .any(|a| matches!(a.role,Role::Evacuating(i)|Role::Ally(i) if i==id))
    }

    pub(super) fn student_for_mini(&self, p: Vec2) -> usize {
        (0..incident::STUDENT_COUNT)
            .filter(|&i| !self.student_displaced(i))
            .min_by(|&a, &b| {
                let key = |i| incident::raid_student(i, self.time).distance_squared(p);
                key(a).total_cmp(&key(b))
            })
            .expect("bounded waves leave student slots")
    }

    pub(super) fn restore(&mut self, student: usize, pos: Vec2) {
        let actors = &mut self.support.actors;
        let stay = !self.mini_frogs_defeated.is_multiple_of(2)
            && actors
                .iter()
                .filter(|a| matches!(a.role, Role::Ally(_)))
                .count()
                < 5;
        if actors.len() >= 20
            && let Some(i) = actors
                .iter()
                .position(|a| matches!(a.role, Role::Evacuating(_)))
        {
            actors.remove(i);
        }
        let role = if stay {
            Role::Ally(student)
        } else {
            Role::Evacuating(student)
        };
        actors.push(Actor::new(role, pos));
    }

    pub(super) fn step_support(&mut self, dt: f32) {
        if self.time < 1.25 {
            return;
        }
        let mut shots = [None; 7];
        let mut count = 0;
        let boss = self.frog_pos;
        let grid = self.mini_walls.as_ref();
        self.support.actors.retain_mut(|a| {
            a.age += dt;
            a.cooldown -= dt;
            let (id, guard, flee) = match a.role {
                Role::Guard(i) => (i, true, false),
                Role::Ally(i) => (i, false, false),
                Role::Evacuating(i) => (i, false, true),
            };
            if flee && a.age > 12. && a.p.distance(self.player) > 45. {
                return false;
            }
            let d = boss - a.p;
            let distance = d.length();
            let dir = d.try_normalize().unwrap_or(Vec2::Y);
            let range = if guard { 42. } else { 30. };
            let sight = !flee && distance <= range && self.footing.visible(a.p, boss);
            let speed = if flee && a.age > 12. {
                0.
            } else if flee || (sight && distance < 15.) {
                -5.
            } else if !sight {
                if guard { 8. } else { 5.5 }
            } else {
                0.
            };
            let prev = a.p;
            let step = if speed > 0.
                && let Some(g) = grid
                && let Some(q) = a.route.waypoint(g, prev, boss, 0.32, dt)
            {
                (q - prev).clamp_length_max(speed * dt)
            } else {
                dir * (speed * dt)
            };
            if speed != 0. {
                a.p = grid.map_or_else(
                    || clamp_campus(prev + step),
                    |g| g.move_actor(prev, step, 0.32, id as u32),
                );
            }
            let travel = a.p - prev;
            let facing = travel.try_normalize().unwrap_or(dir);
            a.yaw = facing.x.atan2(-facing.y);
            a.stride.0 += travel.length() * 2.4;
            a.stride.1 = (travel.length() / dt.max(0.001) * 0.28).min(1.);
            if sight && a.cooldown <= 0. {
                a.cooldown = if guard { 2.1 } else { 2.6 };
                shots[count] = Some((a.p, guard));
                count += 1;
            }
            true
        });
        for (p, guard) in shots.into_iter().flatten() {
            self.fire(
                xyz(p, 1.4),
                if guard { 0x74ccff } else { 0x64ffbd },
                if guard { 14. } else { 10. },
                0.2,
            );
        }
    }

    pub(super) fn draw_restored(&self, s: &mut Scene) {
        for a in &self.support.actors {
            let (Role::Ally(i) | Role::Evacuating(i)) = a.role else {
                continue;
            };
            let p = xyz(a.p, ground(a.p));
            if !s.needs_walker(p) {
                continue;
            }
            models::Walker::Student(i).draw(s, p, a.yaw, a.stride, Ride::Walk, false);
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restore_identity_link_only_actual_damage_and_split_roles() {
        let mut r = Raid {
            time: INTRO,
            ..Default::default()
        };
        r.spawn_mini_frogs(2, false);
        let (a, b) = (r.mini_frogs[0].student, r.mini_frogs[1].student);
        assert_ne!(a, b);
        assert!(!r.damage_mini_frog(0, 20.));
        assert_eq!(r.hp, MAX_HP - 12.);
        assert!(r.damage_mini_frog(0, 10000.));
        assert!(r.damage_mini_frog(0, 10000.));
        assert_eq!(r.hp, MAX_HP - 72.);
        assert!(r.support.actors[0].role == Role::Ally(a));
        assert!(r.support.actors[1].role == Role::Evacuating(b));
        assert!(r.student_displaced(a) && r.student_displaced(b));
        let before = r.support.actors[1].p.distance(r.frog_pos);
        r.step_support(0.65);
        assert!(r.support.actors[1].p.distance(r.frog_pos) > before);
        assert_eq!(r.shots.len(), 1);
        r.hp = 1.;
        r.spawn_mini_frogs(1, true);
        r.damage_mini_frog(0, 10.);
        r.step(0.05, Input::default());
        assert!(r.won());
    }

    #[test]
    fn live_scene_body_and_responders_are_mobile() {
        let scene = world();
        let mut r = Raid {
            time: INTRO,
            ..Default::default()
        };
        r.prepare_scene(&scene);
        assert_eq!(r.support.actors.len(), 2);
        assert!(clear(&r.footing.walls, r.frog_pos, FROG_PUSH_RADIUS));
        let start = r.frog_pos;
        for _ in 0..26 {
            r.frog_pos = r.footing.walk(r.frog_pos, Vec2::Y * 0.88);
            assert!(clear(&r.footing.walls, r.frog_pos, FROG_PUSH_RADIUS));
        }
        assert!(start.distance(r.frog_pos) > 5.);
        r.frog_pos = start;
        let mut arrived = [false; 2];
        for _ in 0..13 * 60 {
            r.step_support(1. / 13.);
            for (ready, a) in arrived.iter_mut().zip(&r.support.actors) {
                *ready |= a.cooldown > 1.;
            }
            if arrived.iter().all(|&v| v) {
                break;
            }
        }
        assert_eq!(
            arrived,
            [true, true],
            "both guards must reach support range"
        );
    }
}

#[cfg(test)]
mod detour_tests {
    use super::*;

    fn pocket() -> [Block; 3] {
        [
            Block {
                p: CENTER,
                r: pt(0.12, 23.),
            },
            Block {
                p: CENTER + pt(-15., 23.),
                r: pt(15., 0.12),
            },
            Block {
                p: CENTER + pt(-15., -23.),
                r: pt(15., 0.12),
            },
        ]
    }

    fn fixture() -> Raid {
        let w = pocket();
        Raid {
            time: INTRO + 1.,
            frog_pos: CENTER + Vec2::X * 18.,
            player: CENTER + Vec2::X * 18.,
            footing: footing::Footing::new(&w),
            mini_walls: Some(mini_walls::Grid::from_walls(&w)),
            ..Default::default()
        }
    }

    #[test]
    fn support_detour_concave_room_and_relocate() {
        for role in [Role::Ally(1), Role::Guard(1)] {
            let mut r = fixture();
            r.support
                .actors
                .push(Actor::new(role, CENTER - Vec2::X * 10.));
            for target in [CENTER + Vec2::X * 18., CENTER - Vec2::X * 14.] {
                r.frog_pos = target;
                r.shots.clear();
                for _ in 0..13 * 35 {
                    r.step_support(1. / 13.);
                    let p = r.support.actors[0].p;
                    assert!(clear(&pocket(), p, 0.32));
                    if !r.shots.is_empty() {
                        break;
                    }
                }
                assert!(!r.shots.is_empty(), "support stuck behind wall");
            }
        }
    }

    #[test]
    fn mini_detour_concave_room() {
        for elite in [false, true] {
            let mut r = fixture();
            r.spawn_mini_frogs(1, elite);
            r.mini_frogs[0].pos = CENTER - Vec2::X * 10.;
            for _ in 0..13 * 30 {
                r.step_minions(1. / 13., 1., 120);
                assert!(clear(
                    &pocket(),
                    r.mini_frogs[0].pos,
                    if elite { 0.62 } else { 0.48 }
                ));
                if r.mini_frogs[0].pos.distance(r.player) < 1.72 {
                    break;
                }
            }
            assert!(
                r.mini_frogs[0].pos.distance(r.player) < 1.72,
                "mini stuck inside pocket"
            );
        }
    }

    #[test]
    fn boss_detour_concave_room() {
        let mut r = fixture();
        r.frog_pos = CENTER - Vec2::X * 14.;
        r.frog_walk_target = r.player;
        r.roaming = true;
        r.frog_roam_pause = 0.;
        for _ in 0..13 * 30 {
            r.step_frog_locomotion(1. / 13., 1., 120);
            assert!(clear(&pocket(), r.frog_pos, FROG_PUSH_RADIUS));
            if r.frog_pos.distance(r.player) < 2.5 {
                break;
            }
        }
        assert!(
            r.frog_pos.distance(r.player) < 2.5,
            "boss stuck inside pocket"
        );
    }

    #[test]
    fn simultaneous_helpers_and_swarm_escape_with_moving_target() {
        for hz in [13, 91] {
            let mut r = fixture();
            r.spawn_mini_frogs(5, false);
            r.spawn_mini_frogs(4, true);
            for (i, m) in r.mini_frogs.iter_mut().enumerate() {
                m.pos = CENTER + pt(-10. - (i % 3) as f32 * 2., (i / 3) as f32 * 2. - 2.);
            }
            for i in 0..7 {
                let role = if i < 2 { Role::Guard(i) } else { Role::Ally(i) };
                r.support
                    .actors
                    .push(Actor::new(role, CENTER + pt(-11., i as f32 - 3.)));
            }
            let mut ready = [false; 7];
            let dt = 1. / hz as f32;
            for frame in 0..hz * 42 {
                r.frog_pos = CENTER + pt(12., (frame as f32 * dt * 0.7).sin() * 4.);
                r.player = r.frog_pos;
                r.step_support(dt);
                r.step_minions(dt, 1., 120);
                for (v, a) in ready.iter_mut().zip(&r.support.actors) {
                    *v |= a.cooldown > 1.;
                    assert!(clear(&pocket(), a.p, 0.32));
                }
                for f in &r.mini_frogs {
                    assert!(clear(&pocket(), f.pos, mini_walls::radius(f.elite)));
                }
            }
            assert!(
                ready.iter().all(|&v| v),
                "support missing at {hz}: {ready:?}"
            );
            let stalled = r
                .mini_frogs
                .iter()
                .filter(|f| f.pos.distance(r.player) > 14.)
                .count();
            assert_eq!(stalled, 0, "stranded swarm members at {hz}");
        }
    }

    #[test]
    fn full_group_simulation_cost() {
        if std::env::var_os("NANHU_TIME_GROUP").is_none() {
            return;
        }
        let scene = world();
        let mut r = Raid {
            time: INTRO + 1.,
            ..Default::default()
        };
        r.prepare_scene(&scene);
        r.spawn_mini_frogs(5, false);
        r.spawn_mini_frogs(4, true);
        for i in 0..5 {
            r.support
                .actors
                .push(Actor::new(Role::Ally(i), r.mini_frogs[i].pos));
        }
        let mut times = Vec::new();
        for i in 0..3600 {
            let t = i as f32 / 60.;
            r.player = CENTER + pt(28. * (0.55 * t).cos(), 18. + 12. * (0.8 * t).sin());
            r.frog_pos = CENTER + pt(10. * (t * 0.4).sin(), 4.);
            let start = std::time::Instant::now();
            r.step_support(1. / 60.);
            r.step_minions(1. / 60., 1., 120);
            let _ = std::hint::black_box(r.footing.walk(r.frog_pos, pt(0.15, 0.08)));
            times.push(start.elapsed().as_nanos());
            r.shots.clear();
        }
        times.sort_unstable();
        println!(
            "group CPU ns p50={} p95={} p99={} max={}",
            times[1800], times[3420], times[3564], times[3599]
        );
        assert_eq!(r.mini_frogs.len(), 9);
    }
}
