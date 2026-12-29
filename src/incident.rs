//! Fictional campus events. Timing uses simulation seconds.
use super::*;
use street::{POSTS, door, mark, pose};
pub const GUARD: u32 = 0x273b4d;
pub const POLICE: u32 = 0x17305b;
mod faculty;
const FACULTY_START: usize = 93 + life::LOCALS;
const COUNT: usize = FACULTY_START + faculty::TOTAL;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weapon {
    #[default]
    Fist,
    Stick,
    Stone,
}
#[derive(Clone, Copy)]
struct BloodBurst {
    p: Vec3,
    normal: Vec2,
    age: f32,
    seed: u32,
    amount: f32,
}
#[derive(Clone, Copy)]
struct DamageNumber {
    p: Vec3,
    amount: f32,
    age: f32,
}
#[derive(Default)]
pub struct CombatFx {
    bursts: Vec<BloodBurst>,
    numbers: Vec<DamageNumber>,
    sequence: u32,
}
impl CombatFx {
    pub fn step(&mut self, dt: f32) {
        for burst in &mut self.bursts {
            burst.age += dt;
        }
        for number in &mut self.numbers {
            number.age += dt;
        }
        self.bursts.retain(|b| b.age < 0.82);
        self.numbers.retain(|n| n.age < 1.05);
    }
    pub fn damage(&mut self, p: Vec2, height: f32, amount: f32, normal: Vec2) {
        self.sequence = self.sequence.wrapping_add(1);
        self.bursts.push(BloodBurst {
            p: xyz(p, height),
            normal: normal.normalize_or_zero(),
            age: 0.,
            seed: self.sequence,
            amount,
        });
        self.numbers.push(DamageNumber {
            p: xyz(p, height + 0.42),
            amount,
            age: 0.,
        });
    }
    pub fn draw_world(&self, s: &mut Scene) {
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        for burst in &self.bursts {
            let t = burst.age;
            let fade = (1. - t / 0.82).clamp(0., 1.);
            let amount = (burst.amount / 24.).clamp(0.45, 1.35);
            for i in 0..24 {
                let seed = burst.seed as f32 * 0.731 + i as f32 * 17.17;
                let unit = (seed.sin() * 43_758.547).fract().abs();
                let side = (seed.cos() * 24_634.635).fract();
                let tangent = burst.normal.perp();
                let velocity = burst.normal * (1.1 + unit * 2.2) * amount
                    + tangent * side * 2.4
                    + Vec2::Y * 0.;
                let q = burst.p
                    + xyz(velocity * t, (0.8 + unit * 2.3) * t - 4.2 * t * t)
                    + Vec3::Y * 0.03;
                if q.y < burst.p.y - 0.04 {
                    continue;
                }
                let radius = (0.012 + 0.022 * unit) * fade.sqrt();
                s.ball(
                    q,
                    Vec3::splat(radius),
                    if i % 5 == 0 { 0x8f1426 } else { 0xc32639 },
                );
            }
        }
    }
    pub fn draw_ui(&self, font: &Font, cam: &Camera3D) {
        let matrix = cam.matrix();
        for number in &self.numbers {
            let p = matrix.project_point3(number.p + Vec3::Y * number.age * 0.72);
            if !(-1. ..=1.).contains(&p.z) {
                continue;
            }
            let x = (p.x * 0.5 + 0.5) * screen_width();
            let y = (1. - (p.y * 0.5 + 0.5)) * screen_height();
            if !(-32. ..=screen_width() + 32.).contains(&x)
                || !(-32. ..=screen_height() + 32.).contains(&y)
            {
                continue;
            }
            let fade = (1. - number.age / 1.05).clamp(0., 1.);
            label(
                font,
                &format!("-{}", number.amount.round() as i32),
                x,
                y,
                18,
                Color::new(1., 0.24, 0.26, fade),
                true,
            );
        }
    }
}
impl Weapon {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fist => "拳头",
            Self::Stick => "木棍",
            Self::Stone => "石子",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Fist => Self::Stick,
            Self::Stick => Self::Stone,
            Self::Stone => Self::Fist,
        }
    }
    pub fn range(self) -> f32 {
        match self {
            Self::Fist => 1.1,
            Self::Stick => 1.75,
            Self::Stone => 8.5,
        }
    }
    fn player_reach(self) -> f32 {
        match self {
            Self::Fist => 1.85,
            Self::Stick => 2.45,
            Self::Stone => self.range(),
        }
    }
    pub fn impact(self) -> f32 {
        match self {
            Self::Fist => 0.40,
            Self::Stick => 0.46,
            Self::Stone => 0.51,
        }
    }
    fn reaction(self) -> f32 {
        match self {
            Self::Fist => 0.8,
            Self::Stick => 1.,
            Self::Stone => 0.72,
        }
    }
    fn stun(self) -> f32 {
        match self {
            Self::Fist => 0.38,
            Self::Stick => 0.85,
            Self::Stone => 0.55,
        }
    }
    fn damage(self) -> f32 {
        match self {
            Self::Fist => 15.,
            Self::Stick => 24.,
            Self::Stone => 12.,
        }
    }
}

pub const SWING_TIME: f32 = 0.58;

pub(super) fn counter_pose(remaining: f32) -> (f32, f32) {
    let t = crowd::COUNTER_TIME - remaining;
    let load = traversal::ease(t / 0.17) * traversal::ease((0.30 - t) / 0.13);
    let extend = traversal::ease((t - 0.17) / 0.13) * traversal::ease(remaining / 0.26);
    (load, extend)
}
const GUARD_RADIUS: f32 = 0.25;

// Bend the elbow and slide the grip forward for a shorter swing at close range.
fn close_grip(distance: f32) -> f32 {
    (1.78 - distance).clamp(0., 0.52)
}

fn floor(p: Vec2) -> f32 {
    traversal::surface_height(p, 99.) + street::ground(p)
}

#[cfg(pro_edition)]
fn segment_hits_cylinder(
    a: Vec3,
    b: Vec3,
    center_xz: Vec2,
    base_y: f32,
    top_y: f32,
    radius: f32,
) -> Option<Vec3> {
    let ab_xz = b.xz() - a.xz();
    let len_sq = ab_xz.length_squared();
    let t = if len_sq > 1e-6 {
        ((center_xz - a.xz()).dot(ab_xz) / len_sq).clamp(0., 1.)
    } else {
        1.0
    };
    let q = a.lerp(b, t);
    (q.xz().distance(center_xz) <= radius && q.y >= base_y && q.y <= top_y).then_some(q)
}

#[cfg(pro_edition)]
#[allow(clippy::too_many_arguments)]
fn ray_hits_cylinder_fp(
    ray_o: Vec3,
    ray_d: Vec3,
    min_t: f32,
    max_t: f32,
    center_xz: Vec2,
    base_y: f32,
    top_y: f32,
    radius: f32,
) -> Option<(f32, Vec3)> {
    let ox = ray_o.x - center_xz.x;
    let oz = ray_o.z - center_xz.y;
    let dx = ray_d.x;
    let dz = ray_d.z;
    let a = dx * dx + dz * dz;
    let (mut t0, mut t1) = if a > 1e-6 {
        let b = ox * dx + oz * dz;
        let c = ox * ox + oz * oz - radius * radius;
        let disc = b * b - a * c;
        if disc < 0. {
            return None;
        }
        let s = disc.sqrt();
        ((-b - s) / a, (-b + s) / a)
    } else if ox * ox + oz * oz <= radius * radius {
        (min_t, max_t)
    } else {
        return None;
    };
    if ray_d.y.abs() > 1e-6 {
        let ty0 = (base_y - ray_o.y) / ray_d.y;
        let ty1 = (top_y - ray_o.y) / ray_d.y;
        t0 = t0.max(ty0.min(ty1));
        t1 = t1.min(ty0.max(ty1));
    } else if ray_o.y < base_y || ray_o.y > top_y {
        return None;
    }
    let lo = t0.max(min_t);
    let hi = t1.min(max_t);
    if lo > hi {
        return None;
    }
    let t_aim = (lo + hi) * 0.5;
    Some((t_aim, ray_o + ray_d * t_aim))
}

// The broad map protects building envelopes. Local, oriented colliders
// also catch glass, fences and doors which have no map footprint.
#[derive(Clone, Copy)]
struct ContactSpace<'a> {
    walls: &'a [Block],
    solids: &'a [traversal::Solid],
    feet: f32,
}
impl ContactSpace<'_> {
    fn reachable(self, from: Vec2, to: Vec2) -> bool {
        let ground = floor(to);
        (self.feet - ground).abs() <= 1.05
            && clear_segment(self.walls, from, to, 0.035)
            && !self
                .solids
                .iter()
                .any(|s| s.between(from, to, self.feet.max(ground)))
    }
    fn obstructed(self, p: Vec2) -> bool {
        let height = floor(p);
        self.solids
            .iter()
            .any(|b| b.overlaps(p, GUARD_RADIUS, height + 0.25, height + 1.82))
    }
    fn aimed(self, from: Vec2, face: f32, to: Vec2, weapon: Weapon) -> bool {
        let delta = to - from;
        let cone = match weapon {
            Weapon::Fist => 0.65,
            Weapon::Stick => 0.18,
            Weapon::Stone => 0.80,
        };
        delta.length_squared() <= weapon.range().powi(2)
            && delta.dot(dir(face)) >= delta.length() * cone
            && self.reachable(from, to)
    }
    fn player_melee_aimed(
        self,
        from: Vec2,
        aim_yaw: f32,
        live_yaw: f32,
        face: f32,
        to: Vec2,
        weapon: Weapon,
    ) -> bool {
        if weapon == Weapon::Stone {
            return self.aimed(from, aim_yaw, to, weapon);
        }
        let delta = to - from;
        let dist_sq = delta.length_squared();
        let reach = weapon.player_reach();
        if dist_sq > reach * reach || !self.reachable(from, to) {
            return false;
        }
        let dist = dist_sq.sqrt();
        if dist < 0.35 {
            return true;
        }
        let cone = match weapon {
            Weapon::Fist => 0.15,
            Weapon::Stick => -0.10,
            Weapon::Stone => 0.80,
        };
        let n = delta / dist;
        let aligned = |yaw: f32| n.dot(dir(yaw)) >= cone;
        aligned(aim_yaw) || aligned(live_yaw) || (dist <= 1.15 && n.dot(dir(face)) >= -0.05)
    }
}

mod patrol;
mod response;

pub struct Pursuit {
    backup: Vec<Pursuit>,
    radioed: bool,
    tier: u8,
    elevation: Option<f32>,
    ledge: Vec2,
    roof: f32,
    aim_time: f32,
    flash: f32,
    shot_target: Vec3,
    post: usize,
    pub guard: Vec2,
    way: Vec<Vec2>,
    next: usize,
    repath: f32,
    last_target: Vec2,
    pub caught: f32,
    pub health: f32,
    cruiser: Option<patrol::Cruiser>,
    summon_cd: f32,
    summon_notice: bool,
    pub armed: bool,
    shot: bool,
    return_fire: bool,
    stun: f32,
    guard_attack: f32,
    guard_attack_hit: bool,
    attack_cooldown: f32,
    hit_flash: f32,
    recoil: Vec2,
    inset: f32,
    heading: f32,
    stride: f32,
    run: f32,
    closest: f32,
    escape: f32,
    hidden: f32,
}
impl Pursuit {
    pub fn new(player: Vec2, w: &[Block]) -> Self {
        let post = (0..POSTS.len())
            .min_by(|&a, &b| {
                door(a)
                    .distance_squared(player)
                    .total_cmp(&door(b).distance_squared(player))
            })
            .unwrap();
        Self::dispatch(post, player, w)
    }
    fn dispatch(post: usize, player: Vec2, w: &[Block]) -> Self {
        // The kiosk interior is deliberately solid for navigation.
        let guard = door(post);
        let mut chase = Self {
            backup: Vec::new(),
            radioed: false,
            tier: 0,
            elevation: None,
            ledge: guard,
            roof: 0.,
            aim_time: 0.,
            flash: 0.,
            shot_target: Vec3::ZERO,
            post,
            guard,
            way: Vec::new(),
            next: 0,
            repath: 0.,
            last_target: player,
            caught: 0.,
            health: 100.,
            cruiser: None,
            summon_cd: 0.0,
            summon_notice: false,
            armed: false,
            shot: false,
            return_fire: false,
            stun: 0.,
            guard_attack: 0.,
            guard_attack_hit: false,
            attack_cooldown: 0.,
            hit_flash: 0.,
            recoil: Vec2::ZERO,
            inset: 0.,
            heading: PI,
            stride: 0.,
            run: 0.,
            closest: guard.distance(player),
            escape: 0.,
            hidden: 0.,
        };
        chase.plan(w, player, Vec2::ZERO);
        chase
    }
    fn plan(&mut self, w: &[Block], player: Vec2, velocity: Vec2) {
        let lead =
            velocity.clamp_length_max(7.7) * (self.guard.distance(player) / 10.).clamp(0., 0.62);
        let ahead = (player + lead).clamp(pt(-608., -778.), pt(608., 778.));
        let target = if clear_segment(w, player, ahead, GUARD_RADIUS) {
            ahead
        } else {
            player
        };
        self.repath = 0.26;
        if self.next < self.way.len()
            && target.distance(self.last_target) < 3.5
            && self.next + 1 < self.way.len()
        {
            return;
        }
        self.last_target = target;
        self.next = 0;
        self.way.clear();
        if !clear(w, target, GUARD_RADIUS) || !clear(w, self.guard, GUARD_RADIUS) {
            // A roof/interior may be inside the conservative map footprint.
            // Wait at the last reachable point instead of searching every frame.
            self.repath = 0.65;
            return;
        }
        if clear_segment(w, self.guard, target, GUARD_RADIUS) {
            self.way.push(target);
            return;
        }
        let path = route(w, self.guard, target, GUARD_RADIUS);
        // The map returns a straight indicator if its grid has no path.
        // Never walk along such an indicator through an obstacle.
        if path.len() > 2 {
            self.way = path;
            self.next = 1;
        } else {
            self.repath = 0.7;
        }
    }
    fn detour(&mut self, space: ContactSpace, player: Vec2) {
        // Promote nearby physical barriers missing from the map to temporary
        // footprints only after contact. This also handles movable doors.
        let mut obstacles = Scene::default();
        for b in space.solids {
            let h = floor(b.p);
            if b.top > h + 0.25 && b.base < h + 1.82 {
                b.guard_wall(&mut obstacles);
            }
        }
        obstacles
            .walls
            .retain(|b| !b.hit(self.guard, GUARD_RADIUS) && !b.hit(player, GUARD_RADIUS));
        obstacles.walls.extend_from_slice(space.walls);
        self.next = self.way.len();
        self.plan(&obstacles.walls, player, Vec2::ZERO);
        self.repath = 0.65;
    }
    fn advance(&mut self, mut dist: f32, w: &[Block]) {
        while dist > 0. && self.next < self.way.len() {
            let delta = self.way[self.next] - self.guard;
            let length = delta.length();
            let step = delta.clamp_length_max(dist);
            let moved = slide(w, self.guard, step, GUARD_RADIUS);
            let blocked = moved.distance(self.guard + step) > 0.0002;
            self.guard = moved;
            if blocked {
                self.repath = 0.14;
                self.next = self.way.len();
                break;
            }
            if length > dist {
                break;
            }
            dist -= length;
            self.next += 1;
        }
    }
    fn step(
        &mut self,
        dt: f32,
        player: Vec2,
        velocity: Vec2,
        space: ContactSpace,
        vehicle: Option<VehicleKind>,
        health: &mut f32,
    ) {
        if self.caught > 0. {
            self.caught += dt;
            return;
        }
        let in_vehicle = vehicle.is_some();
        let speed = velocity.length();
        // A fast-moving vehicle (> ~8 m/s) can still outrun a guard on foot,
        // while stopped, turning, or low-speed vehicles can be intercepted at the door/bars.
        let grasp_speed = self.foot_speed() + if self.armed { 2.8 } else { 2.5 };
        let within_grasp = !in_vehicle || speed <= grasp_speed;
        let grab_dist = match vehicle {
            Some(VehicleKind::Car) => 2.55,
            Some(VehicleKind::Bike | VehicleKind::Scooter) => 1.80,
            None => 1.24,
        };
        self.flash = (self.flash - dt).max(0.);
        let flash = self.hit_flash;
        self.hit_flash = (flash - dt).max(0.);
        self.attack_cooldown = (self.attack_cooldown - dt).max(0.);
        self.summon_cd = (self.summon_cd - dt).max(0.);
        let old = self.guard;
        if self.stun > 0. {
            self.stun = (self.stun - dt).max(0.);
            if flash > 0. && self.elevation.is_none() {
                let shift = traversal::ease(flash / 0.18) - traversal::ease(self.hit_flash / 0.18);
                let next = slide(space.walls, self.guard, self.recoil * shift, GUARD_RADIUS);
                if !space.obstructed(next) && (floor(next) - floor(self.guard)).abs() < 0.23 {
                    self.guard = next;
                }
            }
        } else if self.guard_attack > 0. {
            self.guard_attack = (self.guard_attack - dt).max(0.);
            if !self.guard_attack_hit
                && self.guard_attack <= SWING_TIME * (1. - Weapon::Stick.impact())
            {
                self.guard_attack_hit = true;
                let delta = player - self.guard;
                if within_grasp
                    && delta.length() <= Weapon::Stick.range().max(grab_dist)
                    && delta.dot(dir(self.heading)) > delta.length() * 0.55
                    && self.can_reach(player, space)
                {
                    *health = (*health - 18.).max(0.);
                }
            }
            if self.guard_attack <= 0. {
                self.repath = 0.;
            }
        } else if self.health > 0. {
            self.repath -= dt;
            if self.repath <= 0. && self.elevation.is_none() {
                let goal = self.approach(player, space);
                self.plan(
                    space.walls,
                    goal,
                    if goal == player { velocity } else { Vec2::ZERO },
                );
                if self.guard.distance(goal) > 60. {
                    self.repath = 0.9;
                }
            }
            let climbing = self.climb(dt, player, space);
            if !climbing && !self.in_car() && self.try_summon_vehicle(player, in_vehicle, space) {
                self.summon_notice = true;
            }
            let distance = self.guard.distance(player);
            // Turn before striking instead of running straight through the
            // wind-up distance just because the player came from behind.
            if climbing {
                self.guard_attack = 0.;
            } else if self.in_car() {
                self.drive(dt, player, in_vehicle, space);
            } else if self.armed
                || distance > Weapon::Stick.range()
                || self.attack_cooldown > 0.
                || !self.can_reach(player, space)
            {
                let chase_speed = self.foot_speed();
                self.advance((dt * chase_speed).min(distance), space.walls);
                if self.guard != old
                    && distance < 18.
                    && space.obstructed(self.guard)
                    && !space.obstructed(old)
                {
                    self.guard = old;
                    self.detour(space, self.approach(player, space));
                }
            }
            let delta = if self.guard.distance(player) < 3. {
                player - self.guard
            } else {
                self.guard - old
            };
            if !self.in_car() && delta.length_squared() > 0.000001 {
                let turn = delta.x.atan2(-delta.y) - self.heading;
                self.heading += turn.sin().atan2(turn.cos()).clamp(-dt * 11., dt * 11.);
            }
        }
        // Being pushed back must not drive the forward running cycle.
        let travel = if flash > 0. || self.in_car() || old.distance(self.guard) > 1. {
            0.
        } else {
            old.distance(self.guard)
        };
        self.stride += travel * 2.86;
        let chase_speed = self.foot_speed();
        self.run += ((travel / (dt * chase_speed).max(0.0001)).min(1.) - self.run)
            * (1. - (-16. * dt).exp());
        let distance = self.guard.distance(player);
        self.closest = self.closest.min(distance);
        self.escape = if distance > 45. && distance > self.closest + 12. && speed > 0.5 {
            self.escape + dt
        } else {
            0.
        };
        self.fire_at(dt, player, space, health);
        if self.caught > 0. {
            return;
        }
        // A patrol car or police cruiser boxing in a slower vehicle forces an immediate pull-over.
        let cruiser_intercept = self.in_car()
            && in_vehicle
            && self.health > 0.
            && self.stun <= 0.
            && distance <= 4.4
            && speed <= if self.armed { 14.5 } else { 11.5 }
            && clear_segment(space.walls, player, self.guard, 0.035);
        if cruiser_intercept {
            self.caught = 0.001;
            return;
        }
        let can_reach_vehicle = in_vehicle
            && (space.feet - floor(self.guard)).abs() <= 1.45
            && clear_segment(space.walls, player, self.guard, 0.035);
        if within_grasp
            && self.health > 0.
            && self.stun <= 0.
            && distance <= Weapon::Stick.range().max(grab_dist)
            && (self.can_reach(player, space) || can_reach_vehicle)
        {
            if distance < grab_dist {
                self.caught = 0.001;
            } else if !self.armed
                && self.guard_attack <= 0.
                && self.attack_cooldown <= 0.
                && (player - self.guard).dot(dir(self.heading)) > 0.90 * distance
            {
                self.guard_attack = SWING_TIME;
                self.inset = close_grip(distance);
                self.guard_attack_hit = false;
                self.attack_cooldown = 1.12;
            }
        }
        if *health <= 0. {
            self.caught = 0.001;
        }
    }
    #[cfg(test)]
    fn strike(&mut self, player: Vec2, face: f32, weapon: Weapon, space: ContactSpace) -> bool {
        if self.caught > 0. || self.health <= 0. || !space.aimed(player, face, self.guard, weapon) {
            return false;
        }
        self.health = (self.health - weapon.damage()).max(0.);
        if self.armed {
            self.return_fire = true;
        }
        self.stun = if self.health <= 0. {
            2.4
        } else if self.armed {
            0.34
        } else {
            weapon.stun()
        };
        self.guard_attack = 0.;
        self.guard_attack_hit = false;
        self.repath = 0.;
        self.next = self.way.len();
        self.hit_flash = 0.18;
        self.recoil = (self.guard - player).normalize_or_zero()
            * if weapon == Weapon::Stick { 0.42 } else { 0.18 };
        true
    }
    fn apply_player_strike(&mut self, origin: Vec2, weapon: Weapon) -> bool {
        if self.caught > 0. || self.health <= 0. {
            return false;
        }
        self.health = (self.health - weapon.damage()).max(0.);
        if self.armed {
            self.return_fire = true;
        }
        self.stun = if self.health <= 0. {
            2.4
        } else if self.armed {
            0.34
        } else {
            weapon.stun()
        };
        self.guard_attack = 0.;
        self.guard_attack_hit = false;
        self.repath = 0.;
        self.next = self.way.len();
        self.hit_flash = 0.18;
        self.recoil = (self.guard - origin).normalize_or_zero()
            * if weapon == Weapon::Stick { 0.42 } else { 0.18 };
        true
    }
    #[cfg(pro_edition)]
    fn take_gunshot(&mut self, origin: Vec2, damage: f32, explosive: bool) -> bool {
        if self.caught > 0. || self.health <= 0. {
            return false;
        }
        self.health = (self.health - damage).max(0.);
        if self.armed {
            self.return_fire = true;
        }
        self.stun = if self.health <= 0. {
            2.4
        } else if explosive {
            0.95
        } else if self.armed {
            0.36
        } else {
            0.58
        };
        self.guard_attack = 0.;
        self.guard_attack_hit = false;
        self.repath = 0.;
        self.next = self.way.len();
        self.hit_flash = 0.18;
        self.recoil =
            (self.guard - origin).normalize_or_zero() * if explosive { 0.85 } else { 0.30 };
        true
    }
    fn foot_speed(&self) -> f32 {
        if self.armed {
            5.15 + self.tier as f32 * 0.8
        } else {
            3.85
        }
    }
    pub(super) fn take_summon_notice(&mut self) -> bool {
        std::mem::take(&mut self.summon_notice)
    }
    pub fn who(&self) -> &'static str {
        if self.tier == 2 {
            "武警"
        } else if self.tier == 1 {
            "警备队"
        } else if self.in_car() {
            if self.armed { "警车" } else { "巡逻车" }
        } else {
            "汪警卫"
        }
    }
    pub fn escape_progress(&self) -> f32 {
        (self.escape / 4.).max(self.hidden / 6.).clamp(0., 1.)
    }
    pub fn status(&self) -> String {
        if self.hidden / 6. > self.escape / 4. {
            format!("已藏好   保持 {} 秒", (6. - self.hidden).ceil() as u8)
        } else if self.escape > 0. {
            format!("脱身还需 {} 秒", (4. - self.escape).ceil() as u8)
        } else if self.return_fire {
            format!("{}已举枪   快找掩护", self.who())
        } else if self.stun > 0. {
            "汪警卫眩晕   快拉开距离".into()
        } else if self.guard_attack > 0. {
            "注意攻击   立即侧闪".into()
        } else {
            format!(
                "拉开至 {:.0} 米   保持 4 秒",
                (self.closest + 12.).max(45.).floor() + 1.
            )
        }
    }
    fn pose(&self) -> Ride {
        if self.health <= 0. {
            Ride::Action(traversal::Pose::stagger(
                1.,
                self.heading,
                self.recoil.normalize_or_zero(),
            ))
        } else if self.caught > 0. {
            Ride::Action(traversal::Pose::catch((self.caught / 0.35).min(1.)))
        } else if self.stun > 0. && self.hit_flash < 0.18 {
            let weight =
                traversal::ease((0.18 - self.hit_flash) / 0.09) * traversal::ease(self.stun / 0.32);
            Ride::Action(
                traversal::Pose::stagger(
                    weight * 0.85,
                    self.heading,
                    self.recoil.normalize_or_zero(),
                )
                .with_baton(),
            )
        } else if self.armed {
            let mut pose = traversal::Pose::default();
            pose.firearm = true;
            pose.recoil = self.flash * 10.;
            Ride::Action(pose)
        } else if self.guard_attack > 0. {
            Ride::Action(traversal::Pose::guard_attack(
                1. - self.guard_attack / SWING_TIME,
                self.inset,
            ))
        } else {
            Ride::Ready(Weapon::Stick)
        }
    }
    pub fn draw_ui(&self, font: &Font, health: f32, weapon: Weapon) {
        let x = screen_width() * 0.5;
        if self.caught >= RESTART_READY {
            end_screen(
                font,
                self.caught,
                self.shot || health <= 0.,
                if self.shot {
                    "反抗后被汪警卫击毙"
                } else if health <= 0. {
                    "生命耗尽"
                } else {
                    "你已被汪警卫抓获"
                },
            );
        } else {
            let w = (x * 1.9).min(390.);
            panel(
                x - w * 0.5,
                28.,
                w,
                78.,
                Color::new(0.12, 0.065, 0.07, 0.94),
            );
            draw_rectangle(x - w * 0.5, 28., 4., 78., c(0xed7744));
            let reason = if self.shot {
                "反抗后被汪警卫击毙"
            } else if health <= 0. {
                "生命耗尽"
            } else {
                "已被汪警卫抓获"
            };
            label(font, reason, x, 56., 20, c(0xffcc9e), true);
            label(
                font,
                &format!("剩余生命 {:.0}    ·    装备 {}", health, weapon.label()),
                x,
                86.,
                15,
                WHITE,
                true,
            );
        }
    }
}

pub(super) const RESTART_READY: f32 = 0.64;
pub(super) const AUTO_RESTART: f32 = 4.2;

pub(super) fn end_screen(font: &Font, caught: f32, down: bool, reason: &str) {
    let ready = caught >= RESTART_READY;
    #[cfg(target_arch = "wasm32")]
    let touch = controls::nanhu_touch(256 | (i32::from(!ready) << 9)) != 0;
    #[cfg(not(target_arch = "wasm32"))]
    let touch = false;
    let accent = if down { overlay::CORAL } else { overlay::SUN };
    let report = overlay::report::Report::new(font, 520., 194., touch, accent);
    report.heading(
        "武理人生  /  虚构剧情",
        if down {
            "你已倒下"
        } else {
            "你已被开除"
        },
        reason,
    );
    let left = (AUTO_RESTART - caught).max(0.);
    let hint = if touch || !ready {
        ""
    } else {
        "    ·    按回车立即重开"
    };
    report.ui.center(
        &format!("{left:.1} 秒后自动重开{hint}"),
        report.x,
        report.y + 155.,
        17.,
        overlay::PAPER,
        470.,
    );
    report.ui.meter(
        report.x - 220.,
        report.y + 172.,
        440.,
        5.,
        left / AUTO_RESTART,
        accent,
    );
}

fn health_bar(s: &mut Scene, p: Vec2, y: f32, health: f32) {
    if health >= 99.9 {
        return;
    }
    let ratio = (health / 100.).clamp(0., 1.);
    s.origin = xyz(p, 0.);
    s.yaw = 0.;
    s.cube(0., y, 0., 0.34, 0.026, 0.022, 0x332633);
    s.cube(
        -0.17 + ratio * 0.17,
        y + 0.002,
        -0.013,
        ratio * 0.34,
        0.03,
        0.022,
        0xd34b54,
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Student(usize),
    Animal(usize),
    Post(usize),
    Guard,
}

#[derive(Clone, Copy)]
pub struct Throw {
    origin: Vec2,
    height: f32,
    from: Vec3,
    to: Vec3,
    target: Option<Target>,
    age: f32,
    duration: f32,
}
impl Throw {
    fn position(self) -> Vec3 {
        let u = (self.age / self.duration).clamp(0., 1.);
        self.from.lerp(self.to, u) + Vec3::Y * (4.905 * self.duration.powi(2) * u * (1. - u))
    }
}

mod crowd;
pub use crowd::Crowd;

#[derive(Copy, Clone)]
struct Student {
    p: Vec2,
    face: f32,
    look: models::Walker,
    stride: f32,
    phase: f32,
    reaction: f32,
    away: Vec2,
}
pub(crate) fn raid_student(i: usize, time: f32) -> Vec2 {
    student(i, time).p
}
pub(crate) const STUDENT_COUNT: usize = FACULTY_START;

fn student(i: usize, time: f32) -> Student {
    if i >= FACULTY_START {
        return faculty::sample(i - FACULTY_START, time);
    }
    let sign = if i.is_multiple_of(2) { 1. } else { -1. };
    let start = i as f32 * 19.3;
    let (p, face, speed) = if i >= 93 {
        life::walker(i - 93, time)
    } else if i < 64 {
        let (x, z, span) = match i % 10 {
            0 | 1 => (19., -138., 42.),
            2 | 3 => (3.7 + (i / 10) as f32 * 1.87, 72., 9.),
            4 | 5 => (63.7, 241., 125.),
            6 | 7 => (23., -136., 49.),
            _ => (74.6, 0., 125.),
        };
        let speed = 1.06 + (i % 3) as f32 * 0.25;
        let t = (time * speed + start) % (span * 4.);
        let z = z + span - (2. * span - t).abs();
        // Stay on the kerb side of the west garage mouth.
        let side = if i % 10 == 9 {
            2. - ((-z - 60.) / 6.).clamp(0., 1.)
        } else if i % 10 == 8 {
            2.
        } else {
            0.
        };
        (
            pt(side + sign * (x + (i % 3) as f32 * 0.38), z),
            if t < 2. * span { PI } else { 0. },
            speed,
        )
    } else if i < 69 {
        let a = time * 0.063 + (i - 64) as f32 * TAU / 5.;
        let (p, face) = sports::runner(a);
        (p, face, 0.)
    } else {
        let (center, axis, half) = match (i - 69) % 8 {
            0 => (pt(-395.7, 44.), Vec2::X, 5.4),
            1 => (pt(-403.5, 86.), Vec2::Y, 11.),
            2 => (pt(-20., -131.), Vec2::X, 7.8),
            3 => (pt(19., -149.), Vec2::X, 7.4),
            4 => (pt(-86., 103.), Vec2::X, 9.),
            5 => (pt(82., 103.), Vec2::X, 9.),
            6 => (pt(-19., 573.), Vec2::X, 8.2),
            _ => (pt(5., 573.), Vec2::X, 8.2),
        };
        let speed = 1.28;
        let t = (time * speed + ((i - 69) / 8) as f32 * half * 1.33 + half * 0.24) % (half * 4.);
        let d = if t < 2. * half { axis } else { -axis };
        (
            center
                + axis * (half - (t - half * 2.).abs())
                + axis.perp() * (((i - 69) / 8) as f32 - 1.) * 0.84,
            d.x.atan2(-d.y),
            speed,
        )
    };
    let look = models::Walker::Student(i);
    let (phase, stride) = if (64..69).contains(&i) {
        (time * 8., 0.72)
    } else {
        look.steps(time * speed, speed)
    };
    Student {
        p,
        face,
        look,
        stride,
        phase: phase + i as f32,
        reaction: 0.,
        away: Vec2::ZERO,
    }
}
// Swept relative motion of a pedestrian and a rounded vehicle footprint.
fn touches(start: Vec2, end: Vec2, face: f32, car: bool) -> bool {
    let along = dir(face);
    let side = along.perp();
    let (body, r) = if car { (1.17, 1.15) } else { (0.47, 0.49) };
    let a = pt(start.dot(side), start.dot(along));
    let b = pt(end.dot(side), end.dot(along));
    let d = b - a;
    let nearest = |c: Vec2| {
        let t = ((c - a).dot(d) / d.length_squared().max(0.000001)).clamp(0., 1.);
        (a + t * d).distance_squared(c)
    };
    let distance = |p: Vec2| p.distance_squared(pt(0., p.y.clamp(-body, body)));
    let cross = if d.x.abs() > 0.00001 {
        let t = (-a.x / d.x).clamp(0., 1.);
        distance(a + t * d)
    } else {
        f32::INFINITY
    };
    distance(a)
        .min(distance(b))
        .min(nearest(pt(0., body)))
        .min(nearest(pt(0., -body)))
        .min(cross)
        <= r * r
}
// Impact motion belongs to the pedestrian, never to the player camera.
const IMPACT_SPEED: f32 = 2.4;
#[derive(Clone, Copy)]
struct Flight {
    v: Vec2,
    h: f32,
    vy: f32,
    age: f32,
    rest: f32,
}
impl Flight {
    fn new(v: Vec2) -> Self {
        let speed = v.length();
        Self {
            v: v.normalize() * (speed * 0.6).clamp(2., 8.8),
            h: 0.,
            vy: (1.9 + speed * 0.22).min(5.35),
            age: 0.,
            rest: 0.,
        }
    }
    fn step(&mut self, p: &mut Vec2, dt: f32, w: &[Block]) {
        let t = dt * if self.age < 0.9 { 0.65 } else { 1. };
        self.age += t;
        if self.rest > 0. {
            self.rest += dt;
            *p = slide(w, *p, self.v * dt, 0.34);
            self.v *= (-8. * dt).exp();
            return;
        }
        *p = slide(w, *p, self.v * t, 0.33);
        self.h += (self.vy - 4.905 * t) * t;
        self.vy -= 9.81 * t;
        self.v *= (-0.64 * t).exp();
        if self.h <= 0. && self.vy < 0. {
            self.h = 0.;
            self.v *= 0.53;
            if self.vy < -3.1 {
                self.vy = -self.vy * 0.19;
            } else {
                self.vy = 0.;
                self.rest = 0.001;
            }
        }
    }
    fn draw_landing(s: &mut Scene, student: Student, age: f32, height: f32, rest: f32) {
        let p = student.p;
        let recover = ((rest - 0.65) / 1.03).clamp(0., 1.);
        let stand = recover * recover * (3. - 2. * recover);
        let rot = (age * 3.4).min(1.41) * (1. - stand);
        let brace = (age * 8.).min(1.) * (1. - stand);
        let bend = (stand * PI).sin() * 0.82;
        let first = mark(s);
        student.look.draw(
            s,
            xyz(p, 0.),
            student.face,
            (age * 6., 0.),
            Ride::Action(traversal::Pose::recoil(brace, bend)),
            true,
        );
        let center = xyz(p, 0.9);
        let axis = xyz(dir(student.face).perp(), 0.);
        let rotation = Quat::from_axis_angle(axis, -rot)
            * Quat::from_rotation_y(0.29 * brace * (age.min(1.) * 4.).sin());
        // Use the lowest joint or piece of clothing as the support point during
        // landing and recovery. A fixed pivot lets the hands penetrate the ground.
        let low = s.parts[first.0..]
            .iter()
            .enumerate()
            .flat_map(|(i, m)| m.vertices.iter().skip(if i == 0 { first.1 } else { 0 }))
            .map(|v| (rotation * (v.position - center)).y + center.y)
            .fold(f32::INFINITY, f32::min);
        let floor = street::ground(p)
            + campus::grade(p)
            + boxue::grade(p)
            + residence::courtyard_height(p)
            + 0.036;
        let flying = 0.64 * (1. - rot.cos());
        let airborne = (height / 0.42).min(1.);
        let lift = height - (low - floor) * (1. - airborne) - flying.min(low - floor) * airborne;
        pose(s, first, center, rotation, Vec3::Y * lift);
    }
}
impl Game {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn demo_police(&mut self, scene: &Scene) {
        self.foot_step(1. / 60., false, false);
        let space = ContactSpace {
            walls: &scene.walls,
            solids: &self.motion.solids,
            feet: self.h,
        };
        self.pursuit = Some(Pursuit::dispatch_police(self.p, space));
        for _ in 0..24 {
            self.time += 1. / 60.;
            self.pursuit_step(1. / 60., &scene.walls);
        }
    }
    pub(super) fn can_reach_attacker(&self, at: Vec2, walls: &[Block]) -> bool {
        !self.driving
            && !self.wildlife.watching
            && !self.event_active()
            && ContactSpace {
                walls,
                solids: &self.motion.solids,
                feet: self.h + street::ground(self.p),
            }
            .reachable(self.p, at)
    }
    pub(super) fn take_hit(&mut self, from: Vec2, amount: f32) {
        if self.sightseeing() {
            return;
        }
        let loss = self.health.min(amount);
        self.health -= loss;
        if loss > 0. {
            self.damage_flash = 0.42;
            self.combat_fx.damage(
                self.p,
                self.h + street::ground(self.p) + 1.06 - self.motion.immersion(),
                loss,
                self.p - from,
            );
        }
        if self.health <= 0. && !self.event_active() {
            self.downed = 0.001;
            self.velocity = Vec2::ZERO;
            self.attack_timer = 0.;
            self.thrown = None;
            self.dodge_timer = 0.;
            self.vehicle_action = None;
            self.vehicle_pending = None;
        }
    }
    pub fn start_attack(&mut self) {
        #[cfg(pro_edition)]
        if self.mode == PlayMode::Freeplay && self.raid.has_equipped_firearm() {
            return;
        }
        if self.sightseeing()
            || self.mode == PlayMode::Invasion
            || self.bike
            || self.driving
            || self.map
            || self.bird
            || !self.motion.can_ride()
            || self.vy.abs() > 0.28
            || self.attack_cooldown > 0.
            || self.dodge_timer > 0.
        {
            return;
        }
        self.attack_yaw = self.yaw;
        self.attack_inset = 0.;
        self.attack_timer = SWING_TIME;
        self.attack_cooldown = match self.weapon {
            Weapon::Fist => SWING_TIME,
            Weapon::Stick => 0.64,
            Weapon::Stone => 0.81,
        };
    }
    pub fn attack_weight(&self) -> f32 {
        let phase = 1. - self.attack_timer / SWING_TIME;
        traversal::ease(phase / 0.26) * traversal::ease((1. - phase) / 0.32)
    }

    fn target_position(&self, target: Target, after: f32) -> Option<Vec2> {
        match target {
            Target::Student(i) => self
                .crowd
                .available(i)
                .then(|| self.crowd.walker(i, self.time + after).p),
            Target::Animal(i) => self
                .wildlife
                .animal_position(i, self.time + after)
                .map(|(p, _)| p),
            Target::Post(i) => match self.pursuit.as_ref().and_then(|g| g.at_post(i)) {
                Some(g) => (g.health > 0.
                    && !g.in_car()
                    && self.pursuit.as_ref().is_some_and(|p| p.post != i))
                .then_some(g.guard),
                None => Some(door(i)),
            },
            Target::Guard => self.pursuit.as_ref().filter(|g| !g.in_car()).map(|g| {
                g.guard
                    + dir(g.heading)
                        * (after * g.foot_speed() * g.run).min(g.guard.distance(self.p))
            }),
        }
    }
    fn target_space<'a>(&self, target: Target, space: ContactSpace<'a>) -> ContactSpace<'a> {
        let guard = match target {
            Target::Guard => self.pursuit.as_ref(),
            Target::Post(i) => self.pursuit.as_ref().and_then(|g| g.at_post(i)),
            _ => None,
        };
        if let Some(g) = guard
            && g.elevation.is_some()
            && g.can_reach(self.p, space)
        {
            // Same roof: the ground-level footprint no longer separates the actors.
            ContactSpace {
                walls: &[],
                solids: &[],
                feet: floor(g.guard),
            }
        } else {
            space
        }
    }
    fn choose_target(&self, space: ContactSpace, after: f32) -> Option<Target> {
        // The active guard joins the same candidate pool as the walkers.
        // At contact only the highest ranked person receives the hit.
        let mut best = None;
        let mut score = f32::INFINITY;
        let mut consider = |target| {
            let Some(p) = self.target_position(target, after) else {
                return;
            };
            if !self.target_space(target, space).player_melee_aimed(
                self.p,
                self.attack_yaw,
                self.yaw,
                self.face,
                p,
                self.weapon,
            ) {
                return;
            }
            let delta = p - self.p;
            let alignment = delta.normalize_or_zero().dot(dir(self.attack_yaw));
            let cost = delta.length() / self.weapon.player_reach()
                + (1. - alignment)
                    * if self.weapon == Weapon::Stone {
                        3.
                    } else {
                        0.65
                    };
            if cost < score {
                score = cost;
                best = Some(target);
            }
        };
        if self.pursuit.is_some() {
            consider(Target::Guard);
        }
        for i in 0..POSTS.len() {
            if self.pursuit.as_ref().is_none_or(|g| g.post != i) {
                consider(Target::Post(i));
            }
        }
        for i in 0..COUNT {
            consider(Target::Student(i));
        }
        for i in 0..wildlife::ANIMAL_COUNT {
            consider(Target::Animal(i));
        }
        best
    }

    fn resolve_hit(
        &mut self,
        target: Target,
        origin: Vec2,
        height: f32,
        weapon: Weapon,
        w: &[Block],
    ) {
        if self.sightseeing() {
            return;
        }
        let Some(pos) = self.target_position(target, 0.) else {
            return;
        };
        let space = ContactSpace {
            walls: w,
            solids: &self.motion.solids,
            feet: height,
        };
        if origin.distance(pos) > weapon.player_reach()
            || !self.target_space(target, space).reachable(origin, pos)
        {
            if weapon == Weapon::Stone {
                self.say("石子未命中".into());
            }
            return;
        }
        let first = self.pursuit.is_none();
        match target {
            Target::Student(i) => {
                let amount = weapon.damage().min(self.crowd.health(i).unwrap_or(100.));
                self.crowd
                    .alarm(Some(i), self.time, origin, pos, weapon.reaction(), space);
                let remaining = self.crowd.damage(i, amount);
                self.combat_fx.damage(
                    pos,
                    floor(pos) + 1.06,
                    amount,
                    (pos - origin).normalize_or_zero(),
                );
                if remaining <= 0. {
                    self.pursuit
                        .get_or_insert_with(|| Pursuit::new(self.p, w))
                        .escalate(self.p, space);
                } else if first {
                    self.pursuit = Some(Pursuit::new(self.p, w));
                }
                self.say(
                    if remaining <= 0. {
                        "行人死亡，警车已出动"
                    } else if first {
                        "命中行人，汪警卫正在追赶"
                    } else {
                        "命中行人，注意躲避追捕"
                    }
                    .into(),
                );
            }
            Target::Animal(i) => {
                let amount = weapon
                    .damage()
                    .min(self.wildlife.animal_health(i).unwrap_or(100.));
                let remaining = self.wildlife.damage_animal(i, amount);
                self.combat_fx.damage(
                    pos,
                    floor(pos) + 0.34,
                    amount,
                    (pos - origin).normalize_or_zero(),
                );
                self.crowd
                    .alarm(None, self.time, origin, pos, weapon.reaction(), space);
                self.say(
                    if remaining > 0. {
                        "动物受伤并发怒了"
                    } else {
                        "动物已倒下"
                    }
                    .into(),
                );
            }
            Target::Guard | Target::Post(_) => {
                let chase = if let Target::Post(i) = target {
                    self.pursuit
                        .get_or_insert_with(|| Pursuit::dispatch(i, self.p, w))
                        .mobilize(i, self.p, w)
                } else if let Some(g) = &mut self.pursuit {
                    g
                } else {
                    return;
                };
                let amount = weapon.damage().min(chase.health);
                if chase.apply_player_strike(origin, weapon) {
                    let defeated = chase.health <= 0.;
                    self.combat_fx.damage(
                        pos,
                        chase.level() + 1.22,
                        amount,
                        (pos - origin).normalize_or_zero(),
                    );
                    self.crowd
                        .alarm(None, self.time, origin, pos, weapon.reaction(), space);
                    let police = chase.armed;
                    let lead = self.pursuit.as_mut().unwrap();
                    lead.call_posts(self.p, w);
                    if defeated {
                        lead.escalate(self.p, space);
                        let unit = lead.who();
                        self.say(format!("{unit}已出动"));
                    } else if police {
                        self.say("攻击汪警卫   /   汪警卫准备还击".into());
                    } else {
                        self.say("汪警卫已呼叫其他岗亭增援".into());
                    }
                }
            }
        }
    }

    fn launch_stone(&self, target: Option<Target>, space: ContactSpace) -> Throw {
        let hand = traversal::Pose::release_hand();
        let from = xyz(self.p, self.h + street::ground(self.p) + 0.048)
            + Quat::from_rotation_y(-self.face) * hand;
        let aimed = target.and_then(|t| self.target_position(t, 0.));
        let distance = aimed.map_or(Weapon::Stone.range(), |p| p.distance(self.p));
        let duration = (distance / 22.).clamp(0.065, 0.4);
        let end = target
            .and_then(|t| self.target_position(t, duration))
            .unwrap_or(self.p + dir(self.face) * distance);
        let end = self.p + (end - self.p).clamp_length_max(Weapon::Stone.range());
        let target_y = match target {
            Some(Target::Guard) => self.pursuit.as_ref().and_then(|g| g.elevation),
            Some(Target::Post(i)) => self
                .pursuit
                .as_ref()
                .and_then(|g| g.at_post(i))
                .and_then(|g| g.elevation),
            _ => None,
        };
        let mut to = xyz(
            end,
            target_y.unwrap_or_else(|| floor(end)) + if target.is_some() { 1.18 } else { 0.08 },
        );
        let mut flight = duration;
        let mut hit = target;
        // Clip a missed throw at the first wall instead of drawing through it.
        if !target
            .map_or(space, |t| self.target_space(t, space))
            .reachable(self.p, end)
        {
            hit = None;
            let mut low = 0.;
            let mut high = 1.;
            for _ in 0..8 {
                let mid = 0.5 * (low + high);
                if space.reachable(self.p, self.p.lerp(end, mid)) {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            to = xyz(self.p.lerp(end, low), from.y + (to.y - from.y) * low);
            flight *= low;
        }
        Throw {
            origin: self.p,
            height: self.h + street::ground(self.p),
            from,
            to,
            target: hit,
            age: 0.,
            duration: flight.max(0.01),
        }
    }
    fn advance_stone(&mut self, dt: f32, w: &[Block]) {
        let Some(mut stone) = self.thrown.take() else {
            return;
        };
        stone.age += dt;
        if stone.age < stone.duration {
            self.thrown = Some(stone);
        } else if let Some(target) = stone.target
            && let Some(p) = self.target_position(target, 0.)
            && p.distance(stone.to.xz()) <= 0.95
        {
            self.resolve_hit(target, stone.origin, stone.height, Weapon::Stone, w);
        } else {
            self.say("石子未命中".into());
        }
    }
    // A post and its dispatched guard share one identity, including when riding or climbing.
    #[cfg(pro_edition)]
    fn guard_volume(&self, i: usize) -> Option<(Vec2, f32, bool)> {
        if let Some(g) = self.pursuit.as_ref().and_then(|lead| lead.at_post(i)) {
            (g.health > 0. && g.caught <= 0.).then(|| (g.guard, g.level(), g.in_car()))
        } else {
            let p = door(i);
            Some((p, floor(p), false))
        }
    }

    #[cfg(pro_edition)]
    pub(crate) fn freeplay_crosshair_aim_point(&self, ray_o: Vec3, ray_d: Vec3) -> Option<Vec3> {
        let rd = ray_d.try_normalize()?;
        let chest = xyz(self.p, self.h + street::ground(self.p) + 1.35);
        let min_t = ((chest - ray_o).dot(rd) + 0.2).max(0.4);
        let max_t = 140.0;
        let mut best: Option<(f32, Vec3)> = None;
        let mut offer = |cand: Option<(f32, Vec3)>| {
            if let Some((t, q)) = cand
                && best.is_none_or(|(bt, _)| t < bt)
            {
                best = Some((t, q));
            }
        };
        for i in 0..POSTS.len() {
            let Some((gp, gy, car)) = self.guard_volume(i) else {
                continue;
            };
            let (radius, base_y, top_y) = if car {
                (2.45, gy - 0.30, gy + 2.25)
            } else {
                (0.95, gy - 0.35, gy + 2.30)
            };
            offer(ray_hits_cylinder_fp(
                ray_o, rd, min_t, max_t, gp, base_y, top_y, radius,
            ));
        }
        for i in 0..COUNT {
            if !self.crowd.available(i) {
                continue;
            }
            let pos = self.crowd.walker(i, self.time).p;
            let gy = floor(pos);
            offer(ray_hits_cylinder_fp(
                ray_o,
                rd,
                min_t,
                max_t,
                pos,
                gy - 0.35,
                gy + 2.30,
                0.88,
            ));
        }
        for i in 0..wildlife::ANIMAL_COUNT {
            let Some((pos, _)) = self.wildlife.animal_position(i, self.time) else {
                continue;
            };
            let gy = floor(pos);
            offer(ray_hits_cylinder_fp(
                ray_o,
                rd,
                min_t,
                max_t,
                pos,
                gy - 0.30,
                gy + 1.25,
                0.80,
            ));
        }
        best.map(|(_, q)| q)
    }
    #[cfg(pro_edition)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn apply_freeplay_impact(
        &mut self,
        origin: Vec2,
        prev: Vec3,
        hit: Vec3,
        dir_xz: Vec2,
        damage: f32,
        blast_radius: f32,
        explosive: bool,
        detonated: bool,
        pursuit_chaos: bool,
        scene: &Scene,
    ) -> (u32, u32, Option<Vec3>) {
        #[derive(Clone, Copy)]
        enum HitTarget {
            Post(usize),
            Crowd(usize),
            Animal(usize),
        }

        let push_dir = if dir_xz.length_squared() > 0.01 {
            dir_xz.normalize()
        } else {
            (hit.xz() - origin).normalize_or_zero()
        };

        let find_direct_hit = || -> Option<(HitTarget, Vec3)> {
            let mut best: Option<(f32, HitTarget, Vec3)> = None;
            let mut offer = |target: HitTarget, q: Vec3| {
                let d2 = prev.distance_squared(q);
                if best.is_none_or(|(bd, _, _)| d2 < bd) {
                    best = Some((d2, target, q));
                }
            };
            for i in 0..POSTS.len() {
                let Some((gp, gy, car)) = self.guard_volume(i) else {
                    continue;
                };
                let (radius, base_y, top_y) = if car {
                    (2.45, gy - 0.30, gy + 2.25)
                } else {
                    (0.95, gy - 0.35, gy + 2.30)
                };
                if let Some(q) = segment_hits_cylinder(prev, hit, gp, base_y, top_y, radius) {
                    offer(HitTarget::Post(i), q);
                }
            }
            for i in 0..COUNT {
                if !self.crowd.available(i) {
                    continue;
                }
                let pos = self.crowd.walker(i, self.time).p;
                let gy = floor(pos);
                if let Some(q) = segment_hits_cylinder(prev, hit, pos, gy - 0.35, gy + 2.30, 0.88) {
                    offer(HitTarget::Crowd(i), q);
                }
            }
            for i in 0..wildlife::ANIMAL_COUNT {
                let Some((pos, _)) = self.wildlife.animal_position(i, self.time) else {
                    continue;
                };
                let gy = floor(pos);
                if let Some(q) = segment_hits_cylinder(prev, hit, pos, gy - 0.30, gy + 1.25, 0.80) {
                    offer(HitTarget::Animal(i), q);
                }
            }
            best.map(|(_, t, q)| (t, q))
        };

        let apply_aoe = |this: &mut Self, center: Vec3| -> (u32, u32) {
            let hit_xz = center.xz();
            let radius = if blast_radius > 0.5 {
                blast_radius
            } else {
                1.65
            };
            let ao_space = ContactSpace {
                walls: &scene.walls,
                solids: &this.motion.solids,
                feet: floor(hit_xz),
            };
            let mut hits = 0u32;
            let mut kos = 0u32;
            let launch_spd = if explosive { 16.5 } else { 7.8 };
            let prop_v = push_dir * if explosive { 28. } else { 14. };
            this.props.strike(
                hit_xz - push_dir * 1.4,
                hit_xz + push_dir * 1.4,
                prop_v,
                explosive,
            );
            if explosive {
                for k in 0..4 {
                    let a = k as f32 * PI * 0.5;
                    let radial = dir(a);
                    let p1 = hit_xz + radial * 1.2;
                    let p2 = hit_xz + radial * radius.min(6.0);
                    this.props.strike(p1, p2, radial * 24., true);
                }
            }

            let mut alarm_any = false;
            for i in 0..COUNT {
                if !this.crowd.available(i) {
                    continue;
                }
                let pos = this.crowd.walker(i, this.time).p;
                let d = pos.distance(hit_xz);
                if d > radius {
                    continue;
                }
                let gy = floor(pos);
                if (center.y - gy).abs() > radius + 3.5 {
                    continue;
                }
                let falloff = if explosive {
                    (1.0 - d / radius).clamp(0.35, 1.0)
                } else {
                    1.0
                };
                let amount = damage * falloff;
                let remaining = this.crowd.damage(i, amount);
                let out = if d > 0.1 && explosive {
                    (pos - hit_xz).normalize_or_zero()
                } else {
                    push_dir
                };
                this.combat_fx.damage(pos, gy + 1.06, amount, out);
                if explosive || damage >= 36. {
                    this.crowd
                        .launch(i, this.time, pos, out * (launch_spd * falloff), ao_space);
                } else {
                    this.crowd
                        .alarm(Some(i), this.time, origin, pos, 1.0, ao_space);
                }
                hits += 1;
                if remaining <= 0. {
                    kos += 1;
                }
                alarm_any = true;
            }

            for i in 0..wildlife::ANIMAL_COUNT {
                let Some((pos, _)) = this.wildlife.animal_position(i, this.time) else {
                    continue;
                };
                let d = pos.distance(hit_xz);
                if d > radius {
                    continue;
                }
                let gy = floor(pos);
                if (center.y - gy).abs() > radius + 3.5 {
                    continue;
                }
                let falloff = if explosive {
                    (1.0 - d / radius).clamp(0.35, 1.0)
                } else {
                    1.0
                };
                let amount = damage * falloff;
                let remaining = this.wildlife.damage_animal(i, amount);
                this.combat_fx
                    .damage(pos, gy + 0.35, amount, (pos - origin).normalize_or_zero());
                hits += 1;
                if remaining <= 0. {
                    kos += 1;
                }
            }

            // Dispatch only after evaluating the blast, so the same explosion cannot
            // damage a newly arrived police unit or count a mobile guard twice.
            let mut guard_hit = false;
            let mut guard_down = false;
            for i in 0..POSTS.len() {
                let Some((gp, gy, car)) = this.guard_volume(i) else {
                    continue;
                };
                let d = gp.distance(hit_xz);
                let reach = radius + if car { 1.9 } else { 0.85 };
                if d > reach || (center.y - gy).abs() > radius + 3.5 {
                    continue;
                }
                let amount = damage
                    * if explosive {
                        (1. - d / reach).clamp(0.35, 1.)
                    } else {
                        1.
                    };
                let lead = this
                    .pursuit
                    .get_or_insert_with(|| Pursuit::dispatch(i, this.p, &scene.walls));
                let chase = lead.mobilize(i, this.p, &scene.walls);
                if explosive && car {
                    chase.force_dismount(origin, &scene.walls);
                }
                let loss = amount.min(chase.health);
                if chase.take_gunshot(origin, amount, explosive) {
                    hits += 1;
                    guard_hit = true;
                    let from = if d > 0.1 && explosive { hit_xz } else { origin };
                    this.combat_fx
                        .damage(gp, gy + 1.22, loss, (gp - from).normalize_or_zero());
                    if chase.health <= 0. {
                        kos += 1;
                        guard_down = true;
                    }
                }
            }
            if guard_hit && let Some(lead) = &mut this.pursuit {
                lead.call_posts(this.p, &scene.walls);
            }
            if guard_down || (pursuit_chaos && (kos > 0 || (explosive && alarm_any))) {
                let lead = this
                    .pursuit
                    .get_or_insert_with(|| Pursuit::new(this.p, &scene.walls));
                lead.escalate(this.p, ao_space);
                let unit = lead.who();
                this.say(format!("{unit}已出动"));
            } else if alarm_any && this.pursuit.is_none() {
                this.pursuit = Some(Pursuit::new(this.p, &scene.walls));
            }
            (hits, kos)
        };

        let apply_single = |this: &mut Self, target: HitTarget| -> (u32, u32) {
            let sp = ContactSpace {
                walls: &scene.walls,
                solids: &this.motion.solids,
                feet: floor(hit.xz()),
            };
            let mut hits = 0u32;
            let mut kos = 0u32;
            let mut alarm_any = false;
            let mut notice = None;
            match target {
                HitTarget::Crowd(i) => {
                    let pos = this.crowd.walker(i, this.time).p;
                    let gy = floor(pos);
                    let remaining = this.crowd.damage(i, damage);
                    this.combat_fx.damage(pos, gy + 1.06, damage, push_dir);
                    if damage >= 36. {
                        this.crowd.launch(i, this.time, pos, push_dir * 7.8, sp);
                    } else {
                        this.crowd.alarm(Some(i), this.time, origin, pos, 1.0, sp);
                    }
                    hits = 1;
                    if remaining <= 0. {
                        kos = 1;
                    }
                    alarm_any = true;
                }
                HitTarget::Animal(i) => {
                    if let Some((pos, _)) = this.wildlife.animal_position(i, this.time) {
                        let remaining = this.wildlife.damage_animal(i, damage);
                        this.combat_fx.damage(
                            pos,
                            floor(pos) + 0.35,
                            damage,
                            (pos - origin).normalize_or_zero(),
                        );
                        hits = 1;
                        if remaining <= 0. {
                            kos = 1;
                        }
                    }
                }
                HitTarget::Post(i) => {
                    let lead = this
                        .pursuit
                        .get_or_insert_with(|| Pursuit::dispatch(i, this.p, &scene.walls));
                    let chase = lead.mobilize(i, this.p, &scene.walls);
                    let gp = chase.guard;
                    let gy = chase.level();
                    let car = chase.in_car();
                    let amount = if car { damage * 0.72 } else { damage };
                    let loss = amount.min(chase.health);
                    if chase.take_gunshot(origin, amount, false) {
                        hits = 1;
                        this.combat_fx.damage(
                            gp,
                            gy + 1.22,
                            loss,
                            (gp - origin).normalize_or_zero(),
                        );
                        if chase.health <= 0. {
                            kos = 1;
                        } else if car
                            && chase.health < chase.max_health() * 0.60
                            && chase.force_dismount(origin, &scene.walls)
                        {
                            notice = Some("车辆受损，追捕人员已下车".to_owned());
                        } else if !lead.radioed {
                            notice = Some("汪警卫已呼叫其他岗亭增援".to_owned());
                        }
                        lead.call_posts(this.p, &scene.walls);
                    }
                }
            }
            if (pursuit_chaos || matches!(target, HitTarget::Post(_))) && kos > 0 {
                let lead = this
                    .pursuit
                    .get_or_insert_with(|| Pursuit::new(this.p, &scene.walls));
                lead.escalate(this.p, sp);
                notice = Some(format!("{}已出动", lead.who()));
            } else if alarm_any && this.pursuit.is_none() {
                this.pursuit = Some(Pursuit::new(this.p, &scene.walls));
            }
            if let Some(msg) = notice {
                this.say(msg);
            }
            (hits, kos)
        };

        if !detonated {
            let Some((target, impact_pos)) = find_direct_hit() else {
                return (0, 0, None);
            };
            let (hits, kos) = if explosive {
                apply_aoe(self, impact_pos)
            } else {
                apply_single(self, target)
            };
            return (hits, kos, Some(impact_pos));
        }

        if explosive || blast_radius > 0.5 {
            let (hits, kos) = apply_aoe(self, hit);
            return (hits, kos, None);
        }

        let direct = find_direct_hit();
        let hit_xz = hit.xz();
        self.props.strike(
            hit_xz - push_dir * 1.4,
            hit_xz + push_dir * 1.4,
            push_dir * 14.,
            false,
        );
        if let Some((target, impact_pos)) = direct {
            let (hits, kos) = apply_single(self, target);
            (hits, kos, Some(impact_pos))
        } else {
            (0, 0, None)
        }
    }
    pub fn advance_attack(&mut self, dt: f32, w: &[Block]) {
        if self.sightseeing() {
            return;
        }
        self.advance_stone(dt, w);
        let old = self.attack_timer;
        if old <= 0. {
            return;
        }
        self.attack_timer = (old - dt).max(0.);
        let impact = SWING_TIME * (1. - self.weapon.impact());
        if old <= impact {
            return;
        }
        // Turn into the camera heading during preparation, even from idle.
        let remaining = old - impact;
        if !self.motion.can_ride() || self.bike || self.driving {
            self.attack_timer = 0.;
            return;
        }
        let feet = self.h + street::ground(self.p);
        let space = ContactSpace {
            walls: w,
            solids: &self.motion.solids,
            feet,
        };
        let yaw_err = self.yaw - self.attack_yaw;
        self.attack_yaw += yaw_err
            .sin()
            .atan2(yaw_err.cos())
            .clamp(-dt * 7.5, dt * 7.5);
        let after = (remaining - dt).max(0.);
        let target = self.choose_target(space, after);
        // Keep the aim cone anchored to the click while anticipating a moving
        // target. Only the actual contact frame can register a hit.
        let mut yaw = self.attack_yaw;
        if let Some(p) = target.and_then(|t| self.target_position(t, after)) {
            let delta = p - self.p;
            let angle = delta.x.atan2(-delta.y) - yaw;
            yaw += angle.sin().atan2(angle.cos()).clamp(-0.46, 0.46);
            if self.weapon == Weapon::Stick {
                self.attack_inset +=
                    (close_grip(delta.length()) - self.attack_inset) * (1. - (-dt * 29.).exp());
            }
        }
        let turn = yaw - self.face;
        let fraction = 1. - (after / remaining).powi(2);
        let limit = dt * 22.;
        self.face += (turn.sin().atan2(turn.cos()) * fraction).clamp(-limit, limit);
        if self.attack_timer > impact {
            return;
        }
        if self.weapon == Weapon::Stone {
            self.thrown = Some(self.launch_stone(target, space));
            self.advance_stone(dt - remaining, w);
        } else if let Some(target) = self.choose_target(space, 0.).or(target) {
            self.resolve_hit(target, self.p, feet, self.weapon, w);
        } else {
            self.say("前方没有可攻击的目标".into());
        }
    }
    pub fn pursuit_step(&mut self, dt: f32, w: &[Block]) {
        if self.mode == PlayMode::Invasion {
            self.pursuit = None;
            return;
        }
        let vehicle = self.current_vehicle();
        let in_vehicle = vehicle.is_some();
        let on_foot = !in_vehicle && !self.vehicle_action_active();
        let Some(pursuit) = &mut self.pursuit else {
            return;
        };
        let (guard, caught, escape, amount, summoned) = {
            let space = ContactSpace {
                walls: w,
                solids: &self.motion.solids,
                feet: self.h + street::ground(self.p),
            };
            let mut health = self.health;
            let mut attacker = pursuit.guard;
            let ready = pursuit.flash <= dt;
            pursuit.step(dt, self.p, self.velocity, space, vehicle, &mut health);
            if ready && pursuit.flash > 0. {
                self.raid.shot_sound = Some(match pursuit.tier {
                    0 => invasion::FirearmKind::Smg,
                    1 => invasion::FirearmKind::AssaultRifle,
                    _ => invasion::FirearmKind::Minigun,
                });
            }
            for guard in &mut pursuit.backup {
                if pursuit.caught > 0. {
                    break;
                }
                if guard.health <= 0. {
                    continue;
                }
                let before = health;
                guard.step(dt, self.p, self.velocity, space, vehicle, &mut health);
                if before > health {
                    attacker = guard.guard;
                }
                if guard.caught > 0. {
                    pursuit.caught = guard.caught;
                }
                if guard.guard.distance(self.p) < 45. {
                    pursuit.escape = 0.;
                }
            }
            // Concealment requires real cover. A height mismatch, a jump or
            // simply being out of striking range does not break line of sight.
            let hidden = on_foot
                && self.motion.stance != traversal::Stance::Stand
                && self.motion.grounded
                && self.motion.water <= 0.12
                && pursuit.team().all(|g| {
                    self.p.distance_squared(g.guard) > 36.
                        && ((g.elevation.is_none() && !clear_segment(w, self.p, g.guard, 0.))
                            || space
                                .solids
                                .iter()
                                .any(|s| s.between(self.p, g.guard, space.feet.max(g.level()))))
                });
            pursuit.hidden = if hidden { pursuit.hidden + dt } else { 0. };
            (
                attacker,
                pursuit.caught,
                pursuit.escape_progress(),
                (health < self.health).then_some(self.health - health),
                pursuit.take_summon_notice(),
            )
        };
        let police = pursuit.armed;
        if summoned {
            self.say(
                if police {
                    "汪警卫已召唤警车高速追赶"
                } else {
                    "汪警卫已召唤巡逻车追赶"
                }
                .into(),
            );
        }
        if let Some(amount) = amount {
            self.take_hit(guard, amount);
            self.say(format!("受到攻击，生命 -{:.0}", amount));
        }
        if caught > 0. {
            self.vehicle_action = None;
            self.vehicle_pending = None;
            self.driving = false;
            self.bike = false;
            self.scooter = false;
            self.velocity = Vec2::ZERO;
            self.attack_timer = 0.;
            self.thrown = None;
            self.dodge_timer = 0.;
        } else if escape >= 1. {
            self.pursuit = None;
            self.say("已摆脱汪警卫追捕".into());
        }
    }
    pub fn contacts(&mut self, old: Vec2, dt: f32, w: &[Block]) {
        if self.sightseeing()
            || self.mode == PlayMode::Invasion
            || self.event_active()
            || (!self.driving && !self.bike)
            || dt <= 0.
        {
            return;
        }
        // A rebound can reverse velocity before contacts are evaluated.
        // Sweep the actual movement, never the post-impact velocity.
        let v = (self.p - old) / dt;
        let speed = v.length();
        if speed < 0.12 {
            return;
        }
        if self.props.strike(old, self.p, v, self.driving) {
            self.motion.fx.hit(
                xyz(self.p + v.normalize() * 0.85, 0.6),
                -v.normalize(),
                speed,
            );
            self.velocity *= 0.68;
            self.say("设施损坏   /   注意减速".into());
        }
        let space = ContactSpace {
            walls: w,
            solids: &self.motion.solids,
            feet: self.h,
        };
        let mut impact = false;
        for i in 0..COUNT {
            if !self.crowd.available(i) {
                continue;
            }
            let who = self.crowd.walker(i, self.time);
            if self.p.distance_squared(who.p) > 20. {
                continue;
            }
            let a = self.crowd.walker(i, self.time - dt).p - old;
            if !touches(a, who.p - self.p, self.face, self.driving)
                || !space.reachable(self.p, who.p)
            {
                continue;
            }
            if speed < IMPACT_SPEED {
                // At walking speed let the pedestrian move aside, without
                // pinning the vehicle against the same person every tick.
                if (who.p - self.p).dot(v) >= 0. && self.crowd.people[i].is_none() {
                    self.crowd.alarm(None, self.time, old, who.p, 0., space);
                }
                continue;
            }
            self.motion
                .fx
                .hit(xyz(who.p, floor(who.p) + 0.75), -v.normalize(), speed);
            self.crowd.launch(i, self.time, who.p, v, space);
            impact = true;
        }
        if impact {
            // One live pursuit, even for multiple contacts in the same sweep.
            // A new incident breaks escape progress but preserves the pursuer.
            if let Some(chase) = &mut self.pursuit {
                chase.escape = 0.;
                chase.hidden = 0.;
            } else {
                self.pursuit = Some(Pursuit::new(self.p, w));
                self.say("碰撞行人，汪警卫正在追赶".into());
            }
        }
    }
    pub fn draw_people(&self, s: &mut Scene, eye: Vec2, in_sight: impl Fn(Vec2) -> bool) {
        if let Some(stone) = self.thrown {
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
            s.ball(stone.position(), Vec3::splat(0.077), 0x746e64);
        }
        for i in 0..COUNT {
            if self.mode == PlayMode::Invasion && self.raid.student_displaced(i) {
                continue;
            }
            let who = self.crowd.walker(i, self.time);
            if in_sight(who.p) {
                if let Some(flight) = self.crowd.people[i].and_then(|a| a.flight) {
                    Flight::draw_landing(s, who, flight.age, flight.h, flight.rest);
                    continue;
                }
                if self.crowd.dead(i) {
                    let at = self.crowd.people[i].and_then(|a| a.hit_at).unwrap_or(0.);
                    Flight::draw_landing(s, who, (self.time - at).clamp(0., 0.6), 0., 0.);
                    continue;
                }
                let pos = xyz(who.p, floor(who.p));
                if !s.needs_walker(pos) {
                    continue;
                }
                let (stride, ride) = self.crowd.motion(i);
                let near = who.p.distance_squared(eye) < 14. * 14.;
                if matches!(ride, Ride::Walk) && !(64..69).contains(&i) {
                    who.look
                        .draw_route(s, pos, who.face, (who.phase, who.stride), near);
                } else {
                    who.look
                        .draw(s, pos, who.face, (who.phase, stride), ride, near);
                }
                if let Some(health) = self.crowd.health(i) {
                    health_bar(s, who.p, floor(who.p) + 1.96, health);
                }
            }
        }
        for (i, &p) in POSTS.iter().enumerate() {
            if self.mode == PlayMode::Invasion
                && let Some((pos, yaw, stride)) = self.raid.responder(i)
            {
                if in_sight(pos) {
                    person(s, pos, floor(pos), yaw, stride, Ride::Walk, GUARD);
                }
                continue;
            }
            if self
                .pursuit
                .as_ref()
                .is_none_or(|chase| chase.at_post(i).is_none())
                && in_sight(p)
            {
                person(
                    s,
                    door(i),
                    floor(door(i)),
                    PI,
                    (0., 0.),
                    Ride::Ready(Weapon::Stick),
                    GUARD,
                );
            }
        }
        for pursuit in self.pursuit.iter().flat_map(Pursuit::team) {
            if let Some(car) = &pursuit.cruiser
                && in_sight(car.center)
            {
                car.draw(s, self.time);
            }
            if pursuit.in_car() || !in_sight(pursuit.guard) {
                continue;
            }
            person(
                s,
                pursuit.guard,
                pursuit.level(),
                pursuit.heading,
                (pursuit.stride, pursuit.run),
                pursuit.pose(),
                if pursuit.armed { POLICE } else { GUARD },
            );
            health_bar(
                s,
                pursuit.guard,
                pursuit.level() + 1.98,
                pursuit.health * 100. / pursuit.max_health(),
            );
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
            pursuit.draw_kit(s);
        }
    }
}

// For visual regression checks, record two real-time side views at 60 Hz.
#[cfg(not(target_arch = "wasm32"))]
pub const DEMO_FRAMES: usize = 330;
#[cfg(not(target_arch = "wasm32"))]
pub const VEHICLE_DEMO_FRAMES: usize = 220;
#[cfg(not(target_arch = "wasm32"))]
pub fn vehicle_demo(frame: usize, g: &mut Game, _scene: &Scene) -> Camera3D {
    const DT: f32 = 1. / 60.;
    if frame == 0 {
        *g = Game::default();
        g.p = pt(-12., -107.);
        g.yaw = 0.18;
        g.face = g.yaw;
        g.demo_vehicle_action(VehicleKind::Bike, true);
    } else if frame == 82 {
        g.demo_vehicle_action(VehicleKind::Bike, false);
    } else if frame == 154 {
        g.demo_vehicle_action(VehicleKind::Car, true);
    }
    g.time += DT;
    g.step_vehicle_action(DT);
    let target = xyz(g.p, street::ground(g.p) + 0.94) + Vec3::Y * 0.10;
    let angle = 1.04 + frame as f32 * 0.001;
    Camera3D {
        position: target + vec3(angle.sin(), 0.19, angle.cos()) * 4.15,
        target,
        up: Vec3::Y,
        z_near: 0.12,
        z_far: 1080.,
        fovy: 0.78,
        ..Default::default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn combat_demo(frame: usize, g: &mut Game, scene: &Scene) -> Camera3D {
    const DT: f32 = 1. / 60.;
    let throw = frame >= 174;
    let local = if throw { frame - 174 } else { frame };
    if local == 0 {
        *g = Game::default();
        if throw {
            g.weapon = Weapon::Stone;
            g.time = 1.1;
            g.p = student(69, g.time).p + pt(1.1, 4.25);
        } else {
            g.weapon = Weapon::Stick;
            g.time = 12.;
            g.p = student(0, g.time).p + Vec2::Y * 2.34;
        }
        g.nearby_solids(scene);
    }
    g.time += DT;
    g.step_people(DT, scene);
    g.advance_attack(DT, &scene.walls);
    g.attack_cooldown = (g.attack_cooldown - DT).max(0.);
    if local == 24 || (!throw && local == 87) {
        g.start_attack();
    }
    g.foot_step(DT, false, false);
    g.pursuit_step(DT, &scene.walls);
    let target = xyz(g.p, floor(g.p) + 1.06) - Vec3::Z * if throw { 2.0 } else { 0.68 };
    let angle = (if throw { 0.84 } else { 1.23 }) + local as f32 * 0.001;
    Camera3D {
        position: target + vec3(angle.sin(), 0.20, angle.cos()) * if throw { 5.7 } else { 3.95 },
        target,
        up: Vec3::Y,
        z_near: 0.12,
        z_far: 1080.,
        fovy: 0.8,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn space(walls: &[Block]) -> ContactSpace<'_> {
        ContactSpace {
            walls,
            solids: &[],
            feet: 0.,
        }
    }
    fn crossing(speed: f32) -> Game {
        Game {
            time: 3.2,
            bike: true,
            visited: 7,
            p: pt(-395.7, 44.),
            velocity: pt(0., -speed),
            ..Game::default()
        }
    }
    fn advance(g: &mut Game, w: &[Block]) {
        let prev = g.p - g.velocity * 0.05;
        g.road_step(prev, 0.05, w);
    }
    #[test]
    fn sightseeing_ignores_people_animals_and_attacks() {
        for (bike, scooter, driving) in [
            (true, false, false),
            (true, true, false),
            (false, false, true),
        ] {
            for speed in [1., 12.] {
                let mut g = Game {
                    mode: PlayMode::Sightseeing,
                    bike,
                    scooter,
                    driving,
                    ..crossing(speed)
                };
                for id in [69, FACULTY_START] {
                    let at = student(id, g.time).p;
                    g.p = at;
                    g.contacts(at - g.velocity * 0.05, 0.05, &[]);
                    assert!(g.crowd.people.iter().all(Option::is_none));
                    assert!(g.pursuit.is_none());
                    assert_eq!(g.velocity, pt(0., -speed));
                }
            }
        }
        let mut g = Game {
            mode: PlayMode::Sightseeing,
            ..Default::default()
        };
        let count = g.stones;
        for weapon in [Weapon::Fist, Weapon::Stick, Weapon::Stone] {
            g.weapon = weapon;
            g.start_attack();
            assert_eq!(g.attack_timer, 0.);
            g.advance_attack(1., &[]);
            for target in [
                Target::Student(0),
                Target::Student(FACULTY_START),
                Target::Animal(0),
            ] {
                let p = g.target_position(target, 0.).unwrap();
                g.resolve_hit(target, p + Vec2::Y * 0.5, floor(p), weapon, &[]);
            }
        }
        assert!(g.pursuit.is_none() && g.crowd.people.iter().all(Option::is_none));
        assert!(g.wildlife.animal_health(0).is_none() && g.thrown.is_none());
        assert_eq!(g.stones, count);
        g.take_hit(Vec2::ZERO, 10.);
        assert_eq!(g.health, 100.);
        for trial in [true, false] {
            g.reset_round(trial);
            assert!(g.sightseeing());
        }
        g.start_ride(&[], 1);
        assert!(g.sightseeing() && g.challenge.is_some());
    }
    #[test]
    fn pedestrian_contact_only_triggers_for_moving_vehicles() {
        let mut g = crossing(1.);
        let before = g.p;
        advance(&mut g, &[]);
        assert_eq!(g.p, before);
        assert!(g.pursuit.is_none() && g.velocity.length() > 0.);
        let mut walker = Game {
            bike: false,
            ..crossing(5.)
        };
        advance(&mut walker, &[]);
        assert!(walker.pursuit.is_none());
        let mut scooter = Game {
            scooter: true,
            ..crossing(5.)
        };
        advance(&mut scooter, &[]);
        assert!(scooter.pursuit.is_some() && scooter.velocity.length() > 0.);
        let mut car = Game {
            driving: true,
            bike: false,
            ..crossing(12.)
        };
        advance(&mut car, &[]);
        assert!(car.pursuit.is_some() && car.velocity.length() > 0.);
        assert!(touches(pt(-1., 0.), pt(1., 0.), 0., false));
        assert!(!touches(pt(0.72, -1.), pt(0.72, 1.), 0., false));
    }
    #[test]
    fn vehicle_collision_keeps_control_and_only_capture_ends_the_round() {
        let scene = world();
        for enter in [false, true] {
            let mut g = crossing(10.);
            g.first_person = true;
            let view = (g.yaw, g.pitch, g.zoom);
            advance(&mut g, &scene.walls);
            assert!(g.velocity.length() > 9. && g.eye_view() && !g.event_active());
            assert_eq!(view, (g.yaw, g.pitch, g.zoom));
            let here = g.p;
            g.visit_zhiyuan();
            assert_eq!(g.p, here);
            let start = g.pursuit.as_ref().unwrap().guard;
            assert_eq!(g.pursuit.as_ref().unwrap().post, 0);
            assert!(g.crowd.people[69].unwrap().flight.is_some());
            g.velocity = Vec2::ZERO; // choose to stop and wait
            let mut airborne = false;
            let mut moved = false;
            for _ in 0..1000 {
                let dt = 1. / 60.;
                g.time += dt;
                g.step_people(dt, &scene);
                g.pursuit_step(dt, &scene.walls);
                airborne |= g.crowd.people[69]
                    .unwrap()
                    .flight
                    .is_some_and(|f| f.h > 0.6);
                moved |= g.pursuit.as_ref().unwrap().guard.distance(start) > 1.8;
                if g.event_active() {
                    break;
                }
            }
            assert!(airborne && moved && g.event_active());
            assert!(g.pursuit.as_ref().unwrap().caught > 0.);
            g.request_vehicle(VehicleKind::Car, &scene);
            assert!(!g.vehicle_action_active());
            for _ in 0..300 {
                if !g.step_ending(1. / 60., enter) {
                    break;
                }
            }
            assert!(g.pursuit.is_none() && !g.bike && !g.driving);
            assert_eq!(g.p, START);
            assert_eq!(g.visited, 0);
            assert_eq!(g.velocity, Vec2::ZERO);
        }
    }
    #[test]
    fn car_hits_multiple_walkers_without_restarting_the_chase_or_relaunching_them() {
        let scene = Scene::default();
        let mut g = Game {
            driving: true,
            bike: false,
            face: PI / 2.,
            p: pt(-401., 44.),
            velocity: pt(12., 0.),
            ..crossing(12.)
        };
        g.contacts(g.p - pt(0.6, 0.), 0.05, &[]);
        let chase = g.pursuit.as_mut().unwrap();
        chase.health = 47.;
        chase.escape = 3.98;
        let guard = chase.guard;
        for _ in 0..14 {
            let old = g.p;
            g.time += 0.05;
            g.step_people(0.05, &scene);
            g.vehicle_step(0.05);
            g.contacts(old, 0.05, &[]);
            assert!(g.p.x > old.x && g.velocity.x > 11. && !g.event_active());
        }
        let first = g.crowd.people[85].unwrap().flight.unwrap();
        let second = g.crowd.people[69].unwrap().flight.unwrap();
        assert!(first.age > second.age && first.age > 0.43);
        let chase = g.pursuit.as_ref().unwrap();
        assert_eq!((chase.guard, chase.health, chase.escape), (guard, 47., 0.));
        for _ in 0..100 {
            g.time += 0.05;
            g.step_people(0.05, &scene);
        }
        assert!(g.crowd.available(85) && g.crowd.available(69));
    }
    #[test]
    fn passing_a_guard_does_not_stop_a_fast_vehicle_but_stopping_allows_arrest() {
        for car in [true, false] {
            let mut g = Game {
                driving: car,
                bike: !car,
                ..crossing(12.)
            };
            let mut chase = Pursuit::new(g.p, &[]);
            chase.guard = g.p + Vec2::X;
            g.pursuit = Some(chase);
            advance(&mut g, &[]);
            g.pursuit_step(0.02, &[]);
            assert!(!g.event_active() && g.velocity.length() > 10.);
            assert!(g.crowd.people[69].unwrap().flight.is_some());
            g.velocity = Vec2::ZERO;
            g.pursuit_step(0.02, &[]);
            assert!(g.event_active());
        }
    }
    #[test]
    fn moving_car_can_escape_and_mounting_does_not_prevent_capture() {
        let mut g = Game {
            driving: true,
            bike: false,
            ..crossing(18.)
        };
        advance(&mut g, &[]);
        assert!(g.pursuit.is_some());
        for _ in 0..300 {
            g.p += g.velocity * 0.05;
            g.pursuit_step(0.05, &[]);
            assert!(!g.event_active());
            if g.pursuit.is_none() {
                break;
            }
        }
        assert!(g.pursuit.is_none() && g.driving);
        let mut g = Game::default();
        let mut chase = Pursuit::new(g.p, &[]);
        chase.guard = g.p + Vec2::X;
        g.pursuit = Some(chase);
        g.request_vehicle(VehicleKind::Car, &Scene::default());
        assert!(g.vehicle_action_active());
        g.pursuit_step(0.02, &[]);
        assert!(g.event_active() && !g.vehicle_action_active());
    }
    #[test]
    fn walkways_and_guard_routes_avoid_buildings() {
        let s = world();
        let mut failures = vec![];
        for i in 0..COUNT {
            for t in 0..600 {
                let p = student(i, t as f32 * 0.55).p;
                if !clear(&s.walls, p, 0.28) {
                    failures.push((i, p));
                    break;
                }
            }
        }
        assert!(
            failures.is_empty(),
            "pedestrian lanes through buildings {failures:?}"
        );
        for i in 69..77 {
            let who = student(i, 3.2);
            let e = Pursuit::new(who.p, &s.walls);
            for pair in e.way.windows(2) {
                let q = slide(&s.walls, pair[0], pair[1] - pair[0], 0.25);
                assert!(q.distance(pair[1]) < 0.05, "guard route {i}: {:?}", e.way);
            }
        }
    }

    #[test]
    fn pursuit_allows_distance_but_contact_is_terminal() {
        let scene = world();
        let player = pt(-395.7, 44.);
        let mut chase = Pursuit::new(player, &scene.walls);
        let mut health = 100.;
        for _ in 0..60 {
            chase.step(
                1. / 60.,
                player + pt(0., -20.),
                Vec2::ZERO,
                space(&scene.walls),
                None,
                &mut health,
            );
            assert!(chase.guard.is_finite());
        }
        assert_eq!(chase.caught, 0.);
        chase.guard = player;
        chase.step(
            1. / 60.,
            player,
            Vec2::ZERO,
            space(&scene.walls),
            None,
            &mut health,
        );
        assert!(chase.caught > 0.);
    }

    #[test]
    fn stick_and_stone_have_distinct_reach_and_stun() {
        assert!(Weapon::Stone.range() > Weapon::Stick.range());
        let player = pt(-395.7, 44.);
        let mut chase = Pursuit::new(player, &[]);
        chase.guard = player + dir(0.) * 1.2;
        assert!(chase.strike(player, 0., Weapon::Stick, space(&[])));
        assert!(chase.stun > 0. && chase.hit_flash > 0.);
    }

    #[test]
    fn guard_attack_has_a_windup_and_damages_after_contact() {
        let player = pt(-395.7, 44.);
        let mut chase = Pursuit::new(player, &[]);
        chase.guard = player + dir(0.) * 1.8;
        let mut health = 100.;
        let mut saw_windup = false;
        for _ in 0..45 {
            chase.step(1. / 60., player, Vec2::ZERO, space(&[]), None, &mut health);
            saw_windup |= chase.guard_attack > 0.;
        }
        assert!(saw_windup && health < 100.);
    }
    #[test]
    fn police_drive_and_exit_on_open_campus_approaches() {
        let scene = world();
        for i in [0, 2, 3, 4, 5] {
            let mut game = Game {
                p: door(i) + Vec2::Y * 21.,
                ..Default::default()
            };
            game.nearby_solids(&scene);
            game.demo_police(&scene);
            assert!(game.pursuit.as_ref().unwrap().in_car());
            for _ in 0..160 {
                game.nearby_solids(&scene);
                game.pursuit_step(0.05, &scene.walls);
                if game.event_active() {
                    break;
                }
            }
            let p = game.pursuit.unwrap();
            assert!(
                !p.in_car() && p.caught > 0. && !p.shot,
                "post {i}: {:?}, {:?}",
                p.guard,
                p.way
            );
        }
    }
    #[test]
    fn police_stop_and_arrest_without_unprovoked_fire() {
        let player = door(1) + Vec2::Y * 34.;
        let mut g = Game {
            p: player,
            ..Default::default()
        };
        let mut chase = Pursuit::dispatch_police(g.p, space(&[]));
        let start = chase.guard;
        assert!(chase.in_car());
        let mut parked = None;
        for _ in 0..700 {
            let mut local = Vec::new();
            if let Some(car) = chase.parked_car() {
                assert_eq!(*parked.get_or_insert(car.p), car.p);
                assert!(!car.overlaps(chase.guard, GUARD_RADIUS, 0.1, 1.8));
                local.push(car);
            }
            chase.step(
                1. / 60.,
                player,
                Vec2::ZERO,
                ContactSpace {
                    solids: &local,
                    ..space(&[])
                },
                None,
                &mut g.health,
            );
            if chase.caught > 0. {
                break;
            }
        }
        assert!(parked.is_some_and(|p| p.distance(start) > 10.));
        assert!(chase.caught > 0. && !chase.shot && g.health == 100.);
    }
    #[test]
    fn narrow_gate_forces_a_stop_before_the_cruiser_crosses_it() {
        let p = door(1);
        let player = p + Vec2::Y * 42.;
        let walls = [-1., 1.].map(|sign| Block {
            p: p + pt(sign * 5.65, 16.),
            r: pt(5., 0.05),
        });
        let mut chase = Pursuit::dispatch_police(player, space(&walls));
        let mut health = 100.;
        assert!(chase.in_car());
        for _ in 0..180 {
            chase.step(0.02, player, Vec2::ZERO, space(&walls), None, &mut health);
            if let Some(car) = chase.parked_car() {
                assert!(car.p.y < p.y + 14.);
                assert!(clear(&walls, car.p, 2.3));
                return;
            }
        }
        panic!("cruiser did not park");
    }
    #[test]
    fn police_cannot_shoot_through_a_wall_or_up_to_another_floor() {
        let wall = [Block {
            p: pt(0., -3.),
            r: pt(4., 0.08),
        }];
        let mut police = Pursuit::new(Vec2::ZERO, &[]);
        police.armed = true;
        police.return_fire = true;
        police.guard = pt(0., -5.);
        let mut health = 100.;
        for ctx in [
            space(&wall),
            ContactSpace {
                feet: 3.,
                ..space(&[])
            },
        ] {
            police.step(0.02, Vec2::ZERO, Vec2::ZERO, ctx, None, &mut health);
            assert_eq!(health, 100.);
            assert!(!police.shot);
        }
    }
    #[test]
    fn distant_rooftop_pursuit_climbs_before_capture() {
        let p = Vec2::ZERO;
        let walls = [Block {
            p,
            r: Vec2::splat(6.),
        }];
        let solids = [traversal::Solid::new(p, 0., Vec2::splat(12.), 0., 9.)];
        let ctx = ContactSpace {
            walls: &walls,
            solids: &solids,
            feet: 9.,
        };
        let mut guard = Pursuit::new(p, &walls);
        guard.guard = pt(0., -155.);
        guard.closest = 10.;
        guard.repath = 0.;
        let mut hp = 100.;
        let mut mounted = false;
        for _ in 0..800 {
            guard.step(0.05, p, Vec2::ZERO, ctx, None, &mut hp);
            mounted |= guard.in_car();
            if guard.caught > 0. {
                break;
            }
            assert_eq!(guard.escape, 0.);
            if guard.level() < 8.9 {
                assert_eq!(hp, 100.);
                assert!(clear(&walls, guard.guard, 0.));
            }
        }
        assert!(
            mounted && guard.caught > 0. && guard.level() > 8.9,
            "{:?} {} {:?}",
            guard.guard,
            guard.level(),
            guard.last_target
        );
    }

    #[test]
    fn guard_radio_and_escalation_are_bounded_and_reset_with_the_chase() {
        let mut game = Game {
            p: door(1) + Vec2::Y,
            ..Game::default()
        };
        game.resolve_hit(Target::Post(1), game.p, 0., Weapon::Stick, &[]);
        let g = game.pursuit.as_mut().unwrap();
        assert_eq!(g.team().count(), 3);
        let posts: Vec<_> = g.backup.iter().map(|b| b.post).collect();
        g.call_posts(game.p, &[]);
        assert_eq!(g.team().count(), 3);
        assert_ne!(posts[0], posts[1]);
        for (tier, hp) in [(0, 100.), (1, 165.), (2, 245.), (2, 245.)] {
            g.health = 0.;
            g.escalate(game.p, space(&[]));
            assert!(g.armed && g.tier == tier && g.health == hp);
            assert_eq!(g.team().count(), 3);
        }
        g.cruiser = None;
        g.guard = game.p + Vec2::X * 42.;
        g.attack_cooldown = 0.;
        let mut hp = 100.;
        g.fire_at(0.32, game.p, space(&[]), &mut hp);
        assert_eq!(hp, 68.);
        g.fire_at(0.05, game.p, space(&[]), &mut hp);
        assert_eq!(hp, 68.);
        game.reset_round(false);
        assert!(game.pursuit.is_none());
    }

    #[test]
    fn guard_defeat_dispatches_a_live_pursuer_and_last_hit_is_clamped() {
        let mut g = Game {
            p: door(1) + Vec2::Y,
            ..Default::default()
        };
        let mut guard = Pursuit::new(g.p, &[]);
        guard.health = 5.;
        g.pursuit = Some(guard);
        g.resolve_hit(Target::Guard, g.p, 0., Weapon::Stick, &[]);
        let police = g.pursuit.as_ref().unwrap();
        assert!(police.armed && police.health == 100.);
        assert_eq!(g.combat_fx.numbers[0].amount, 5.);
    }
    #[test]
    fn lethal_player_damage_outside_a_chase_ends_and_resets_the_round() {
        let mut g = Game {
            p: pt(9., 7.),
            health: 3.,
            ..Default::default()
        };
        g.take_hit(g.p + Vec2::X, 7.);
        assert_eq!(g.health, 0.);
        assert!(g.event_active());
        assert_eq!(g.combat_fx.numbers[0].amount, 3.);
        assert_eq!(g.combat_fx.numbers[0].p.xz(), g.p);
        g.step_ending(0.7, true);
        assert!(g.event_active());
        g.step_ending(0., true);
        assert!(!g.event_active());
        assert_eq!(g.p, START);
        assert_eq!(g.health, 100.);
    }
    #[test]
    fn hiding_needs_six_continuous_seconds_behind_cover() {
        let mut g = Game {
            p: Vec2::ZERO,
            ..Default::default()
        };
        let mut chase = Pursuit::new(g.p, &[]);
        chase.guard = pt(0., -12.);
        chase.stun = 40.;
        g.pursuit = Some(chase);
        g.motion.grounded = true;
        let wall = [Block {
            p: pt(0., -3.),
            r: pt(4., 0.08),
        }];
        for _ in 0..130 {
            g.pursuit_step(0.05, &wall);
        }
        assert_eq!(g.pursuit.as_ref().unwrap().escape_progress(), 0.);
        g.change_stance(traversal::Stance::Squat);
        for _ in 0..80 {
            g.pursuit_step(0.05, &wall);
        }
        assert!(g.pursuit.as_ref().unwrap().escape_progress() > 0.6);
        g.pursuit_step(0.05, &[]);
        assert_eq!(g.pursuit.as_ref().unwrap().escape_progress(), 0.);
        g.change_stance(traversal::Stance::Crawl);
        for _ in 0..119 {
            g.pursuit_step(0.05, &wall);
        }
        assert!(g.pursuit.is_some());
        for _ in 0..2 {
            g.pursuit_step(0.05, &wall);
        }
        assert!(g.pursuit.is_none());
    }
    #[test]
    fn armed_police_returns_fire_after_being_attacked() {
        let player = Vec2::ZERO;
        let mut chase = Pursuit::new(player, &[]);
        chase.armed = true;
        chase.guard = pt(0., -1.48);
        let mut health = 100.;
        assert!(chase.strike(player, 0., Weapon::Stick, space(&[])));
        chase.step(0.9, player, Vec2::ZERO, space(&[]), None, &mut health);
        assert!(chase.shot && chase.caught > 0. && health <= 0.);
    }
    #[test]
    fn dispatch_reaches_players_outside_every_post_without_crossing_the_kiosk() {
        let scene = world();
        for (i, post) in POSTS.iter().enumerate() {
            // Prefer the far side of the kiosk, forcing an actual detour.
            let player = [-Vec2::Y, Vec2::X, -Vec2::X, Vec2::Y]
                .into_iter()
                .map(|axis| *post + axis * 6.)
                .find(|&p| clear(&scene.walls, p, 0.5))
                .unwrap();
            let mut chase = Pursuit::new(player, &scene.walls);
            assert_eq!(chase.post, i);
            assert_eq!(chase.guard, door(i));
            let mut health = 100.;
            for _ in 0..400 {
                let last = chase.guard;
                chase.step(
                    0.025,
                    player,
                    Vec2::ZERO,
                    space(&scene.walls),
                    None,
                    &mut health,
                );
                assert!(clear(&scene.walls, chase.guard, GUARD_RADIUS));
                assert!(last.distance(chase.guard) <= 0.097);
                if chase.caught > 0. {
                    break;
                }
            }
            assert!(
                chase.caught > 0.,
                "post {i}, player {player:?}, guard {:?}, path {:?}",
                chase.guard,
                chase.way
            );
        }
    }
    #[test]
    fn wall_or_floor_separation_prevents_catches_swings_and_throws() {
        let player = Vec2::ZERO;
        let guard = pt(0., -0.9);
        let wall = Block {
            p: guard * 0.5,
            r: pt(2., 0.05),
        };
        let boxes = [traversal::Solid::new(wall.p, 0.25, 2. * wall.r, 0., 1.8)];
        let walls = [wall];
        for ctx in [
            space(&walls),
            ContactSpace {
                solids: &boxes,
                ..space(&[])
            },
            ContactSpace {
                feet: 3.,
                ..space(&[])
            },
        ] {
            let mut chase = Pursuit::new(player, &[]);
            chase.guard = guard;
            chase.heading = PI;
            chase.guard_attack = SWING_TIME * 0.49;
            let mut health = 100.;
            for weapon in [Weapon::Fist, Weapon::Stick, Weapon::Stone] {
                assert!(!chase.strike(player, 0., weapon, ctx));
            }
            chase.step(0.04, player, Vec2::ZERO, ctx, None, &mut health);
            assert_eq!((health, chase.caught), (100., 0.));
        }
    }
    #[test]
    fn stun_disables_capture_and_knockback_respects_walls() {
        let mut chase = Pursuit::new(Vec2::ZERO, &[]);
        chase.guard = pt(0., -0.88);
        let walls = [Block {
            p: pt(0., -1.31),
            r: pt(3., 0.08),
        }];
        assert!(!chase.strike(Vec2::ZERO, PI, Weapon::Stone, space(&walls)));
        assert!(chase.strike(Vec2::ZERO, 0., Weapon::Stick, space(&walls)));
        assert!(clear(&walls, chase.guard, GUARD_RADIUS));
        let mut health = 100.;
        for _ in 0..30 {
            chase.step(
                0.02,
                Vec2::ZERO,
                Vec2::ZERO,
                space(&walls),
                None,
                &mut health,
            );
        }
        assert_eq!((health, chase.caught), (100., 0.));
        assert!(clear(&walls, chase.guard, GUARD_RADIUS));
    }
    #[test]
    fn guard_recoils_over_time_and_cannot_hit_a_player_beyond_the_tip() {
        let mut chase = Pursuit::new(Vec2::ZERO, &[]);
        chase.guard = pt(0., -1.48);
        let mut health = 100.;
        assert!(chase.strike(Vec2::ZERO, 0., Weapon::Stick, space(&[])));
        assert_eq!(chase.guard, pt(0., -1.48));
        for _ in 0..12 {
            let last = chase.guard;
            chase.step(
                1. / 60.,
                Vec2::ZERO,
                Vec2::ZERO,
                space(&[]),
                None,
                &mut health,
            );
            assert!(chase.guard.distance(last) < 0.065);
        }
        assert!((chase.guard.y + 1.90).abs() < 0.001);
        chase.stun = 0.;
        chase.guard_attack = SWING_TIME * 0.55;
        chase.heading = PI;
        chase.step(0.04, Vec2::ZERO, Vec2::ZERO, space(&[]), None, &mut health);
        assert!(chase.guard_attack_hit);
        assert_eq!(health, 100.);
    }
    #[test]
    fn stone_leaves_the_hand_once_and_hits_only_after_flight() {
        let mut g = Game {
            weapon: Weapon::Stone,
            p: door(1) + Vec2::Y * 5.,
            ..Game::default()
        };
        g.start_attack();
        g.advance_attack(0.21, &[]);
        assert!(g.pursuit.is_none() && g.stones == 6);
        g.advance_attack(0.09, &[]);
        assert!(g.thrown.is_some() && g.stones == 6 && g.pursuit.is_none());
        g.advance_attack(0.25, &[]);
        assert!(g.thrown.is_none() && g.pursuit.is_some());
        assert_eq!(g.stones, 6);
        let p = g.p;
        g.watch_next();
        g.visit_zhiyuan();
        g.visit(1, true);
        assert_eq!(g.p, p);
        g.pursuit = None;
        g.reset_motion();
        g.start_attack();
        g.reset_motion();
        g.advance_attack(1., &[]);
        assert_eq!(g.stones, 6);
        assert!(g.pursuit.is_none());
    }
    #[test]
    fn rounds_start_empty_handed_and_tab_cycles_back_to_fists() {
        let mut g = Game::default();
        assert_eq!(g.weapon, Weapon::Fist);
        assert!(matches!(g.body_pose(), Ride::Walk));
        assert_eq!(g.weapon.next(), Weapon::Stick);
        assert_eq!(Weapon::Stick.next(), Weapon::Stone);
        assert_eq!(Weapon::Stone.next(), Weapon::Fist);
        g.weapon = Weapon::Stone;
        g.reset_round(false);
        assert_eq!(g.weapon, Weapon::Fist);
        assert!(matches!(g.body_pose(), Ride::Walk));
        let target = g.p + dir(g.yaw) * 1.4;
        assert!(!space(&[]).aimed(g.p, g.yaw, target, g.weapon));
        assert!(space(&[]).aimed(g.p, g.yaw, target, Weapon::Stick));
        g.stones = 0;
        g.start_attack();
        assert!(g.attack_timer > 0.);
        assert!(matches!(g.body_pose(), Ride::Action(p) if p.held().is_none()));
    }

    #[test]
    fn successful_escape_requires_sustained_distance_gain() {
        let start = door(1);
        // Keep the chase in a narrow walkway (< 4m wide) so the guard remains
        // on foot while testing the sustained distance-gain escape timer.
        let walls = [-1., 1.].map(|sign| Block {
            p: start + pt(sign * 3.2, 65.),
            r: pt(1.5, 75.),
        });
        let mut g = Game {
            p: start + Vec2::Y * 10.,
            ..Game::default()
        };
        g.pursuit = Some(Pursuit::new(g.p, &walls));
        g.velocity = Vec2::Y * 7.7;
        for _ in 0..200 {
            g.p += g.velocity * 0.05;
            g.pursuit_step(0.05, &walls);
        }
        assert!(g.pursuit.is_some());
        for _ in 0..100 {
            g.p += g.velocity * 0.05;
            g.pursuit_step(0.05, &walls);
        }
        assert!(g.pursuit.is_none() && g.health == 100.);
    }
    #[test]
    fn no_swept_vehicle_movement_means_no_impact() {
        let mut g = crossing(10.);
        g.contacts(g.p, 0.05, &[]);
        assert!(g.pursuit.is_none());
        let first = g.p - g.velocity * 0.05;
        g.h = 3.5;
        g.contacts(first, 0.05, &[]);
        assert!(g.pursuit.is_none());
    }
    #[test]
    fn guard_routes_around_a_physical_barrier_missing_from_the_map() {
        let player = pt(0., -3.);
        let mut chase = Pursuit::new(player, &[]);
        chase.guard = pt(0., 3.);
        chase.plan(&[], player, Vec2::ZERO);
        let block = traversal::Solid::new(Vec2::ZERO, 0., pt(2., 0.09), 0., 2.);
        let solids = [block];
        let ctx = ContactSpace {
            solids: &solids,
            ..space(&[])
        };
        let mut health = 100.;
        for _ in 0..500 {
            chase.step(0.02, player, Vec2::ZERO, ctx, None, &mut health);
            assert!(!ctx.obstructed(chase.guard));
            if chase.caught > 0. {
                break;
            }
        }
        assert!(chase.caught > 0., "{:?} {:?}", chase.guard, chase.way);
    }
    #[test]
    fn moving_student_can_be_hit_before_and_during_pursuit_at_different_frame_rates() {
        let scene = world();
        for fps in [20, 60, 144] {
            for weapon in [Weapon::Fist, Weapon::Stick, Weapon::Stone] {
                let mut g = Game {
                    time: 12.,
                    weapon,
                    face: PI * 0.5,
                    yaw: 0.,
                    p: student(0, 12.).p
                        + Vec2::Y
                            * match weapon {
                                Weapon::Fist => 1.0,
                                Weapon::Stick => 1.66,
                                Weapon::Stone => 5.4,
                            },
                    ..Game::default()
                };
                g.nearby_solids(&scene);
                let dt = 1. / fps as f32;
                for attempt in 0..2 {
                    let before = g.time;
                    let mut first_hit = None;
                    let mut peak = 0f32;
                    let mut last = g.crowd.walker(0, g.time).p;
                    g.start_attack();
                    for _ in 0..fps {
                        g.time += dt;
                        g.advance_attack(dt, &scene.walls);
                        g.attack_cooldown = (g.attack_cooldown - dt).max(0.);
                        g.pursuit_step(dt, &scene.walls);
                        if let Some(at) = g.crowd.people[0]
                            .and_then(|r| r.hit_at)
                            .filter(|&at| at > before)
                        {
                            assert_eq!(at, *first_hit.get_or_insert(at));
                        }
                        let who = g.crowd.walker(0, g.time);
                        assert!(last.distance(who.p) < dt * 4.5 + 0.001);
                        peak = peak.max(who.reaction);
                        last = who.p;
                    }
                    assert!(
                        first_hit.is_some() && peak > 0.67,
                        "{fps} {weapon:?} attempt {attempt} {}",
                        g.toast
                    );
                    assert!(g.pursuit.is_some() && !g.event_active());
                    assert_eq!(
                        g.crowd
                            .people
                            .iter()
                            .flatten()
                            .filter(|a| a.hit_at.is_some())
                            .count(),
                        1
                    );
                    assert!(g.crowd.walker(0, g.time + 0.75).reaction < 0.001);
                    assert_eq!(g.crowd.walker(1, g.time).p, student(1, g.time).p);
                }
                assert_eq!(g.stones, 6);
            }
        }
    }

    #[test]
    fn students_behind_barriers_are_not_hit_and_knockback_stops_at_walls() {
        let time = 12.;
        let p = student(0, time).p;
        let wall = |z| Block {
            p: p + Vec2::Y * z,
            r: pt(3., 0.05),
        };
        for weapon in [Weapon::Fist, Weapon::Stick, Weapon::Stone] {
            let mut g = Game {
                time,
                weapon,
                p: p + Vec2::Y * 1.0,
                ..Game::default()
            };
            g.start_attack();
            g.advance_attack(0.7, &[wall(0.75)]);
            assert!(g.pursuit.is_none() && g.crowd.people.iter().all(Option::is_none));
            let barrier = Scene {
                walls: vec![wall(-0.61)],
                ..Default::default()
            };
            g.crowd.alarm(
                Some(0),
                time,
                g.p,
                p,
                weapon.reaction(),
                space(&barrier.walls),
            );
            for tick in 0..36 {
                g.time = time + tick as f32 / 60.;
                g.step_people(1. / 60., &barrier);
                let who = g.crowd.walker(0, g.time);
                assert!(clear(&[wall(-0.61)], who.p, 0.28));
            }
        }
    }

    #[test]
    fn stone_tracks_crossing_student_until_release_and_misses_if_blocked_in_flight() {
        let mut g = Game {
            time: 3.2,
            weapon: Weapon::Stone,
            p: student(69, 3.2).p + Vec2::Y * 4.,
            ..Game::default()
        };
        g.start_attack();
        g.time += 0.30;
        g.advance_attack(0.30, &[]);
        let stone = g.thrown.unwrap();
        assert!(matches!(stone.target, Some(Target::Student(69))));
        assert!(stone.position().distance(stone.from) < 0.2);
        assert!(stone.to.x > student(69, g.time).p.x);
        let wall = Block {
            p: g.p - Vec2::Y * 2.,
            r: pt(3., 0.05),
        };
        g.time += 0.2;
        g.advance_attack(0.2, &[wall]);
        assert!(g.thrown.is_none() && g.pursuit.is_none());
        assert!(g.crowd.people[69].is_none());
        assert_eq!(g.toast, "石子未命中");
    }

    #[test]
    fn nearby_students_keep_fleeing_after_the_hit() {
        let scene = world();
        let time = 12.;
        let target = student(0, time).p;
        let mut g = Game {
            time,
            p: target + Vec2::Y * 1.66,
            face: PI * 0.5,
            ..Game::default()
        };
        g.nearby_solids(&scene);
        g.crowd.alarm(
            Some(0),
            time,
            g.p,
            target,
            Weapon::Stick.reaction(),
            space(&scene.walls),
        );
        let alerted = g
            .crowd
            .people
            .iter()
            .flatten()
            .filter(|a| a.hit_at.is_none())
            .count();
        assert!(alerted >= 1, "no nearby witness reacted");
        for _ in 0..90 {
            g.time += 1. / 60.;
            g.step_people(1. / 60., &scene);
        }
        let witness = g
            .crowd
            .people
            .iter()
            .enumerate()
            .find_map(|(i, a)| a.filter(|a| a.hit_at.is_none()).map(|_| i))
            .expect("witness disappeared");
        let who = g.crowd.walker(witness, g.time);
        let ordinary = student(witness, g.time);
        assert!(who.p.distance(ordinary.p) > 0.25 || who.phase > ordinary.phase + 0.4);
        assert!(g.crowd.people[witness].is_some());
    }

    #[test]
    fn moving_runner_and_local_student_use_the_same_contacts_as_their_models() {
        let scene = world();
        for i in [64, 93] {
            let time = 7.;
            let who = student(i, time + SWING_TIME * Weapon::Stick.impact());
            let mut g = Game {
                time,
                weapon: Weapon::Stick,
                p: who.p + dir(who.face) * 1.36,
                yaw: who.face + PI,
                ..Game::default()
            };
            g.h = floor(g.p);
            g.nearby_solids(&scene);
            g.start_attack();
            for _ in 0..18 {
                g.time += 1. / 60.;
                g.advance_attack(1. / 60., &scene.walls);
            }
            assert!(g.crowd.people[i].is_some(), "{i} {}", g.toast);
            assert!(g.pursuit.is_some());
        }
    }

    #[test]
    fn guard_summons_patrol_vehicle_when_player_is_far_and_closes_gap() {
        let player = door(1) + Vec2::Y * 38.;
        let mut chase = Pursuit::new(player, &[]);
        let start = chase.guard;
        let mut health = 100.;
        assert!(!chase.in_car());
        chase.step(1. / 60., player, Vec2::ZERO, space(&[]), None, &mut health);
        assert!(chase.in_car());
        assert_eq!(
            chase.cruiser.as_ref().unwrap().kind,
            patrol::CruiserKind::Guard
        );
        assert_eq!(chase.who(), "巡逻车");
        assert!(chase.take_summon_notice());
        let mut parked = None;
        for _ in 0..600 {
            let mut local = Vec::new();
            if let Some(car) = chase.parked_car() {
                parked.get_or_insert(car.p);
                local.push(car);
            }
            chase.step(
                1. / 60.,
                player,
                Vec2::ZERO,
                ContactSpace {
                    solids: &local,
                    ..space(&[])
                },
                None,
                &mut health,
            );
            if chase.caught > 0. {
                break;
            }
        }
        let parked = parked.expect("guard patrol car did not park near player");
        assert!(parked.distance(start) > 20.);
        assert!(parked.distance(player) <= 10.5);
        assert!(!chase.in_car());
        assert_eq!(chase.who(), "汪警卫");
        assert!(chase.caught > 0.);
    }

    #[test]
    fn police_resummons_cruiser_when_player_escapes_far_after_parking() {
        let player = door(1) + Vec2::Y * 34.;
        let mut chase = Pursuit::dispatch_police(player, space(&[]));
        assert!(chase.in_car());
        chase.cruiser.as_mut().unwrap().parked = true;
        chase.summon_cd = 0.;
        assert!(!chase.in_car());
        let far = chase.guard + Vec2::Y * 40.;
        let mut health = 100.;
        chase.step(1. / 60., far, Vec2::ZERO, space(&[]), None, &mut health);
        assert!(chase.in_car());
        assert_eq!(
            chase.cruiser.as_ref().unwrap().kind,
            patrol::CruiserKind::Police
        );
        assert_eq!(chase.who(), "警车");
        assert!(chase.take_summon_notice());
    }

    #[test]
    fn pursuer_does_not_summon_vehicle_inside_narrow_corridor() {
        let start = door(1);
        let player = start + Vec2::Y * 40.;
        let walls = [-1., 1.].map(|sign| Block {
            p: start + pt(sign * 1.9, 10.),
            r: pt(0.2, 20.),
        });
        let mut guard = Pursuit::new(player, &walls);
        let mut police = Pursuit::dispatch_police(player, space(&walls));
        let mut health = 100.;
        for _ in 0..30 {
            guard.step(
                1. / 60.,
                player,
                Vec2::ZERO,
                space(&walls),
                None,
                &mut health,
            );
            police.step(
                1. / 60.,
                player,
                Vec2::ZERO,
                space(&walls),
                None,
                &mut health,
            );
            assert!(!guard.in_car());
            assert!(!police.in_car());
        }
    }

    #[test]
    fn guard_and_police_can_arrest_player_inside_car_and_pull_them_out() {
        for armed in [false, true] {
            let mut g = Game {
                driving: true,
                bike: false,
                p: pt(0., 0.),
                velocity: pt(0., -3.0), // slow rolling car
                ..Game::default()
            };
            let mut chase = if armed {
                let mut c = Pursuit::new(g.p, &[]);
                c.armed = true;
                c
            } else {
                Pursuit::new(g.p, &[])
            };
            // Standing beside the car door (~2.1m from center, outside old 1.24m radius)
            chase.guard = g.p + pt(2.1, 0.);
            g.pursuit = Some(chase);
            g.pursuit_step(0.05, &[]);
            assert!(
                g.event_active(),
                "armed={armed} should arrest player in car at door distance"
            );
            assert!(!g.driving && !g.bike && !g.scooter);
        }
    }

    #[test]
    fn stones_are_unlimited_even_when_counter_is_zero() {
        let mut g = Game {
            weapon: Weapon::Stone,
            stones: 0,
            ..Game::default()
        };
        assert!(matches!(g.body_pose(), Ride::Ready(Weapon::Stone)));
        for _ in 0..8 {
            g.start_attack();
            assert!(g.attack_timer > 0.);
            g.advance_attack(0.35, &[]);
            g.advance_attack(0.6, &[]);
            g.attack_cooldown = 0.;
        }
        assert_eq!(g.stones, 0);
    }

    #[test]
    fn melee_fist_reaches_guard_beyond_grab_distance_and_tracks_slight_turn() {
        let gp = door(1);
        let mut g = Game {
            weapon: Weapon::Fist,
            p: gp + vec2(0., 1.50),
            yaw: 1.15, // off-axis outside old 0.65 cone, inside new 0.15 cone
            face: 0.,
            ..Game::default()
        };
        g.h = floor(g.p);
        g.pursuit = Some(Pursuit::new(g.p, &[]));
        g.start_attack();
        // Player slightly corrects camera heading toward the guard during windup.
        g.yaw = 0.0;
        for _ in 0..24 {
            g.advance_attack(1. / 60., &[]);
        }
        assert!(
            g.pursuit.as_ref().unwrap().health < 100.,
            "fist should hit guard at 1.50m beyond 1.24m grab distance: {}",
            g.toast
        );
    }

    #[test]
    fn melee_hits_walker_even_when_target_steps_during_windup() {
        let scene = world();
        let time = 12.;
        let start_pos = student(0, time).p;
        // Player stands 1.45m away facing the walker's position at click time.
        let mut g = Game {
            time,
            weapon: Weapon::Fist,
            p: start_pos + vec2(0., 1.45),
            yaw: 0.,
            face: 0.,
            ..Game::default()
        };
        g.h = floor(g.p);
        g.nearby_solids(&scene);
        g.start_attack();
        for _ in 0..30 {
            g.time += 1. / 60.;
            g.advance_attack(1. / 60., &scene.walls);
        }
        assert!(
            g.crowd.people[0].is_some(),
            "fist missed stepping walker: {}",
            g.toast
        );
        assert!(g.pursuit.is_some());
    }
}
