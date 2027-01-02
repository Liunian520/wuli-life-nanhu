//! A contact can be solved many times per tick. Damage uses the incoming
//! normal speed once, before penetration correction, braking or restitution.
use super::*;
use traversal::ease;

pub(crate) const COOLDOWN: f32 = 0.85;
const DOWN: f32 = 23.;
const GET_UP: f32 = 1.58;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hit {
    pub speed: f32,
    pub away: Vec2,
    pub damage: f32,
}

impl Hit {
    fn new(speed: f32, away: Vec2, scale: f32) -> Self {
        if speed < IMPACT_SPEED {
            return Self::default();
        }
        // Gameplay units, not medical estimates. A skim stays minor while
        // the quadratic term makes high-speed, square impacts dangerous.
        let damage = ((speed - 1.9) * (2.5 + 0.40 * speed) * scale)
            .round()
            .clamp(1., 100.);
        Self {
            speed,
            away,
            damage,
        }
    }

    pub fn pedestrian(vehicle: Vec2, person: Vec2, normal: Vec2, scale: f32) -> Self {
        let incoming = vehicle.dot(normal);
        if incoming < IMPACT_SPEED {
            // Running into a stationary rack or chasing a departing car.
            return Self::default();
        }
        let speed = (vehicle - person).dot(normal).min(incoming * 1.45);
        Self::new(speed, normal, scale)
    }

    pub fn seated(delta_v: f32, away: Vec2, cabin: bool) -> Self {
        if cabin {
            return Self::new(delta_v, away, 0.34);
        }
        // Forgive scrapes, soften the sprint band, and reserve lethal
        // forces for exceptional combined closing speeds.
        if delta_v <= 3.6 {
            return Self::default();
        }
        let cruise = (delta_v - 3.6).min(6.4);
        let sprint = (delta_v - 10.).max(0.);
        let extreme = (delta_v - 20.).max(0.);
        let damage = (0.56 * cruise * cruise + 1.65 * sprint + 3.5 * extreme * extreme)
            .round()
            .clamp(1., 100.);
        Self {
            speed: delta_v,
            away,
            damage,
        }
    }

    pub fn strongest(&mut self, other: Self) {
        // Damage is rounded. For a tie keep the faster closing contact
        // so corner impacts use the same direction regardless of probe order.
        if other.damage > self.damage || (other.damage == self.damage && other.speed > self.speed) {
            *self = other;
        }
    }

    pub fn heavy(self) -> bool {
        self.damage >= DOWN
    }

    pub fn flinch(self) -> f32 {
        (0.30 + self.damage * 0.038).min(1.)
    }
}

// Exact swept disc vs. the same rounded rectangle used by traffic avoidance.
// First intersect the expanded slabs. Only an entry in the corner square
// needs a ray/circle intersection. Resolve the entry side even on long ticks.
pub(super) fn contact_normal(start: Vec2, end: Vec2, side: Vec2, half: Vec2) -> Option<Vec2> {
    let local = |p: Vec2| pt(p.dot(side), p.dot(side.perp()));
    let a = local(start);
    let d = local(end) - a;
    let r = crowd::RADIUS;
    let mut enter: f32 = 0.;
    let mut exit: f32 = 1.;
    for i in 0..2 {
        let limit = half[i] + r;
        if d[i].abs() < 0.000001 {
            if a[i].abs() > limit {
                return None;
            }
        } else {
            let t = (-limit - a[i]) / d[i];
            let u = (limit - a[i]) / d[i];
            enter = enter.max(t.min(u));
            exit = exit.min(t.max(u));
        }
    }
    if enter > exit {
        return None;
    }
    let p = a + d * enter;
    let mut delta = p - p.clamp(-half, half);
    if delta.length_squared() > r * r + 0.000001 {
        let closing = -delta.dot(d);
        let det = closing * closing - d.length_squared() * (delta.length_squared() - r * r);
        if closing <= 0. || det < 0. {
            return None;
        }
        let t = (closing - det.sqrt()) / d.length_squared();
        if t > exit - enter {
            return None;
        }
        delta += d * t;
    }
    if delta.length_squared() < 0.000001 {
        // Already inside at sample zero. Use the nearest separating face.
        let depths = half - p.abs();
        let axis = usize::from(depths.y < depths.x);
        delta[axis] = if p[axis].abs() < 0.0001 {
            -d[axis].signum()
        } else {
            p[axis].signum()
        };
    }
    Some((side * delta.x + side.perp() * delta.y).normalize_or_zero())
}

#[derive(Clone, Copy)]
pub(super) struct Bumper {
    old: Vec2,
    vehicle: traversal::Solid,
    dt: f32,
    scale: f32,
}
impl Bumper {
    pub(super) fn player(g: &Game, old: Vec2, dt: f32) -> Self {
        let kind = g.current_vehicle().unwrap();
        let half = life::traffic::vehicle_half(kind);
        let scale = match kind {
            VehicleKind::Car => 1.,
            VehicleKind::Scooter => 0.50,
            VehicleKind::Bike => 0.64,
        };
        Self {
            old,
            vehicle: traversal::Solid::new(g.p, g.face, half * 2., g.h, g.h + 1.7),
            dt,
            scale,
        }
    }

    pub(super) fn contact(self, prev: Vec2, now: Vec2) -> Option<Hit> {
        let b = self.vehicle;
        let normal = contact_normal(prev - self.old, now - b.p, b.axis, b.radius)?;
        // A timetable change is not a burst of speed.
        let walking = ((now - prev) / self.dt).clamp_length_max(3.8);
        Some(Hit::pedestrian(
            (b.p - self.old) / self.dt,
            walking,
            normal,
            self.scale,
        ))
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Reaction {
    hit: Hit,
    age: f32,
    pub fatal: bool,
    down: bool,
    support_side: i8,
}

impl Reaction {
    pub fn step(&mut self, dt: f32) {
        if self.hit.damage > 0. {
            self.age = (self.age + dt).min(GET_UP);
            if !self.fatal && self.age >= GET_UP {
                *self = Self::default();
            }
        }
    }

    pub fn ready(self) -> bool {
        !self.fatal && !self.down && (self.hit.damage == 0. || self.age >= COOLDOWN)
    }

    pub fn start(hit: Hit, fatal: bool, exposed: bool) -> Self {
        Self {
            hit,
            age: 0.,
            fatal,
            down: exposed && (fatal || hit.heavy()),
            support_side: 0,
        }
    }

    pub fn knocked(self) -> bool {
        self.down
    }

    pub fn fall_phase(self) -> f32 {
        if self.fatal {
            return self.age.min(0.72);
        }
        self.age.min(0.72) * ease((GET_UP - self.age) / 0.68)
    }

    pub fn separation(self) -> (f32, f32) {
        let slide = ease(self.age / 0.32);
        let rise = if self.fatal {
            1.
        } else {
            ease((GET_UP - self.age) / 0.39)
        };
        (slide, 1. - rise)
    }

    pub fn pose(self, face: f32) -> Option<traversal::Pose> {
        if self.down {
            return Some(traversal::Pose::collapse(self.fall_phase()));
        }
        let k = self.weight();
        (k > 0.).then(|| traversal::Pose::stagger(k, face, self.hit.away))
    }

    fn weight(self) -> f32 {
        if self.hit.damage <= 0. {
            return 0.;
        }
        let duration = 0.34 + 0.42 * self.hit.flinch();
        self.hit.flinch() * ease(self.age / 0.10) * ease((duration - self.age) / (duration * 0.72))
    }

    // Keep the chosen foot fixed through the recoil even if the player steers.
    pub(crate) fn support(self, speed: f32) -> f32 {
        if self.support_side == 0 {
            return 0.;
        }
        self.support_side as f32
            * ease((self.age - 0.035) / 0.18)
            * ease((0.78 - self.age) / 0.33)
            * ease((2.7 - speed) / 1.95)
    }

    pub fn lean(self, yaw: f32) -> Vec2 {
        let forward = dir(yaw);
        pt(
            self.hit.away.dot(forward),
            self.hit.away.dot(forward.perp()),
        ) * self.weight()
    }
}

impl Game {
    pub(crate) fn receive_impact(&mut self, hit: Hit) {
        if hit.damage <= 0.
            || self.event_active()
            || self.vehicle_action_active()
            || self.motion.climbing()
            || !self.motion.crash.ready()
        {
            return;
        }
        let fatal = if self.mode == PlayMode::Invasion {
            if self.raid.finished() || self.raid.dropping() || self.raid.planning() {
                return;
            }
            let dead = self.raid.environment_impact(hit.damage, true);
            if dead && self.raid.extracting() {
                self.settle_bag();
            }
            dead
        } else {
            let loss = self.lose_health(hit.damage);
            self.say(format!("碰撞，生命 -{loss:.0}"));
            self.health <= 0.
        };
        let exposed = !self.driving && !self.bike && self.motion.grounded;
        self.motion.crash = Reaction::start(hit, fatal, exposed);
        if self.bike && !self.scooter && !fatal && hit.damage >= 5. {
            let right = dir(self.face).perp();
            let preferred = if hit.away.dot(right) > 0. { 1 } else { -1 };
            for side in [preferred, -preferred] {
                let foot = self.p + right * (0.32 * side as f32);
                if (traversal::vehicle_ground(foot) - self.h).abs() <= 0.10
                    && !self
                        .motion
                        .solids
                        .iter()
                        .any(|s| s.overlaps(foot, 0.14, self.h + 0.02, self.h + 0.55))
                {
                    self.motion.crash.support_side = side;
                    break;
                }
            }
        }
        if fatal && let Some(kind) = self.current_vehicle() {
            // Preserve the heading of the vehicle at contact.
            self.motion.spill = Some(traversal::Spill::at_contact(self, kind, hit));
        } else if fatal || self.motion.crash.knocked() {
            self.face = hit.away.x.atan2(-hit.away.y);
        }
        if !fatal && self.motion.crash.knocked() {
            self.interrupt_for_collapse();
        }
        if fatal {
            self.bike = false;
            self.scooter = false;
            self.driving = false;
            // Keep the loan until reset so the rack cannot display a
            // duplicate and we can still draw the exact bike here.
            self.vehicle_action = None;
            self.vehicle_pending = None;
            self.begin_collapse();
        }
    }
}

// Sample moving traffic before the crowd avoidance pass corrects positions.
// Use the same box and 34 cm radius as that pass so a walker cannot be
// pushed clear on every frame before their first impact is observed.
impl Game {
    pub(crate) fn traffic_walkers(
        &mut self,
        scene: &Scene,
        vehicle: traversal::Solid,
        old: Vec2,
        dt: f32,
    ) -> bool {
        let velocity = (vehicle.p - old) / dt;
        if self.sightseeing()
            || !self.campus_npcs()
            || vehicle.p.distance_squared(self.p) > 79. * 79.
            || velocity.length_squared() < IMPACT_SPEED * IMPACT_SPEED
        {
            return false;
        }
        let space = ContactSpace {
            walls: &scene.walls,
            solids: &self.motion.solids,
            feet: vehicle.base,
        };
        let bumper = Bumper {
            old,
            vehicle,
            dt,
            scale: if vehicle.radius.x > 0.7 { 1. } else { 0.64 },
        };
        let mut brake = false;
        for i in 0..COUNT {
            if !self.crowd.available(i)
                || (self.mode == PlayMode::Invasion && self.raid.student_displaced(i))
            {
                continue;
            }
            let p = self.crowd.walker(i, self.time).p;
            if p.distance_squared(vehicle.p) > 16. {
                continue;
            }
            let prev = self.crowd.walker(i, self.time - dt).p;
            let Some(hit) = bumper.contact(prev, p) else {
                continue;
            };
            if hit.damage == 0.
                || !space.reachable(vehicle.p, p)
                || scene
                    .contact_candidates(p)
                    .any(|s| s.between(vehicle.p, p, vehicle.base))
            {
                continue;
            }
            let loss = self.crowd.vehicle_hit(i, self.time, p, hit, space);
            if loss > 0. {
                self.combat_fx.number(p, floor(p) + 1., loss);
                brake = true;
            }
        }
        brake
    }
}

// Defeating the lead guard immediately dispatches their replacement. Keep
// only the departing guard's pose, independent of the new pursuit's AI.
pub(super) struct FallenGuard {
    at: Vec3,
    face: f32,
    age: f32,
    shirt: u32,
}
impl FallenGuard {
    pub(super) fn step(&mut self, dt: f32) -> bool {
        self.age += dt;
        self.age < 3.
    }
    pub(super) fn draw(&self, s: &mut Scene) {
        person(
            s,
            self.at.xz(),
            self.at.y,
            self.face,
            (0., 0.),
            Ride::Action(traversal::Pose::collapse(self.age.min(0.72))),
            self.shirt,
        );
    }
}

impl Game {
    pub(super) fn guard_contacts(&mut self, bumper: Bumper, w: &[Block]) {
        let space = ContactSpace {
            walls: w,
            solids: &self.motion.solids,
            feet: self.h,
        };
        for i in 0..POSTS.len() {
            let guard = self.pursuit.as_ref().and_then(|p| p.at_post(i));
            if guard.is_some_and(|g| {
                g.in_car() || g.elevation.is_some() || g.health <= 0. || !g.crash.ready()
            }) {
                continue;
            }
            let p = guard.map_or_else(|| door(i), |g| g.guard);
            if p.distance_squared(self.p) > 20. || !space.reachable(self.p, p) {
                continue;
            }
            let Some(hit) = bumper.contact(p, p) else {
                continue;
            };
            if hit.damage <= 0. {
                continue;
            }
            let lead = self
                .pursuit
                .get_or_insert_with(|| Pursuit::dispatch(i, self.p, w));
            let guard = lead.mobilize(i, self.p, w);
            let loss = hit.damage.min(guard.health);
            guard.health -= loss;
            guard.crash = Reaction::start(hit, guard.health <= 0., true);
            guard.guard_attack = 0.;
            guard.stun = if hit.heavy() {
                GET_UP
            } else {
                COOLDOWN * hit.flinch()
            };
            guard.hit_flash = 0.18;
            guard.recoil = hit.away * hit.flinch() * 0.7;
            guard.repath = 0.;
            guard.next = guard.way.len();
            self.combat_fx.number(p, guard.level() + 1., loss);
            if guard.health <= 0. {
                self.combat_fx.fallen_guards.push(FallenGuard {
                    at: xyz(p, guard.level()),
                    face: hit.away.x.atan2(-hit.away.y),
                    age: 0.,
                    shirt: if guard.armed { POLICE } else { GUARD },
                });
            }
            lead.call_posts(self.p, w);
            if lead.health <= 0. {
                lead.escalate(self.p, space);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn impact(speed: f32) -> Hit {
        Hit::pedestrian(Vec2::X * speed, Vec2::ZERO, Vec2::X, 1.)
    }

    #[test]
    fn support_foot_follows_contact_and_retracts_when_riding_away() {
        let mut g = Game {
            p: pt(-381., 87.),
            bike: true,
            face: 0.,
            ..Default::default()
        };
        g.h = traversal::vehicle_ground(g.p);
        g.receive_impact(Hit::seated(9., Vec2::X, false));
        assert_eq!(g.motion.crash.support(0.), 0.);
        g.motion.crash.step(0.27);
        assert_eq!(g.motion.crash.support(0.), 1.);
        assert_eq!(g.motion.crash.support(3.), 0.);
        g.face = PI;
        assert_eq!(g.motion.crash.support(0.), 1.);
        g.motion.crash.step(COOLDOWN);
        assert_eq!(g.motion.crash.support(0.), 0.);
        g.receive_impact(Hit::seated(4., -Vec2::X, false));
        g.motion.crash.step(0.27);
        assert_eq!(g.motion.crash.support(0.), 0.);
    }

    #[test]
    fn equal_rounded_damage_uses_stronger_contact_in_both_orders() {
        let a = Hit::seated(10., Vec2::X, false);
        let b = Hit::seated(10.1, Vec2::Y, false);
        assert_eq!(a.damage, b.damage);
        for (mut first, other) in [(a, b), (b, a)] {
            first.strongest(other);
            assert_eq!(first.away, Vec2::Y);
        }
    }

    #[test]
    fn closing_speed_matters_more_than_speedometer_or_running_into_a_rack() {
        let car = Vec2::X * 6.;
        let walker = |v, n| Hit::pedestrian(car, v, n, 1.).damage;
        assert_eq!(impact(2.3).damage, 0.);
        assert_eq!(walker(Vec2::ZERO, Vec2::Y), 0.);
        assert_eq!(walker(car, Vec2::X), 0.);
        assert_eq!(walker(-car, -Vec2::X), 0.);
        assert_eq!(Hit::pedestrian(Vec2::ZERO, -car, Vec2::X, 1.).damage, 0.);
        assert!(walker(Vec2::ZERO, Vec2::from_angle(1.)) < impact(6.).damage);
        assert!(walker(Vec2::X, Vec2::X) < impact(6.).damage);
        assert!(impact(6.).damage < walker(-Vec2::X, Vec2::X));
        assert!(Hit::seated(10., Vec2::X, true).damage < Hit::seated(10., Vec2::X, false).damage);
        assert_eq!(impact(36.).damage, 100.);
    }

    #[test]
    fn bruises_recover_knockdowns_stand_back_up_and_death_plays_before_reset() {
        let mut g = Game {
            first_person: true,
            ..Default::default()
        };
        g.motion.grounded = true;
        let minor = impact(4.);
        g.receive_impact(minor);
        g.motion.crash.step(0.13);
        assert!(g.eye_view() && matches!(g.body_pose(), Ride::Action(_)));
        g.receive_impact(impact(36.));
        assert_eq!(g.health, 100. - minor.damage);
        g.motion.crash.step(COOLDOWN);
        g.receive_impact(impact(8.));
        assert!(!g.eye_view() && !g.fell() && g.health > 0.);
        g.motion.crash.step(0.70);
        assert!(matches!(g.body_pose(), Ride::Action(p) if p.eye_closure() > 0.9));
        g.motion.crash.step(1.);
        assert!(g.eye_view() && !g.motion.crash.knocked());
        g.bike = true;
        g.receive_impact(impact(36.));
        assert_eq!(g.health, 0.);
        assert_eq!(g.down_reason(), "碰撞，生命耗尽");
        assert!(g.fall_animating() && !g.bike && !g.eye_view());
        assert!(g.step_fall(1.) && !g.step_fall(0.1));
        g.step_ending(0.7, true);
        g.step_ending(0., true);
        assert!(!g.fell() && g.eye_view() && !g.motion.crash.fatal);
    }

    #[test]
    fn walker_loses_health_once_staggers_then_lands_permanently_after_a_lethal_hit() {
        let scene = Scene::default();
        let mut g = Game {
            time: 3.2,
            ..Default::default()
        };
        let i = 69;
        let p = g.crowd.walker(i, g.time).p;
        let space = ContactSpace {
            walls: &[],
            solids: &[],
            feet: floor(p),
        };
        let hit = impact(5.);
        assert_eq!(g.crowd.vehicle_hit(i, g.time, p, hit, space), hit.damage);
        assert_eq!(g.crowd.vehicle_hit(i, g.time + 0.1, p, hit, space), 0.);
        assert_eq!(g.crowd.health(i), Some(100. - hit.damage));
        assert!(g.crowd.available(i) && g.crowd.walker(i, g.time + 0.15).reaction > 0.35);
        g.time += 1.;
        assert_eq!(
            g.crowd.vehicle_hit(i, g.time, p, impact(20.), space),
            100. - hit.damage
        );
        assert!(g.crowd.dead(i) && g.crowd.people[i].unwrap().flight.is_some());
        for _ in 0..240 {
            g.time += 1. / 60.;
            g.step_people(1. / 60., &scene);
        }
        assert!(g.crowd.people[i].unwrap().flight.is_none());
        assert!(g.crowd.walker(i, g.time).p.x > p.x + 1.);
        assert!(!g.crowd.available(i) && g.pursuit.is_none());
    }

    #[test]
    fn traffic_avoidance_cannot_hide_an_oncoming_players_bumper() {
        let scene = Scene::stage();
        for hz in [10, 30, 60, 144] {
            let dt = 1. / hz as f32;
            for kind in [VehicleKind::Bike, VehicleKind::Scooter, VehicleKind::Car] {
                let mut g = Game {
                    mode: PlayMode::Daily,
                    bike: kind != VehicleKind::Car,
                    scooter: kind == VehicleKind::Scooter,
                    driving: kind == VehicleKind::Car,
                    p: pt(-395.7, 47.16),
                    time: 2.89,
                    velocity: pt(0., -10.),
                    ..Default::default()
                };
                for _ in 0..hz / 2 {
                    let before = life::traffic::Frame::capture(&g);
                    let old = g.p;
                    g.time += dt;
                    g.step_people(dt, &scene);
                    g.vehicle_step(dt);
                    g.road_step(old, dt, &scene.walls);
                    g.step_traffic(&scene, before, dt);
                }
                let health = g.crowd.health(69).unwrap_or(100.);
                assert!((30. ..85.).contains(&health), "{hz} Hz, {kind:?}: {health}");
                assert!(g.pursuit.is_some() && g.health == 100.);
            }
        }
    }

    #[test]
    fn guard_contact_stuns_once_and_does_not_arrest_while_down() {
        let mut g = Game {
            p: pt(-439., 87.),
            driving: true,
            ..Default::default()
        };
        let mut chase = Pursuit::new(g.p, &[]);
        chase.guard = g.p - Vec2::Y * 2.32;
        g.pursuit = Some(chase);
        let old = g.p + Vec2::Y * 0.5;
        g.contacts(old, 0.05, &[]);
        let health = g.pursuit.as_ref().unwrap().health;
        assert!(health < 80. && health > 0.);
        g.contacts(old, 0.05, &[]);
        g.pursuit_step(0.12, &[]);
        let guard = g.pursuit.as_ref().unwrap();
        assert_eq!(guard.health, health);
        assert!(guard.crash.knocked() && guard.caught == 0.);
    }

    #[test]
    fn passing_traffic_respects_walls_and_does_not_blame_the_player() {
        let mut g = Game {
            time: 3.2,
            ..Default::default()
        };
        let who = g.crowd.walker(69, g.time);
        g.p = who.p + Vec2::Y * 5.;
        let car =
            traversal::Solid::new(who.p + Vec2::Y * 2.2, 0., pt(1.98, 4.1), floor(who.p), 1.54);
        let old = car.p + Vec2::Y * 0.30;
        let scene = Scene::default();
        let fence = traversal::Solid::new(who.p + Vec2::Y, 0., pt(6., 0.1), 0., 2.);
        g.motion.solids.push(fence);
        assert!(!g.traffic_walkers(&scene, car, old, 0.05));
        g.motion.solids.clear();
        assert!(g.traffic_walkers(&scene, car, old, 0.05));
        assert!(g.crowd.health(69).is_some() && g.pursuit.is_none());
        g.time += 0.05;
        g.step_people(0.05, &scene);
        assert_eq!(g.health, 100.);
    }
}
