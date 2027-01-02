//! Ground traffic is simulated once per tick. Rendering and borrowing read
//! these same poses. The route clock is a target, never a position override.
use super::*;
use incident::crash::{Hit, Reaction};
use parking::Bike;
use traversal::Solid;

const LANES: usize = RIDES.len() + 1 + CARS.len();
const FIRST_CAR: usize = RIDES.len() + 1;
const SWEEP: f32 = 0.095;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    Player,
    Lane(usize),
    Parked(usize, Bike),
    Cruiser(usize),
}

#[derive(Clone, Copy)]
struct Body {
    role: Role,
    on_foot: bool,
    previous: (Vec2, f32),
    start: Vec2,
    p: Vec2,
    yaw: f32,
    base: f32,
    half: Vec2,
    height: f32,
    mass: f32,
    velocity: Vec2,
    turn: f32,
    clock: f32,
    spin: f32,
    brake: f32,
    waiting: bool,
    disturbed: bool,
}
fn angle(a: f32) -> f32 {
    a.sin().atan2(a.cos())
}

fn route(i: usize, t: f32) -> (Vec2, f32, bool) {
    if i < RIDES.len() {
        let (p, yaw) = bike_rider(i, t);
        (p, yaw, false)
    } else if i == RIDES.len() {
        courier(t)
    } else {
        let j = i - FIRST_CAR;
        let (p, yaw) = car_lane(j, t * (5.5 + j as f32 * 0.6) + j as f32 * 70.);
        (p, yaw, false)
    }
}

pub(crate) fn vehicle_half(kind: VehicleKind) -> Vec2 {
    match kind {
        VehicleKind::Car => pt(0.99, 2.05),
        VehicleKind::Scooter => pt(0.29, 0.73),
        VehicleKind::Bike => pt(0.345, 0.93),
    }
}

impl Body {
    fn new(role: Role, p: Vec2, yaw: f32, kind: Option<VehicleKind>) -> Self {
        let (half, height, mass) = match kind {
            Some(VehicleKind::Car) => (vehicle_half(VehicleKind::Car), 1.54, 1380.),
            Some(VehicleKind::Scooter) => (vehicle_half(VehicleKind::Scooter), 1.88, 94.),
            Some(VehicleKind::Bike) => match role {
                Role::Parked(_, b) if b.pedal() => (pt(0.31, 0.91), 1.08, 22.),
                Role::Parked(..) => (pt(0.33, 0.91), 1.18, 58.),
                _ => (vehicle_half(VehicleKind::Bike), 1.84, 128.),
            },
            None => (pt(0.29, 0.29), 1.7, 74.),
        };
        Self {
            role,
            on_foot: kind.is_none(),
            previous: (p, yaw),
            start: p,
            p,
            yaw,
            base: traversal::vehicle_ground(p),
            half,
            height,
            mass,
            velocity: Vec2::ZERO,
            turn: 0.,
            clock: 0.,
            spin: 0.,
            brake: 0.,
            waiting: false,
            disturbed: false,
        }
    }
    fn lane(i: usize, t: f32) -> Self {
        let (p, yaw, waiting) = route(i, t);
        let car = i >= FIRST_CAR;
        let mut b = Self::new(
            Role::Lane(i),
            p,
            yaw,
            Some(if car {
                VehicleKind::Car
            } else {
                VehicleKind::Bike
            }),
        );
        b.clock = t;
        b.waiting = waiting;
        b.velocity = (route(i, t + 0.02).0 - p) / 0.02;
        b.spin = t * if car {
            18. + (i - FIRST_CAR) as f32
        } else {
            15.
        };
        b
    }
    fn prepare(&mut self, dt: f32) {
        match self.role {
            Role::Lane(i) => {
                let target = route(i, self.clock).0;
                let error = self.p.distance(target);
                let braking = self.brake > 0.;
                self.brake = (self.brake - dt).max(0.);
                if !braking && error < 0.65 {
                    self.clock += dt;
                }
                let (p, yaw, waiting) = route(i, self.clock);
                let car = i >= FIRST_CAR;
                self.waiting = waiting;
                // A cycle may be knocked away from the shelf during a stop.
                // Brake first, then rejoin without snapping to the timetable.
                let want = if braking {
                    Vec2::ZERO
                } else {
                    ((p - self.p) / dt).clamp_length_max(if car { 7.5 } else { 5.5 })
                };
                if !self.disturbed && error < 0.005 {
                    self.velocity = want;
                    self.yaw = yaw;
                } else {
                    let acceleration = if braking {
                        12.
                    } else if car {
                        4.2
                    } else {
                        5.
                    };
                    self.velocity = self.velocity.move_towards(want, acceleration * dt);
                    self.turn = angle(yaw - self.yaw).clamp(-3. * dt, 3. * dt) / dt;
                    if !braking && error < 0.005 && self.velocity.distance(want) < 0.1 {
                        self.disturbed = false;
                        self.turn = 0.;
                    }
                }
            }
            Role::Parked(..) => {
                self.velocity *= (-3.9 * dt).exp();
                self.turn *= (-5.5 * dt).exp();
                if self.velocity.length_squared() < 0.0016 {
                    self.velocity = Vec2::ZERO;
                }
                if self.turn.abs() < 0.015 {
                    self.turn = 0.;
                }
            }
            _ => {}
        }
    }
    fn solid(self) -> Solid {
        Solid::new(
            self.p,
            self.yaw,
            self.half * 2.,
            self.base,
            self.base + self.height,
        )
    }
    fn round_footprint(self) -> bool {
        self.on_foot && self.half.x == self.half.y
    }
    fn moving(self) -> bool {
        self.velocity != Vec2::ZERO || self.turn != 0.
    }
    fn reach(self) -> f32 {
        self.half.x + self.half.y
    }
    fn influence(self) -> f32 {
        1. / self.mass
    }
    fn obstacle(self, other: Self) -> Option<(Vec2, f32)> {
        let delta = self.p - other.p;
        if delta.abs().max_element() > self.reach() + other.reach()
            || self.base >= other.base + other.height - 0.015
            || other.base >= self.base + self.height - 0.015
        {
            return None;
        }
        if self.round_footprint() {
            let b = other.solid();
            let gap = b.gap(self.p);
            if gap >= self.half.x {
                return None;
            }
            if gap > 0.0001 {
                let d = self.p - other.p;
                let closest = other.p
                    + b.axis * d.dot(b.axis).clamp(-b.radius.x, b.radius.x)
                    + b.axis.perp() * d.dot(b.axis.perp()).clamp(-b.radius.y, b.radius.y);
                return Some(((self.p - closest).normalize_or_zero(), self.half.x - gap));
            }
        }
        overlap(self.solid(), other.solid())
    }

    // A contact correction may not move an actor through a wall, over a
    // drop, or through the opposite side of a thin fence.
    fn allowed(self, next: Self, scene: &Scene) -> bool {
        let ground = traversal::vehicle_ground(next.p);
        if (ground - traversal::vehicle_ground(self.p)).abs() > 0.19
            || lake::depth(next.p) > 0.15 && lake::deck(next.p) <= 0.
        {
            return false;
        }
        let old = self.solid();
        let new = next.solid();
        let blocked = |b: Solid| {
            if b.top <= new.base + 0.13 || b.base >= new.top - 0.02 || b.gap(next.p) > self.reach()
            {
                return false;
            }
            if self.round_footprint() {
                return b.gap(next.p) < self.half.x && b.gap(next.p) < b.gap(self.p) - 0.0001;
            }
            let Some((_, depth)) = overlap(new, b) else {
                return false;
            };
            overlap(old, b).is_none_or(|(_, before)| depth > before + 0.0001)
        };
        !scene.contact_candidates(self.p).any(blocked)
    }
    fn push(&mut self, delta: Vec2, scene: &Scene) -> bool {
        if delta == Vec2::ZERO {
            return true;
        }
        let next = Self {
            p: self.p + delta,
            ..*self
        };
        if !self.allowed(next, scene) {
            return false;
        }
        self.p = next.p;
        self.disturbed = true;
        true
    }
    fn integrate(&mut self, dt: f32, scene: &Scene) {
        self.previous = (self.p, self.yaw);
        if !self.moving() {
            return;
        }
        let next = Self {
            p: self.p + self.velocity * dt,
            yaw: self.yaw + self.turn * dt,
            ..*self
        };
        if self.disturbed && !self.allowed(next, scene) {
            self.turn = 0.;
            self.velocity = Vec2::ZERO;
            return;
        }
        if matches!(self.role, Role::Lane(_)) {
            self.spin += self.velocity.dot(dir(self.yaw)) * dt
                / if self.mass > 1000. { 0.355 } else { 0.27 };
        }
        self.p = next.p;
        self.yaw = next.yaw;
    }
    fn impulse(&mut self, normal: Vec2, delta: Vec2, at: Vec2) {
        self.disturbed = true;
        self.velocity += delta;
        match self.role {
            Role::Lane(_) => {
                self.brake = self.brake.max((0.18 + delta.length() * 0.11).min(1.35));
                self.velocity = self.velocity.clamp_length_max(10.);
            }
            Role::Parked(..) => {
                // Off-centre contact turns the bike about its stand.
                let arm = (at - self.p).clamp_length_max(self.half.y);
                self.turn = (self.turn + arm.perp_dot(delta) * 1.25).clamp(-3.6, 3.6);
                self.velocity = self.velocity.clamp_length_max(8.);
            }
            Role::Player if normal.dot(self.velocity) > 0. && self.on_foot => {
                self.velocity = self.velocity.clamp_length_max(5.5);
            }
            _ => {}
        }
    }
}

// Minimum separating axis of two oriented footprints, in world metres.
fn overlap(a: Solid, b: Solid) -> Option<(Vec2, f32)> {
    let mut depth = f32::INFINITY;
    let mut normal = Vec2::ZERO;
    let radius = |s: Solid, n: Vec2| {
        s.radius.x * s.axis.dot(n).abs() + s.radius.y * s.axis.perp_dot(n).abs()
    };
    for n in [a.axis, a.axis.perp(), b.axis, b.axis.perp()] {
        let d = (a.p - b.p).dot(n);
        let gap = radius(a, n) + radius(b, n) - d.abs();
        if gap <= 0. {
            return None;
        }
        if gap < depth {
            depth = gap;
            normal = if d < 0. { -n } else { n };
        }
    }
    Some((normal, depth))
}

#[derive(Default)]
struct Impact {
    player: Hit,
    riders: [Hit; FIRST_CAR],
    speed: f32,
    normal: Vec2,
    point: Vec2,
}

impl Impact {
    fn occupant(&mut self, body: &Body, delta: f32, normal: Vec2) {
        // A light rack can move a long way without appreciably slowing a
        // car. Charge the occupant for their actual change in velocity.
        // The occupant initially keeps moving relative to the slowing frame.
        let hit = Hit::seated(delta, -normal, body.half.x > 0.7);
        match body.role {
            Role::Player => self.player.strongest(hit),
            Role::Lane(i) if i < FIRST_CAR => self.riders[i].strongest(hit),
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct RiderState {
    lost: f32,
    pub reaction: Reaction,
    takeoff: (Vec2, f32),
    landing: Vec2,
    pub spill: Option<traversal::Spill>,
}

impl RiderState {
    // Secondary impacts can rotate the unoccupied chassis. Keep the person
    // in the original frame until they actually start getting back on.
    pub(super) fn pose(self, p: Vec2, yaw: f32) -> (Vec2, f32) {
        let (slide, remount) = self.reaction.separation();
        let (seat, heading) = self.takeoff;
        (
            seat.lerp(self.landing, slide).lerp(p, remount),
            heading + angle(yaw - heading) * remount,
        )
    }
    fn step(&mut self, b: &mut Body, hit: Hit, scene: &Scene, dt: f32) -> f32 {
        self.reaction.step(dt);
        let mut loss = 0.;
        if self.reaction.ready() && hit.damage > 0. {
            loss = hit.damage.min(100. - self.lost);
            self.lost += loss;
            self.reaction = Reaction::start(hit, self.lost >= 100., true);
            if self.reaction.knocked() {
                let nearby: Vec<_> = scene
                    .contact_candidates(b.p)
                    .filter(|s| s.gap(b.p) < 2.)
                    .collect();
                let spill = traversal::Spill::new(VehicleKind::Bike, b.p, b.yaw, hit, &nearby);
                self.takeoff = (b.p, b.yaw);
                self.landing = slide(&scene.walls, b.p, spill.offset, 0.31);
                self.spill = Some(spill);
                // Cut drive on separation, then allow ordinary braking
                // and later impacts to move the unoccupied bike.
                b.velocity = b.velocity.clamp_length_max(2.5);
                b.disturbed = true;
            }
        }
        if self.reaction.knocked() {
            // The bike remains a physical obstacle, but a fallen rider
            // cannot accelerate it back onto its scheduled route.
            b.brake = b.brake.max(0.25);
        }
        loss
    }
}

// Foot contact is one-way. A person may be blocked or carried along
// by traffic, but cannot transfer momentum, yaw or a separation offset
// to a bike (even when crawling or wedged against a fixed obstacle).
fn pedestrian_contact(person: &mut Body, vehicle: &mut Body, n: Vec2, depth: f32, scene: &Scene) {
    let approach = vehicle.velocity.dot(n).max(0.);
    let free = person.push(n * (depth + 0.0008), scene);
    if !free {
        (person.p, person.yaw) = person.previous;
        person.disturbed = true;
        person.turn = 0.;
        if person.obstacle(*vehicle).is_some() && vehicle.moving() {
            // When pinned, cancel only this vehicle's own substep.
            (vehicle.p, vehicle.yaw) = vehicle.previous;
            vehicle.turn = 0.;
            vehicle.disturbed = true;
        }
    }
    let closing = (vehicle.velocity - person.velocity).dot(n).max(0.);
    if closing > 0. {
        person.impulse(n, n * closing, person.p);
    }
    if approach > 0. {
        // Brake only along the vehicle's incoming normal. No kick from
        // the pedestrian's speed or tangential motion, even during a dash.
        vehicle.velocity -= n * approach;
        vehicle.disturbed = true;
        if matches!(vehicle.role, Role::Lane(_)) {
            vehicle.brake = vehicle.brake.max((0.18 + approach * 0.11).min(1.35));
        }
    }
}

fn collide(a: &mut Body, b: &mut Body, scene: &Scene, impact: &mut Impact) -> bool {
    if b.on_foot && !a.on_foot {
        return collide(b, a, scene, impact);
    }
    let Some((n, depth)) = a.obstacle(*b) else {
        return false;
    };
    let relative = a.velocity - b.velocity;
    let speed = (-relative.dot(n)).max(0.);
    let point = (a.p + b.p) * 0.5;
    if a.role == Role::Player && speed > impact.speed {
        impact.speed = speed;
        impact.normal = n;
        impact.point = point;
    }
    if a.on_foot {
        let scale = match b.role {
            Role::Parked(..) => 0.32,
            _ if b.half.x > 0.7 => 1.,
            _ => 0.64,
        };
        impact
            .player
            .strongest(Hit::pedestrian(b.velocity, a.velocity, n, scale));
        pedestrian_contact(a, b, n, depth, scene);
        return true;
    }
    let a_share = a.influence() / (a.influence() + b.influence());
    let correction = n * (depth + 0.0008);
    let moved_a = a.push(correction * a_share, scene);
    let moved_b = b.push(-correction * if moved_a { 1. - a_share } else { 1. }, scene);
    if !moved_b && moved_a {
        a.push(correction * (1. - a_share), scene);
    }
    if speed > 0. {
        let bounce = if speed > 1.8 { 0.14 } else { 0. };
        let tangent = relative + n * speed;
        let friction = (tangent * 0.23).clamp_length_max(speed * 0.29);
        let dv = n * ((1. + bounce) * speed) - friction;
        let weight = if !moved_b {
            1.
        } else if !moved_a {
            0.
        } else {
            a_share
        };
        let normal_delta = speed * (1. + bounce);
        impact.occupant(a, normal_delta * weight, n);
        impact.occupant(b, normal_delta * (1. - weight), -n);
        a.impulse(n, dv * weight, point);
        b.impulse(-n, -dv * (1. - weight), point);
    }
    true
}

fn racks() -> &'static [Body] {
    static INITIAL: std::sync::OnceLock<Vec<Body>> = std::sync::OnceLock::new();
    INITIAL.get_or_init(|| {
        let mut bodies = Vec::new();
        for (row, &r) in parking::ROWS.iter().enumerate() {
            for slot in r.slots() {
                let bike = Bike { row, slot };
                let (p, yaw) = bike.pose();
                bodies.push(Body::new(
                    Role::Parked(bodies.len(), bike),
                    p,
                    yaw,
                    Some(VehicleKind::Bike),
                ));
            }
        }
        bodies
    })
}

#[derive(Default)]
pub(crate) struct Traffic {
    parked: Vec<Body>,
    lanes: Vec<Body>,
    pub(super) riders: std::cell::LazyCell<[RiderState; FIRST_CAR]>,
    active: Vec<Body>,
    nearby: Vec<Solid>,
}

impl Traffic {
    fn slots(&self) -> &[Body] {
        if self.parked.is_empty() {
            racks()
        } else {
            &self.parked
        }
    }
    pub(super) fn parked(&self) -> impl Iterator<Item = (Bike, Vec2, f32)> + '_ {
        self.slots().iter().map(|b| {
            let Role::Parked(_, bike) = b.role else {
                unreachable!()
            };
            (bike, b.p, b.yaw)
        })
    }
    pub(super) fn nearest(&self, p: Vec2) -> Option<Bike> {
        if self.parked.is_empty() {
            return parking::nearest(p);
        }
        let mut best = None;
        let mut d = 2.15 * 2.15;
        for (bike, at, _) in self.parked() {
            let distance = p.distance_squared(at);
            if distance < d {
                best = Some(bike);
                d = distance;
            }
        }
        best
    }
    pub(super) fn heading(&self, id: Bike) -> f32 {
        self.parked()
            .find(|(i, _, _)| *i == id)
            .map_or_else(|| id.pose().1, |(_, _, a)| a)
    }
    pub(super) fn check_out(&mut self, bike: Bike) {
        if let Some(body) = self
            .parked
            .iter_mut()
            .find(|b| matches!(b.role,Role::Parked(_,id) if id==bike))
            && let Role::Parked(index, _) = body.role
        {
            *body = racks()[index];
        }
    }
    fn lane(&self, i: usize, t: f32) -> Body {
        self.lanes
            .get(i)
            .copied()
            .unwrap_or_else(|| Body::lane(i, t))
    }
    pub(super) fn pose(&self, i: usize, t: f32) -> (Vec2, f32, bool, f32, bool) {
        let b = self.lane(i, t);
        (b.p, b.yaw, b.waiting, b.spin, b.brake > 0.)
    }
}

pub(crate) struct Frame {
    p: Vec2,
    h: f32,
    yaw: f32,
    time: f32,
    patrol: Vec<(usize, Vec2, f32)>,
}
impl Frame {
    pub(crate) fn capture(g: &Game) -> Self {
        Self {
            p: g.p,
            h: g.h,
            yaw: g.face,
            time: g.time,
            patrol: g
                .pursuit
                .iter()
                .flat_map(incident::Pursuit::team)
                .filter_map(|p| p.car_pose())
                .collect(),
        }
    }
}

impl Game {
    pub(crate) fn traffic_room(&self, car: bool, taking: Option<Bike>) -> bool {
        if self.race.active {
            return true;
        }
        let yaw = if car || self.eye_view() {
            self.yaw
        } else {
            self.face
        };
        let kind = if car {
            VehicleKind::Car
        } else {
            VehicleKind::Bike
        };
        let player = Body::new(Role::Player, self.p, yaw, Some(kind));
        let near = |b: &Body| player.obstacle(*b).is_none();
        let racks_clear = self.traffic.slots().iter().all(|b| {
            matches!(b.role,Role::Parked(_,id) if taking==Some(id) || self.borrowed==Some(id))
                || near(b)
        });
        if !racks_clear || !self.campus_npcs() {
            return racks_clear;
        }
        (0..LANES).all(|i| near(&self.traffic.lane(i, self.time)))
            && self
                .pursuit
                .iter()
                .flat_map(incident::Pursuit::team)
                .filter_map(|p| p.car_pose())
                .all(|(id, p, a)| near(&Body::new(Role::Cruiser(id), p, a, Some(VehicleKind::Car))))
    }

    pub(crate) fn step_traffic(&mut self, scene: &Scene, from: Frame, dt: f32) {
        if dt <= 0. || self.race.active {
            return;
        }
        let mut active = std::mem::take(&mut self.traffic.active);
        active.clear();
        // Fast travel is a discontinuity. A dodge, a rotating bumper and a
        // reversing car are all swept, including on a 100 ms simulation tick.
        let teleported = from.p.distance(self.p) > dt * 52. + 2.2 || (self.h - from.h).abs() > 2.;
        let start = if teleported { self.p } else { from.p };
        let velocity = (self.p - start) / dt;
        let kind = self
            .vehicle_action
            .filter(|a| a.entering)
            .map(|a| a.kind)
            .or_else(|| self.current_vehicle());
        let yaw = if teleported || kind.is_none() {
            self.face
        } else {
            from.yaw
        };
        let mut player = Body::new(Role::Player, start, yaw, kind);
        player.base = self.h;
        player.velocity = velocity;
        player.turn = angle(self.face - yaw) / dt;
        if kind.is_none() {
            player.height = self.motion.head_height();
            if self.motion.stance == traversal::Stance::Crawl {
                player.half = pt(0.25, 0.94);
            }
        }
        active.push(player);
        // Empty lanes must not fall back to synthetic poses during a library sortie.
        let populated = self.campus_npcs();
        if populated {
            if self.traffic.lanes.is_empty() {
                self.traffic.lanes = (0..LANES).map(|i| Body::lane(i, from.time)).collect();
            }
            for &body in &self.traffic.lanes {
                let mut b = body;
                b.prepare(dt);
                if let Role::Lane(i) = b.role
                    && i < FIRST_CAR
                    && self.traffic.riders[i].reaction.knocked()
                {
                    // No steering back toward the route without a rider.
                    b.turn = 0.;
                }
                active.push(b);
            }
            for (post, p, yaw) in self
                .pursuit
                .iter()
                .flat_map(incident::Pursuit::team)
                .filter_map(|g| g.car_pose())
            {
                let mut car = Body::new(Role::Cruiser(post), p, yaw, Some(VehicleKind::Car));
                if let Some(&(_, old, heading)) = from
                    .patrol
                    .iter()
                    .find(|(id, q, _)| *id == post && p.distance(*q) < dt * 40. + 0.1)
                {
                    car.p = old;
                    car.yaw = heading;
                    car.velocity = (p - old) / dt;
                    car.turn = angle(yaw - heading) / dt;
                }
                active.push(car);
            }
        }
        if self.traffic.parked.is_empty() {
            self.traffic.parked = racks().to_vec();
        }
        // A stationary row outside all swept paths needs no pair tests.
        for &bike in &self.traffic.parked {
            if let Role::Parked(_, id) = bike.role
                && Some(id) != self.borrowed
                && bike.moving()
            {
                active.push(bike);
            }
        }
        let moving = active.len();
        for &bike in &self.traffic.parked {
            if let Role::Parked(_, id) = bike.role
                && Some(id) != self.borrowed
                && !bike.moving()
                && active[..moving]
                    .iter()
                    .any(|b| b.p.distance_squared(bike.p) < 11. * 11.)
            {
                active.push(bike);
            }
        }
        for b in &mut active {
            b.start = b.p;
            if matches!(b.role, Role::Parked(..)) {
                b.prepare(dt);
            }
        }
        let mut impact = Impact {
            player: std::mem::take(&mut self.motion.wall_hit),
            ..Default::default()
        };
        let speed = active
            .iter()
            .map(|b| b.velocity.length() + b.turn.abs() * b.half.y)
            .fold(0., f32::max);
        let steps = (speed * dt / SWEEP).ceil().clamp(1., 96.) as usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            for b in &mut active {
                b.integrate(h, scene);
            }
            for _ in 0..6 {
                let mut touched = false;
                for j in 1..active.len() {
                    let (left, right) = active.split_at_mut(j);
                    let b = &mut right[0];
                    for a in left {
                        if a.p.distance_squared(b.p) > 5.1 * 5.1 {
                            continue;
                        }
                        if matches!(a.role, Role::Parked(..)) && !a.disturbed && !b.disturbed {
                            continue;
                        }
                        touched |= collide(a, b, scene, &mut impact);
                    }
                }
                if !touched {
                    break;
                }
            }
        }
        let player = active[0];
        if player.disturbed {
            self.p = player.p;
            if kind.is_some() || self.motion.grounded {
                self.h = traversal::vehicle_ground(self.p);
            }
            if kind.is_some() {
                self.face = player.yaw;
            }
            if impact.speed > 0. {
                self.velocity = player.velocity;
                self.motion.fx.hit(
                    xyz(impact.point, self.h + 0.59),
                    impact.normal,
                    impact.speed,
                );
            }
        }
        for mut b in active.iter().skip(1).copied() {
            b.base = traversal::vehicle_ground(b.p);
            match b.role {
                Role::Parked(j, _) => self.traffic.parked[j] = b,
                Role::Lane(i) => {
                    if !self.sightseeing()
                        && i < FIRST_CAR
                        && (b.p.distance_squared(self.p) < 76. * 76.
                            || self.traffic.riders[i].reaction.knocked())
                    {
                        let loss = self.traffic.riders[i].step(&mut b, impact.riders[i], scene, dt);
                        if loss > 0. {
                            self.combat_fx.number(b.p, b.base + 1.25, loss);
                        }
                    }
                    if self.traffic_walkers(scene, b.solid(), b.start, dt) {
                        b.brake = b.brake.max(0.85);
                        b.disturbed = true;
                    }
                    self.traffic.lanes[i] = b;
                }
                Role::Cruiser(id) => {
                    if b.disturbed
                        && let Some(p) = &mut self.pursuit
                    {
                        p.move_cruiser(id, b.p);
                    }
                }
                Role::Player => unreachable!(),
            }
        }
        if populated {
            // Walkers step aside using the same final positions as drawing and hits.
            let on_foot = (kind.is_none() && !self.event_active() && !self.motion.crash.knocked())
                .then_some((self.p, self.h + street::ground(self.p), self.face));
            let nearby = &mut self.traffic.nearby;
            nearby.clear();
            for b in active[..moving].iter().chain(&self.traffic.parked) {
                if b.p.distance_squared(self.p) > 81. * 81. {
                    continue;
                }
                match b.role {
                    Role::Player if kind.is_none() => continue,
                    Role::Parked(_, id) if self.borrowed == Some(id) => continue,
                    _ => nearby.push(b.solid()),
                }
            }
            self.crowd
                .yield_to_traffic(nearby, self.p, self.time, dt, &scene.walls);
            self.crowd
                .space_walkers(scene, &self.motion, nearby, on_foot, &self.raid);
        }
        self.traffic.active = active;
        if !teleported {
            let mut hit = impact.player;
            // The raid speed bonus should not multiply two-wheeler damage.
            if self.bike
                && self.mode == PlayMode::Invasion
                && !self.borrowed.is_some_and(Bike::pedal)
            {
                hit = Hit::seated(hit.speed / street::RAID_RIDE_MULT, hit.away, false);
            }
            self.receive_impact(hit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulate(g: &mut Game, scene: &Scene, dt: f32, d: Vec2) {
        let start = Frame::capture(g);
        g.time += dt;
        g.p += d;
        g.velocity = d / dt;
        g.step_traffic(scene, start, dt);
    }
    fn facing_car() -> Game {
        Game {
            p: pt(-439., 87.),
            face: -PI * 0.5,
            yaw: -PI * 0.5,
            ..Default::default()
        }
    }
    #[test]
    fn car_impact_is_one_injury_across_frame_rates_and_solver_iterations() {
        let scene = Scene::stage();
        for hz in [10, 30, 60, 144] {
            let mut g = facing_car();
            g.motion.grounded = true;
            let dt = 1. / hz as f32;
            for _ in 0..hz {
                g.motion.crash.step(dt);
                simulate(&mut g, &scene, dt, Vec2::ZERO);
            }
            assert!((g.health - 83.).abs() <= 1., "{hz} Hz: {}", g.health);
            assert!(g.pursuit.is_none() && !g.fell());
        }
    }

    #[test]
    fn hard_stop_charges_normal_speed_once_and_keeps_the_rider_mounted() {
        let scene = Scene::stage();
        let mut g = Game {
            p: pt(-439., 87.),
            bike: true,
            velocity: pt(0., -10.),
            ..Default::default()
        };
        let fence = Solid::new(g.p - Vec2::Y * 1.15, 0., pt(5., 0.1), 0., 2.);
        g.motion.solids.push(fence);
        let frame = Frame::capture(&g);
        g.vehicle_step(0.06);
        assert!(g.motion.wall_hit.heavy());
        g.step_traffic(&scene, frame, 0.06);
        assert_eq!(g.health, 100. - Hit::seated(10., Vec2::Y, false).damage);
        assert!(g.bike && !g.fell() && !g.motion.crash.knocked());
        assert_eq!(g.motion.wall_hit.damage, 0.);
        g.motion.crash.step(0.10);
        assert!(g.motion.crash.lean(g.face).x > 0.);
    }

    #[test]
    fn mass_transfer_injures_rider_but_a_light_bike_does_not_crush_a_driver() {
        let s = Scene::stage();
        let mut car = Body::new(Role::Player, pt(-1.28, 0.), 0., Some(VehicleKind::Car));
        let mut bike = Body::new(Role::Lane(0), Vec2::ZERO, 0., Some(VehicleKind::Bike));
        let mut impact = Impact::default();
        car.velocity = pt(10., 0.);
        assert!(collide(&mut car, &mut bike, &s, &mut impact));
        assert_eq!(impact.player.damage, 0.);
        let hit = impact.riders[0];
        let mut rider = RiderState::default();
        assert!(rider.step(&mut bike, hit, &s, 0.01) >= 23.);
        assert!(rider.reaction.knocked() && bike.brake > 0.);
        assert!(rider.spill.is_some() && bike.velocity.length() < 2.51);
        assert!(rider.landing.distance(bike.p) < 1.2);
        assert_eq!(rider.step(&mut bike, hit, &s, 0.1), 0.);
        rider.step(&mut bike, Hit::default(), &s, 2.);
        assert!(!rider.reaction.knocked());
        rider.step(&mut bike, Hit::seated(24., Vec2::X, false), &s, 0.1);
        rider.step(&mut bike, Hit::default(), &s, 3.);
        assert!(rider.reaction.fatal && rider.reaction.knocked());
        assert_eq!(rider.lost, 100.);
        let resting = rider.pose(bike.p, bike.yaw);
        assert_eq!(resting, (rider.landing, bike.yaw));
        assert_eq!(rider.pose(bike.p + Vec2::Y, bike.yaw + 1.2), resting);
    }

    #[test]
    fn lab_drive_leaves_room_for_bikes_beside_cars() {
        let bike = Body::lane(5, 0.).half.x;
        let car = Body::lane(FIRST_CAR + 1, 0.).half.x;
        for z in 87..=322 {
            let z = z as f32;
            for sign in [-1., 1.] {
                let along = |(a, b): (Vec2, Vec2)| {
                    if (b.y - a.y).signum() == sign {
                        (z - a.y).abs()
                    } else {
                        a.distance(b) + (z - b.y).abs()
                    }
                };
                let (a, b, _) = CARS[1];
                let rider = bike_lane(5, along(RIDES[5])).0;
                let driver = car_lane(1, along((a, b))).0;
                assert!((rider.y - z).abs() < 0.01 && (driver.y - z).abs() < 0.01);
                assert!((254. - driver.x) * sign > car + 0.1);
                assert!((driver.x - rider.x) * sign > car + bike + 0.1);
                assert!((254. - rider.x) * sign + bike + 0.1 < campus::LAB_DRIVE * 0.5);
            }
        }
    }

    fn assert_no_daily_actors(g: &mut Game, scene: &Scene) {
        assert!(!g.campus_npcs());
        g.nearby_solids(scene);
        assert!(g.motion.pedestrians.is_empty());
        assert!(g.raid.support_positions().next().is_none());
        g.step_people(0.05, scene);
        let mut view = Scene::stage();
        g.draw_people(&mut view, g.p, |_| panic!("unexpected pedestrian"));
        // The empty lane fallback can synthesize a pose without a simulation
        // tick. Probe the delivery rider and car locations before the first tick.
        for i in 0..LANES {
            let at = Body::lane(i, g.time).p;
            let mut expected = Scene::stage();
            if !g.race.active {
                parking::parked(&mut expected, g, at);
            }
            let mut actual = Scene::stage();
            draw_traffic(&mut actual, g, at, at + Vec2::X * 8., 0.16);
            let vertices = |s: &Scene| s.parts.iter().map(|m| m.vertices.len()).sum::<usize>();
            assert_eq!(vertices(&actual), vertices(&expected));
        }
        assert!(std::cell::LazyCell::get(&g.crowd).is_none());
        assert!(std::cell::LazyCell::get(&g.traffic.riders).is_none());
        assert!(g.traffic.lanes.is_empty() && g.traffic.nearby.is_empty());
        assert!(
            g.traffic
                .active
                .iter()
                .all(|b| matches!(b.role, Role::Player | Role::Parked(..)))
        );
    }

    #[test]
    fn library_guard_keeps_every_drop_and_restart_clear_after_daily_traffic() {
        let scene = world();
        let mut g = facing_car();
        let mut actors = Scene::render_only();
        for relaxed in [false, true] {
            for drop in 0..invasion::DROP_NAMES.len() {
                simulate(&mut g, &scene, 0.05, Vec2::ZERO);
                assert_eq!(g.traffic.lanes.len(), LANES);
                // Reuse the renderer's transient mesh across the mode change.
                let car = g.traffic.lanes[FIRST_CAR].p;
                let old_car_visible = |s: &Scene| {
                    s.parts
                        .iter()
                        .flat_map(|m| &m.vertices)
                        .any(|v| v.position.xz().distance_squared(car) < 9.)
                };
                actors.reset_render(g.time);
                draw_traffic(&mut actors, &g, car, car + Vec2::Y * 8., 0.16);
                assert!(old_car_visible(&actors));
                for skip in [false, true] {
                    g.start_guard(drop, relaxed);
                    assert!(g.raid.dropping() && g.raid.defending());
                    assert_no_daily_actors(&mut g, &scene);
                    for frame in 0..150 {
                        g.step_insertion(1. / 30., &scene, skip);
                        if !g.raid.dropping() {
                            break;
                        }
                        if frame % 30 == 0 {
                            actors.reset_render(g.time);
                            crate::actors_into(&mut actors, &g, &g.camera(&scene.walls));
                            assert!(!old_car_visible(&actors));
                            assert_no_daily_actors(&mut g, &scene);
                        }
                    }
                    assert!(!g.raid.dropping());
                    simulate(&mut g, &scene, 0.05, Vec2::ZERO);
                    actors.reset_render(g.time);
                    crate::actors_into(&mut actors, &g, &g.camera(&scene.walls));
                    assert!(!old_car_visible(&actors));
                    assert_no_daily_actors(&mut g, &scene);
                }
                g.leave_extraction();
            }
        }
    }

    #[test]
    fn library_solo_landing_has_no_commuters_or_moving_traffic() {
        let scene = world();
        let mut g = facing_car();
        simulate(&mut g, &scene, 0.05, Vec2::ZERO);
        g.deploy(0);
        g.step_insertion(0.1, &scene, true);
        assert!(g.raid.extracting() && !g.raid.defending());
        g.nearby_solids(&scene);
        simulate(&mut g, &scene, 0.05, Vec2::ZERO);
        assert!(
            g.traffic.lanes.is_empty(),
            "loaded {} daily lanes",
            g.traffic.lanes.len()
        );
        assert_no_daily_actors(&mut g, &scene);
    }

    #[test]
    fn library_solo_does_not_spawn_campus_responders() {
        let mut g = Game::default();
        g.deploy(1);
        g.step_insertion(0.1, &world(), true);
        assert_eq!(g.raid.support_positions().count(), 0);
    }

    #[test]
    fn every_circuit_unloads_daily_actors_until_exit() {
        let scene = Scene::stage();
        let mut g = facing_car();
        for course in 0..crate::race::COURSES {
            simulate(&mut g, &scene, 0.05, Vec2::ZERO);
            assert_eq!(g.traffic.lanes.len(), LANES);
            assert!(std::cell::LazyCell::get(&g.crowd).is_some());
            g.start_circuit(course);
            assert!(g.driving && g.race.active);
            assert_no_daily_actors(&mut g, &scene);
            let p = parking::ROWS[9].center;
            let mut view = Scene::stage();
            draw_traffic(&mut view, &g, p, p - Vec2::X * 8., 0.16);
            assert!(view.parts.iter().all(|m| m.vertices.is_empty()));
            simulate(&mut g, &scene, 0.05, Vec2::ZERO);
            assert!(g.traffic.active.is_empty() && g.traffic.parked.is_empty());
            assert_no_daily_actors(&mut g, &scene);
            g.stop_race();
            assert!(g.campus_npcs());
        }
    }

    #[test]
    fn library_defense_clears_npcs_but_keeps_racks_and_restores_traffic_on_exit() {
        let scene = Scene::stage();
        let mut g = facing_car();
        simulate(&mut g, &scene, 0.05, Vec2::ZERO);
        assert_eq!(g.traffic.lanes.len(), LANES);
        g.deploy_defense(0);
        assert_no_daily_actors(&mut g, &scene);
        g.p = Body::lane(FIRST_CAR, g.time).p;
        g.h = 0.;
        assert!(g.traffic_room(false, None));
        let start = g.p;
        for _ in 0..20 {
            simulate(&mut g, &scene, 0.05, Vec2::ZERO);
            assert!(g.traffic.lanes.is_empty() && g.traffic.nearby.is_empty());
            assert!(
                g.traffic
                    .active
                    .iter()
                    .all(|b| matches!(b.role, Role::Player | Role::Parked(..)))
            );
        }
        assert_eq!(g.p, start);
        assert_no_daily_actors(&mut g, &scene);
        let (id, at, _) = g.traffic.parked().next().unwrap();
        g.p = at;
        assert_eq!(g.traffic.nearest(at), Some(id));
        assert!(!g.traffic_room(false, None));
        g.leave_extraction();
        assert!(g.campus_npcs());
        g.p = Body::lane(FIRST_CAR, g.time).p;
        assert!(!g.traffic_room(false, None));
        simulate(&mut g, &scene, 0.05, Vec2::ZERO);
        assert_eq!(g.traffic.lanes.len(), LANES);
        g.start_invasion(0);
        assert!(g.campus_npcs());
        simulate(&mut g, &scene, 0.05, Vec2::ZERO);
        assert_eq!(g.traffic.lanes.len(), LANES);
    }

    #[test]
    fn approaching_car_brakes_and_pushes_a_stationary_player_in_each_mode() {
        for mode in [PlayMode::Daily, PlayMode::Sightseeing, PlayMode::Invasion] {
            let mut g = Game {
                mode,
                ..facing_car()
            };
            let s = Scene::stage();
            let start = g.p;
            let mut braked = false;
            for _ in 0..17 {
                simulate(&mut g, &s, 0.05, Vec2::ZERO);
                let car = g.traffic.lanes[FIRST_CAR];
                braked |= car.brake > 0.;
                assert!(g.p.x - car.p.x > 2.33, "{:?} {:?}", g.p, car.p);
            }
            assert!(braked && g.p.x > start.x + 0.1);
        }
    }

    #[test]
    fn head_on_and_reverse_impacts_cannot_swap_sides_at_low_frame_rates() {
        let s = Scene::stage();
        for hz in [10, 30, 60, 144] {
            for reverse in [false, true] {
                let mut g = Game {
                    driving: true,
                    ..facing_car()
                };
                if reverse {
                    g.face += PI;
                }
                let dt = 1. / hz as f32;
                let mut v = -Vec2::X * 29.;
                for _ in 0..hz / 3 {
                    simulate(&mut g, &s, dt, v * dt);
                    v = g.velocity;
                    let other = g.traffic.lanes[FIRST_CAR];
                    assert!(g.p.x - other.p.x > 4.09, "{hz}: {:?} {:?}", g.p, other.p);
                }
                assert!(v.x > -16. && g.traffic.lanes[FIRST_CAR].p.x < -444.);
            }
        }
    }

    #[test]
    fn pedestrians_cannot_kick_a_bike_free_at_any_frame_rate() {
        let s = Scene::stage();
        let id = Bike { row: 40, slot: 0 };
        let (p, yaw) = id.pose();
        for hz in [10, 30, 60, 144] {
            for crawl in [false, true] {
                let mut g = Game {
                    p: p + Vec2::Y * 2.35,
                    ..Default::default()
                };
                if crawl {
                    g.motion.stance = traversal::Stance::Crawl;
                }
                let dt = 1. / hz as f32;
                for _ in 0..hz / 2 {
                    simulate(&mut g, &s, dt, -Vec2::Y * dt * 15.);
                    let b = g
                        .traffic
                        .parked
                        .iter()
                        .find(|b| matches!(b.role,Role::Parked(_,i) if i==id))
                        .unwrap();
                    assert_eq!((b.p, b.yaw, b.velocity, b.turn), (p, yaw, Vec2::ZERO, 0.));
                    assert!(!b.disturbed);
                    assert!(g.p.y > p.y + 1.1);
                }
            }
        }
    }

    #[test]
    fn walking_or_crawling_never_moves_a_stopped_vehicle_even_if_pinned() {
        let mut s = Scene::stage();
        for (role, kind) in [
            (
                Role::Parked(0, Bike { row: 40, slot: 0 }),
                VehicleKind::Bike,
            ),
            (Role::Lane(0), VehicleKind::Bike),
            (Role::Lane(FIRST_CAR), VehicleKind::Car),
            (Role::Cruiser(0), VehicleKind::Car),
        ] {
            let original = Body::new(role, Vec2::ZERO, 0., Some(kind));
            for crawl in [false, true] {
                let p = pt(-original.half.x - 0.18, 0.23);
                let mut a = Body::new(Role::Player, p, 0., None);
                if crawl {
                    a.half = pt(0.25, 0.94);
                }
                a.velocity = pt(19., 3.);
                for pinned in [false, true] {
                    let mut b = original;
                    let mut person = a;
                    let solids = s.solids.as_mut().unwrap();
                    solids.clear();
                    if pinned {
                        solids.push(Solid::new(p - Vec2::X * 0.36, 0., pt(0.1, 5.), 0., 3.));
                    }
                    assert!(collide(&mut b, &mut person, &s, &mut Impact::default()));
                    assert_eq!(
                        (b.p, b.yaw, b.velocity, b.turn, b.brake),
                        (Vec2::ZERO, 0., Vec2::ZERO, 0., 0.)
                    );
                    assert!(!b.disturbed);
                    assert!(person.velocity.x <= 0.);
                    if !pinned {
                        assert!(person.obstacle(b).is_none());
                    }
                }
            }
        }
    }

    #[test]
    fn only_incoming_vehicle_speed_contributes_to_braking() {
        let s = Scene::stage();
        for v in [0., 6., 22.] {
            let mut a = Body::new(Role::Player, pt(-0.53, 0.), 0., None);
            let mut b = Body::new(Role::Lane(0), Vec2::ZERO, 0., Some(VehicleKind::Bike));
            a.velocity = pt(v, 2.);
            b.velocity = pt(-3., 1.);
            assert!(collide(&mut a, &mut b, &s, &mut Impact::default()));
            assert_eq!(b.p, Vec2::ZERO);
            assert!(b.velocity.distance(Vec2::Y) < 0.001 && b.brake > 0.);
            assert!(a.velocity.distance(pt(-3., 2.)) < 0.001);
        }
    }

    #[test]
    fn all_driven_vehicles_transfer_motion_to_parked_bikes() {
        let scene = Scene::stage();
        for kind in [VehicleKind::Bike, VehicleKind::Scooter, VehicleKind::Car] {
            let mut a = Body::new(Role::Player, Vec2::ZERO, 0., Some(kind));
            let mut b = Body::new(
                Role::Parked(0, Bike { row: 40, slot: 0 }),
                Vec2::ZERO,
                0.,
                Some(VehicleKind::Bike),
            );
            a.p = pt(0.16, a.half.y + b.half.y - 0.05);
            a.velocity = pt(0., -5.);
            assert!(collide(&mut a, &mut b, &scene, &mut Impact::default()));
            assert!(b.disturbed && b.velocity.y < -1. && b.p.y < 0.);
            assert!(a.velocity.y > -5.);
            assert!(a.obstacle(b).is_none());
        }
    }

    #[test]
    fn occupied_bay_moves_and_settles_with_its_pick_point_but_not_its_paint() {
        let s = Scene::stage();
        let bike = Bike { row: 40, slot: 0 };
        let at = bike.pose().0;
        let mut g = Game {
            bike: true,
            p: at + Vec2::Y * 2.35,
            ..Default::default()
        };
        simulate(&mut g, &s, 0.1, -Vec2::Y * 1.6);
        let find = |g: &Game| g.traffic.parked().find(|(i, _, _)| *i == bike).unwrap().1;
        let first = find(&g);
        assert!(first.y < at.y - 0.35 && g.velocity.y > -16.);
        assert!(g.p.y - first.y > 1.82);
        for _ in 0..50 {
            simulate(&mut g, &s, 0.05, Vec2::ZERO);
        }
        let end = find(&g);
        assert!(end.y < first.y - 0.2);
        assert_eq!(g.traffic.nearest(end), Some(bike));
        assert_eq!(bike.pose().0, at);
        simulate(&mut g, &s, 0.05, Vec2::ZERO);
        assert!(find(&g).distance(end) < 0.002);
        g.bike = false;
        g.p = end;
        g.campus_action(&s);
        assert_eq!(g.borrowed, Some(bike));
        assert_eq!(find(&g), at);
    }

    #[test]
    fn borrowed_slot_is_empty_and_real_gaps_are_passable() {
        let scene = Scene::stage();
        let mut g = Game::default();
        let bike = Bike { row: 40, slot: 5 };
        let (p, _) = bike.pose();
        g.p = p;
        assert!(!g.traffic_room(true, None));
        assert!(!g.traffic_room(false, None));
        g.borrowed = Some(bike);
        g.bike = true;
        assert!(g.traffic_room(false, None));
        g.p += Vec2::Y * 1.5;
        for _ in 0..4 {
            simulate(&mut g, &scene, 0.1, -Vec2::Y * 0.75);
        }
        assert!(g.p.y < p.y - 1.49);
        g.borrowed = None;
        g.bike = false;
        let gap = parking::ROWS[2].position(5);
        g.p = gap + Vec2::Y * 1.6;
        for _ in 0..4 {
            simulate(&mut g, &scene, 0.1, -Vec2::Y * 0.8);
        }
        assert!(g.p.y < gap.y - 1.59);
    }

    #[test]
    fn glancing_blows_preserve_tangent_and_vertical_separation() {
        let scene = Scene::stage();
        let mut a = Body::new(Role::Player, pt(1.2, 0.), 0., None);
        let mut b = Body::new(Role::Lane(9), Vec2::ZERO, 0., Some(VehicleKind::Car));
        a.velocity = pt(-3., 4.);
        a.base = 1.6;
        assert!(!collide(&mut a, &mut b, &scene, &mut Impact::default()));
        a.base = 0.;
        assert!(collide(&mut a, &mut b, &scene, &mut Impact::default()));
        assert!(a.velocity.x >= 0. && a.velocity.y > 3.);
        assert!(a.obstacle(b).is_none());
    }

    #[test]
    fn parked_bikes_transfer_impulses_but_do_not_pass_through_walls() {
        let mut scene = Scene::stage();
        let bike = Bike { row: 40, slot: 4 };
        let mut a = Body::new(Role::Player, pt(-0.55, 0.), 0., None);
        let mut b = Body::new(
            Role::Parked(0, bike),
            Vec2::ZERO,
            0.,
            Some(VehicleKind::Bike),
        );
        let wall = Solid::new(pt(0.39, 0.), 0., pt(0.1, 6.), 0., 3.);
        scene.solids.as_mut().unwrap().push(wall);
        a.velocity = pt(7., 0.);
        assert!(collide(&mut a, &mut b, &scene, &mut Impact::default()));
        assert!(b.p.x <= 0.01 && a.p.x <= -0.61);
        assert!(a.velocity.x <= 0.);
        assert!(overlap(wall, b.solid()).is_none());
    }
}
