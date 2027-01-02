//! Contact geometry comes from the same local coordinates as the scene mesh.
//! The broad 2D footprints are still used for routing and pedestrian AI.
use super::*;
pub(crate) mod dive;
mod fall;
mod jump;
pub(crate) use jump::AirPose;
mod spill;
pub(crate) use spill::Spill;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub p: Vec2,
    pub radius: Vec2,
    pub(crate) axis: Vec2,
    pub base: f32,
    pub top: f32,
}
impl Solid {
    pub fn new(p: Vec2, angle: f32, size: Vec2, base: f32, top: f32) -> Self {
        Self {
            p,
            radius: size * 0.5,
            axis: dir(angle).perp(),
            base,
            top,
        }
    }
    pub fn rotate(&mut self, angle: f32) {
        self.axis = Vec2::from_angle(angle).rotate(self.axis);
    }
    #[cfg(local_mj)]
    pub(crate) fn closest_point(self, p: Vec2) -> Vec2 {
        let d = p - self.p;
        self.p
            + self.axis * d.dot(self.axis).clamp(-self.radius.x, self.radius.x)
            + self.axis.perp() * d.dot(self.axis.perp()).clamp(-self.radius.y, self.radius.y)
    }
    pub(crate) fn gap(self, p: Vec2) -> f32 {
        let d = p - self.p;
        let q = pt(d.dot(self.axis), d.dot(self.axis.perp())).abs() - self.radius;
        q.max(Vec2::ZERO).length() + q.max_element().min(0.)
    }
    pub(crate) fn guard_wall(self, s: &mut Scene) {
        s.oriented_wall(
            self.p,
            self.axis.y.atan2(self.axis.x),
            self.radius.x * 2.,
            self.radius.y * 2.,
        );
    }
    pub(crate) fn between(self, from: Vec2, to: Vec2, ground: f32) -> bool {
        if self.top <= ground + 0.45 || self.base >= ground + 1.53 {
            return false;
        }
        self.crosses_footprint(from, to, 0.035)
    }
    pub(crate) fn crosses_footprint(self, from: Vec2, to: Vec2, margin: f32) -> bool {
        let local = |v: Vec2| pt(v.dot(self.axis), v.dot(self.axis.perp()));
        let half = local(to - from) * 0.5;
        let mid = local((from + to) * 0.5 - self.p);
        let radius = self.radius + Vec2::splat(margin);
        mid.abs().cmple(half.abs() + radius).all()
            && mid.dot(half.perp()).abs() <= radius.dot(half.perp().abs())
    }
    pub(crate) fn overlaps(self, p: Vec2, r: f32, feet: f32, head: f32) -> bool {
        self.top > feet + 0.004 && self.base < head - 0.004 && self.gap(p) < r
    }
}
// Index immutable fixtures once, after all building rotations. A query covers
// the player neighbourhood (16 m) and a crowd patch (23 m). The original
// insertion order matters at overlapping steps, ledges and doorways.
const CONTACT_TILE: f32 = 16.;
const CONTACT_MARGIN: f32 = 24.;
pub(crate) struct ContactGrid {
    count: usize,
    tiles: std::collections::HashMap<(i32, i32), Vec<u32>>,
}
impl ContactGrid {
    fn key(p: Vec2) -> (i32, i32) {
        let tile = (p / CONTACT_TILE).floor();
        (tile.x as i32, tile.y as i32)
    }
    pub(crate) fn new(solids: &[Solid]) -> Self {
        let mut grid = Self {
            count: solids.len(),
            tiles: Default::default(),
        };
        for (i, s) in solids.iter().enumerate() {
            let half = Vec2::splat(s.radius.x + s.radius.y + CONTACT_MARGIN);
            let (x0, y0) = Self::key(s.p - half);
            let (x1, y1) = Self::key(s.p + half);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    grid.tiles.entry((x, y)).or_default().push(i as u32);
                }
            }
        }
        grid
    }
}
impl Scene {
    pub(crate) fn contact_candidates(&self, p: Vec2) -> impl Iterator<Item = Solid> + '_ {
        let solids = self.solids.as_deref().unwrap_or_default();
        let grid = self
            .contacts_grid
            .as_ref()
            .filter(|grid| grid.count == solids.len());
        let ids = grid.and_then(|g| g.tiles.get(&ContactGrid::key(p)));
        let fallback = if grid.is_none() { solids } else { &[] };
        ids.into_iter()
            .flatten()
            .map(|&id| solids[id as usize])
            .chain(fallback.iter().copied())
    }
    pub fn stage() -> Self {
        Self {
            solids: Some(Vec::new()),
            ..Default::default()
        }
    }
    pub fn collider(&mut self, center: Vec3, size: Vec3) {
        if let Some(list) = &mut self.solids {
            let mid = self.origin + Quat::from_rotation_y(-self.yaw) * center;
            let bottom = mid.y - size.y * 0.5;
            let top = bottom + size.y;
            if top > 0.09 && size.x.max(size.z) > 0.09 && size.x.min(size.z) > 0.023 {
                list.push(Solid::new(mid.xz(), self.yaw, size.xz(), bottom, top));
            }
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stance {
    #[default]
    Stand,
    Squat,
    Crawl,
}
impl Stance {
    pub(crate) fn height(self) -> f32 {
        match self {
            Self::Stand => 1.87,
            Self::Squat => 1.27,
            Self::Crawl => 0.57,
        }
    }
    pub(crate) fn length(self) -> f32 {
        if self == Self::Crawl { 0.71 } else { 0. }
    }
}
#[derive(Clone, Copy, Debug)]
struct Climb {
    start: Vec2,
    end: Vec2,
    low: f32,
    high: f32,
    age: f32,
    duration: f32,
    edge: Vec2,
    plant: Option<Vec2>,
}
impl Climb {
    fn lift_end(self) -> f32 {
        0.44 + 0.09 * (self.high - self.low)
    }
}
/// Only the controller can distinguish a push from walking off a ledge.
/// The mixer drains one event per update, including while muted. Capture
/// the launch point before horizontal integration can cross a material seam.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FootCue {
    PushOff { p: Vec2, h: f32, water: f32 },
    Land(f32), // vertical contact speed, m/s
    Splash(f32),
}

#[derive(Default)]
pub struct Motion {
    pub stance: Stance,
    crouch: f32,
    crawl: f32,
    pub grounded: bool,
    pub step_speed: f32,
    pub(crate) foot_cue: Option<FootCue>,
    pub(crate) follow: crate::models::gait::Follow,
    jump_buffer: f32,
    air_grab: f32,
    approach_speed: f32,
    current: Option<Climb>,
    takeoff: Option<Climb>,
    pub solids: Vec<Solid>,
    // Living actors obstruct horizontal motion only. They are never ledges,
    // stair supports, climb grips or obstacles to the third-person camera.
    pub(crate) pedestrians: Vec<(Vec2, f32)>,
    pub hint: &'static str,
    landing: f32,
    jump_cycle: jump::Jump,
    pub(crate) air: AirPose,
    fatal_fall: Option<f32>,
    pub(crate) spill: Option<Spill>,
    pub(crate) crash: incident::crash::Reaction,
    pub(crate) wall_hit: incident::crash::Hit,
    pub water: f32,
    pub(crate) dive: dive::Dive,
    pub fx: effects::Effects,
}
pub(crate) fn ease(u: f32) -> f32 {
    let a = u.clamp(0., 1.);
    a * a * (3. - 2. * a)
}
fn water(p: Vec2, h: f32) -> f32 {
    if h > 0.01 { 0. } else { lake::depth(p) }
}
const R: f32 = 0.29;
const WALK_STEP: f32 = 0.255;
const MANTLE_HOLD: f32 = 0.14;
const JUMP_BUFFER: f32 = 0.155;
const DODGE_TIME: f32 = 0.36;
const GRAVITY: f32 = 15.;
fn fits(boxes: &[Solid], p: Vec2, face: f32, stance: Stance, y: f32) -> bool {
    let len = stance.length();
    let d = dir(face) * len;
    boxes.iter().all(|b| {
        if b.base >= y + stance.height() - 0.004 || b.top <= y + 0.004 {
            return true;
        }
        if len == 0. {
            return b.gap(p) >= R;
        }
        (-2..=2).all(|j| b.gap(p + d * (j as f32 * 0.5)) >= 0.248)
    })
}
pub(crate) fn surface_height(p: Vec2, ceiling: f32) -> f32 {
    if p.y < -300. {
        lake::support(p, ceiling) + boxue::grade(p)
    } else {
        boxue::grade(p) + campus::grade(p) + residence::courtyard_height(p)
    }
}

// Vehicles use the bridge deck as their contact surface even when its crown
// is above the under-bridge clearance used by swimmers and pedestrians.
pub(crate) fn vehicle_ground(p: Vec2) -> f32 {
    if p.y < -300. {
        lake::deck(p) + boxue::grade(p)
    } else {
        surface_height(p, 99.)
    }
}
fn support(boxes: &[Solid], p: Vec2, max: f32) -> f32 {
    boxes
        .iter()
        .filter(|b| b.top <= max + 0.004 && b.gap(p) < R)
        .map(|b| b.top)
        .fold(surface_height(p, max), f32::max)
}

impl Motion {
    fn push_off(&mut self, p: Vec2, h: f32, phase: f32) {
        self.jump_cycle.launch(phase);
        self.air = AirPose::default();
        self.landing = 0.;
        self.foot_cue = Some(FootCue::PushOff {
            p,
            h,
            water: self.water,
        });
        self.grounded = false;
        self.jump_buffer = 0.;
    }

    pub fn climbing(&self) -> bool {
        self.current.is_some() || self.takeoff.is_some()
    }
    pub(crate) fn mantle_phase(&self) -> Option<(f32, f32, Vec3)> {
        let c = self.current?;
        Some((
            (c.age / c.duration).clamp(0., 1.),
            c.high - c.low,
            xyz(c.edge, c.high),
        ))
    }
    pub fn can_ride(&self) -> bool {
        !self.climbing()
            && self.stance == Stance::Stand
            && self.water < 0.05
            && self.crouch < 0.02
            && self.crawl < 0.02
    }
    pub fn name(&self) -> &'static str {
        if self.climbing() {
            "攀爬"
        } else if self.dive.submerged() {
            "潜水"
        } else if self.water >= 0.62 {
            if self.fx.pace > 0.17 {
                "游泳"
            } else {
                "踩水"
            }
        } else if self.water > 0.05 {
            "涉水"
        } else if !self.grounded && !self.solids.is_empty() {
            "腾空"
        } else {
            match self.stance {
                Stance::Stand => "步行",
                Stance::Squat => "下蹲",
                Stance::Crawl => "匍匐",
            }
        }
    }
    pub fn speed(&self, run: bool) -> f32 {
        let pace = match self.stance {
            Stance::Stand if run => 7.7,
            Stance::Stand => 4.2,
            Stance::Squat => 1.92,
            Stance::Crawl => 0.91,
        };
        pace + ((if run { 2.64 } else { 1.55 }) - pace) * self.water
    }
    pub fn camera_scale(&self) -> f32 {
        (1. - self.water * 0.77) * (1. - self.crouch * 0.55 - self.crawl * 0.91)
    }
    pub fn eye(&self) -> f32 {
        1.02 - 0.84 * self.water - self.crouch * 0.45 - self.crawl * 0.747 - self.landing * 0.09
    }
    pub fn head_height(&self) -> f32 {
        // Feet clear the lip before the hips extend. Let the eye rise over
        // the whole motion, with the same offset for aiming and rendering.
        let tuck = self.current.filter(|c| c.plant.is_some()).map_or(0., |c| {
            let phase = c.age / c.duration;
            (c.high - c.low).min(1.1) * (ease(phase / c.lift_end()) - ease(phase))
        });
        let dry = 1.66 - 0.59 * self.crouch - 1.29 * self.crawl - 0.12 * self.landing - tuck;
        let swim = 0.24 + 0.028 * self.fx.pace * (self.fx.stroke * 2.).sin();
        dry + (swim - dry) * self.water - self.dive.depth
    }
    pub fn camera_hit(&self, p: Vec2, level: f32) -> bool {
        lake::camera_hit(p, level)
            || level < boxue::grade(p) + 0.13
            || self
                .solids
                .iter()
                .any(|b| b.overlaps(p, 0.125, level - 0.12, level + 0.12))
    }
    fn ledge(&self, p: Vec2, face: f32, y: f32, reach: f32) -> Option<Climb> {
        let d = dir(face);
        let mut best = None;
        let mut distance = f32::INFINITY;
        for b in &self.solids {
            let rise = b.top - y;
            if !(0.26..=reach).contains(&rise) || b.gap(p) > 1.02 || b.gap(p) < 0.05 {
                continue;
            }
            let Some(edge) = (1..=13)
                .map(|i| i as f32 * 0.08)
                .find(|&k| b.gap(p + d * k) < 0.)
            else {
                continue;
            };
            if edge >= distance {
                continue;
            }
            let Some(target) = [0.46, 0.36, 0.26, 0.17, 0.095]
                .into_iter()
                .map(|k| p + d * (edge + k))
                .find(|&q| b.gap(q) < -0.058 && fits(&self.solids, q, face, Stance::Stand, b.top))
            else {
                continue;
            };
            // Check the whole swept volume. A lintel above the hands can
            // stop a pull-up even when the landing itself is clear.
            if !fits(&self.solids, p, face, Stance::Stand, y)
                || self.solids.iter().any(|other| {
                    other.overlaps(p, R, y, b.top + 1.29)
                        || (1..=10).any(|j| {
                            other.overlaps(p.lerp(target, j as f32 * 0.1), R, b.top, b.top + 1.35)
                        })
                })
            {
                continue;
            }
            best = Some(Climb {
                start: p,
                low: y,
                high: b.top,
                end: target,
                age: 0.,
                duration: 0.4 + rise * 0.34,
                edge: p + d * edge,
                plant: None,
            });
            distance = edge;
        }
        best
    }
    fn mantle(&self, p: Vec2, face: f32, y: f32) -> Option<Climb> {
        // Do not search behind the player. Reach high ledges by physically
        // jumping first, then catch only what is now within arm's reach.
        let mut c = self.ledge(p, face, y, 1.68)?;
        let mut plant = p;
        let mut floor = y;
        let mut blocked = false;
        let steps = (c.end.distance(p) / 0.06).ceil() as usize;
        for i in 0..=steps {
            let q = p.lerp(c.end, i as f32 / steps as f32);
            if !fits(&self.solids, q, face, Stance::Stand, c.high) {
                return None;
            }
            if !blocked {
                // A staircase can have several treads inside the reach
                // probe. Only a riser that actually blocks walking counts.
                floor = floor.max(support(&self.solids, q, floor + WALK_STEP));
                blocked = !fits(&self.solids, q, face, Stance::Stand, floor);
                if !blocked && floor <= y + 0.004 {
                    plant = q;
                }
            }
        }
        if !blocked {
            return None;
        }
        // The broad probe advances in 8 cm increments. Refine its last
        // interval so a palm placed on the edge touches the visible lip.
        let ledge = self
            .solids
            .iter()
            .find(|s| s.top == c.high && s.gap(c.edge) < 0.)?;
        let mut outside = c.edge - dir(face) * 0.08;
        for _ in 0..6 {
            let mid = outside.lerp(c.edge, 0.5);
            if ledge.gap(mid) < 0. {
                c.edge = mid;
            } else {
                outside = mid;
            }
        }
        c.duration = 0.16 + 0.13 * (c.high - y) + 0.047 * plant.distance(p);
        c.plant = Some(plant);
        Some(c)
    }
    fn approach(&self, p: Vec2, face: f32, y: f32) -> Option<Climb> {
        // A projecting lip can overhang the takeoff point by a few cm.
        // Check clearance behind the player before shifting their weight.
        for k in 0..=4 {
            let start = p - dir(face) * k as f32 * 0.045;
            if k > 0
                && (!fits(&self.solids, start, face, Stance::Stand, y)
                    || support(&self.solids, start, y) < y - 0.01)
            {
                break;
            }
            if let Some(c) = self.ledge(start, face, y, 2.79) {
                return Some(c);
            }
        }
        None
    }
}
impl Game {
    pub fn nearby_solids(&mut self, s: &Scene) {
        let local = &mut self.motion.solids;
        local.clear();
        local.extend(s.contact_candidates(self.p).filter(|b| {
            if b.base > self.h + 21. {
                return false;
            }
            let delta = (b.p - self.p).abs();
            delta.max_element() <= b.radius.x + b.radius.y + 16. && b.gap(self.p) < 16.
        }));
        self.raid.defense_contacts(self.p, local);
        if !self.bike && !self.driving {
            let fixtures = local.len();
            #[cfg(local_guest)]
            if let Some(visitor) = &self.guest
                && let Some(contact) = visitor.contact(self.p, self.h)
            {
                local.push(contact);
            }
            self.props.contacts_near(self.p, local);
            // A sightseeing vehicle can stop directly over a cone or bench.
            // Leave room to step off it. Never remove a building collider.
            if self.mode == PlayMode::Sightseeing {
                for i in (fixtures..local.len()).rev() {
                    if local[i].overlaps(self.p, R, self.h, self.h + Stance::Stand.height()) {
                        local.swap_remove(i);
                    }
                }
            }
        }
        self.library.contacts(local);
        // Walking actors can stand on the roof. Ridden vehicles exchange
        // momentum with the cruiser in the common traffic solver instead.
        if self.driving || self.bike {
            self.motion.pedestrians.clear();
            return;
        }
        for car in self
            .pursuit
            .iter()
            .flat_map(incident::Pursuit::team)
            .filter_map(|p| p.parked_car())
        {
            local.push(car);
        }
        self.sense_pedestrians();
    }
    pub fn change_stance(&mut self, stance: Stance) {
        if self.motion.climbing()
            || self.attack_timer > 0.
            || self.dodge_timer > 0.
            || self.motion.water > 0.12
            || self.bike
            || self.driving
            || self.vy != 0.
        {
            return;
        }
        let m = &mut self.motion;
        let new = if m.stance == stance {
            Stance::Stand
        } else {
            stance
        };
        if fits(&m.solids, self.p, self.face, new, self.h) {
            m.stance = new;
            self.velocity = self.velocity.clamp_length_max(m.speed(false));
        } else {
            self.say("空间不足   /   移到开阔处".into());
        }
    }
    fn climb_step(&mut self, dt: f32) -> bool {
        let m = &mut self.motion;
        let Some(c) = &mut m.current else {
            return false;
        };
        c.age += dt;
        let k = (c.age / c.duration).min(1.);
        let d = (c.end - c.start).normalize();
        if let Some(plant) = c.plant {
            let split = c.lift_end();
            let height = c.low + (c.high - c.low) * ease(k / split);
            // Ease into hand contact, then match the running speed at
            // release. The bounded Hermite tangent prevents overshoot.
            let u = ((k - split) / (1. - split)).max(0.);
            let speed = self.velocity.dot(d).max(0.);
            let exit = (speed * c.duration * (1. - split) / c.end.distance(plant)).min(2.);
            let next = c
                .start
                .lerp(plant, ease(k / split))
                .lerp(c.end, ease(u) - exit * u * u * (1. - u));
            // Contacts can change while the climb is in progress.
            if !fits(&m.solids, next, self.face, Stance::Stand, height)
                || support(&m.solids, c.end, c.high) < c.high - 0.004
            {
                m.current = None;
                return false;
            }
            self.p = next;
            self.h = height;
            self.vy = 0.;
            m.landing = 0.;
            m.step_speed = speed;
            m.grounded = k >= 1.;
            m.hint = "";
            if m.grounded {
                self.p = c.end;
                self.h = c.high;
                m.current = None;
                m.foot_cue = Some(FootCue::Land(2.4));
            }
            return true;
        }
        let at_wall = c.edge - d * 0.38;
        let height = c.high - c.low;
        let reach = (height - 1.45).max(0.);
        let lift = reach * ease(k / 0.26) + (height - reach) * ease((k - 0.14) / 0.55);
        self.h = c.low + lift;
        self.p = c
            .start
            .lerp(at_wall, ease(k / 0.23))
            .lerp(c.end, ease((k - 0.69) / 0.31));
        self.face = d.x.atan2(-d.y);
        self.velocity = Vec2::ZERO;
        self.vy = 0.;
        m.grounded = false;
        m.hint = "";
        if k >= 1. {
            self.p = c.end;
            self.h = c.high;
            m.current = None;
            m.grounded = true;
            m.landing = 0.5;
            m.foot_cue = Some(FootCue::Land(2.4));
        }
        true
    }
    pub fn start_dodge(&mut self, side: f32) {
        if self.dodge_cooldown > 0.
            || self.attack_timer > 0.
            || !self.motion.can_ride()
            || !self.motion.grounded
            || self.vy != 0.
            || self.bike
            || self.driving
        {
            return;
        }
        self.dodge_dir = dir(self.yaw).perp() * if side < 0. { -1. } else { 1. };
        self.dodge_timer = DODGE_TIME;
        self.dodge_cooldown = 0.86;
        self.motion.jump_buffer = 0.;
        self.motion.air_grab = 0.;
    }
    pub fn foot_step(&mut self, dt: f32, jump: bool, held: bool) {
        self.foot_step_with_input(dt, jump, held, self.velocity);
    }
    pub(crate) fn foot_step_with_input(&mut self, dt: f32, jump: bool, held: bool, wish: Vec2) {
        let sortie = self.raid.extracting();
        // Movement intent survives a collision even when its resolved
        // velocity is zero. A standing jump or backpedal must not latch.
        let direction = wish.normalize_or_zero();
        let forward = sortie && direction.dot(dir(self.yaw)) > 0.35;
        if sortie && self.motion.climbing() {
            self.motion.jump_buffer = if jump {
                JUMP_BUFFER
            } else {
                (self.motion.jump_buffer - dt).max(0.)
            };
        }
        if let Some(mut c) = self.motion.takeoff {
            self.velocity = Vec2::ZERO;
            self.face = (c.end - c.start).x.atan2(-(c.end - c.start).y);
            self.p = self.p.move_towards(c.start, dt * 2.);
            if self.p.distance_squared(c.start) > 0.00001 {
                return;
            }
            self.h += (self.vy - 0.5 * GRAVITY * dt) * dt;
            self.vy -= GRAVITY * dt;
            if c.high - self.h <= 1.67 {
                c.low = self.h;
                c.duration = 0.4 + (c.high - c.low) * 0.34;
                self.motion.current = Some(c);
                self.motion.takeoff = None;
                self.vy = 0.;
            } else if self.vy <= 0. {
                self.motion.takeoff = None;
            }
            return;
        }
        if self.climb_step(dt) {
            return;
        }
        let m = &mut self.motion;
        let rate = dt * 4.7;
        m.landing = (m.landing - dt * 4.3).max(0.);
        let crouch = (m.stance == Stance::Squat) as u8 as f32;
        let prone = (m.stance == Stance::Crawl) as u8 as f32;
        m.crouch += (crouch - m.crouch).clamp(-rate, rate);
        m.crawl += (prone - m.crawl).clamp(-rate, rate);
        let was = m.water;
        m.water = water(self.p, self.h);
        if m.water > 0.12 {
            m.stance = Stance::Stand;
        }
        m.hint = "";
        let ground = support(&m.solids, self.p, self.h);
        // A buffered jump must not replace a hard impact just above the floor.
        m.grounded = self.h <= ground + 0.006 && (-3.0..=0.).contains(&self.vy);
        if jump && m.stance != Stance::Stand {
            self.change_stance(Stance::Stand);
            return;
        }
        m.jump_buffer = if jump {
            JUMP_BUFFER
        } else {
            (m.jump_buffer - dt).max(0.)
        };
        if sortie {
            // Tap jumps immediately. Only uninterrupted hold time arms a
            // catch; releasing before the threshold cancels it even in air.
            m.air_grab = if held {
                (m.air_grab + dt).min(MANTLE_HOLD)
            } else {
                0.
            };
            // A wall can stop the body while the key is being held. Carry
            // the short run-up through contact, not a stale sprint speed.
            m.approach_speed = if held && forward {
                (m.approach_speed - 3. * dt)
                    .max(self.velocity.dot(direction))
                    .max(0.)
            } else {
                0.
            };
        } else {
            m.air_grab = if jump || held {
                0.86
            } else {
                (m.air_grab - dt).max(0.)
            };
        }
        if m.stance == Stance::Stand && m.water < 0.3 {
            let face = if self.velocity.length() > 0.65 {
                self.velocity.x.atan2(-self.velocity.y)
            } else {
                self.yaw
            };
            let ledge = if sortie {
                if forward && m.air_grab >= MANTLE_HOLD && self.vy > -4.5 {
                    m.mantle(self.p, wish.x.atan2(-wish.y), self.h)
                } else {
                    None
                }
            } else if m.grounded {
                m.approach(self.p, face, self.h)
            } else {
                m.ledge(self.p, face, self.h, 1.74)
            };
            if let Some(c) = ledge {
                let high = !sortie && c.high - self.h > 1.62;
                m.hint = if high {
                    "空格   跳起抓沿"
                } else {
                    "空格   攀上平台"
                };
                if high && m.grounded && m.jump_buffer > 0. {
                    self.vy = 5.9;
                    m.takeoff = Some(c);
                    m.push_off(self.p, self.h, self.phase);
                    m.air_grab = 0.;
                    m.hint = "";
                    return;
                }
                if sortie
                    || (m.grounded && !high && m.jump_buffer > 0.)
                    || (!m.grounded && m.air_grab > 0. && self.vy > -4.5)
                {
                    if sortie {
                        self.velocity = direction * m.approach_speed;
                        m.approach_speed = 0.;
                    }
                    m.current = Some(c);
                    m.air = AirPose::default();
                    m.jump_cycle = jump::Jump::default();
                    m.jump_buffer = 0.;
                    m.air_grab = 0.;
                    self.climb_step(dt);
                    return;
                }
            }
            if m.grounded && m.jump_buffer > 0. {
                self.vy = 5.9;
                m.push_off(self.p, self.h, self.phase);
            }
        }
        let old = self.p;
        // Integrate a single sidestep over its duration. Never feed this
        // displacement back into the next frame's locomotion velocity.
        let before = self.dodge_timer;
        self.dodge_timer = (before - dt).max(0.);
        let side = self.dodge_dir
            * 1.85
            * (ease(before / DODGE_TIME) - ease(self.dodge_timer / DODGE_TIME));
        let recoil = if self.mode == PlayMode::Invasion {
            self.raid.recoil_step(dt)
        } else {
            Vec2::ZERO
        };
        let travel = self.velocity * dt + side + recoil;
        let steps = (travel.length() / 0.085).ceil().max(1.);
        let delta = travel / steps;
        for _ in 0..steps as usize {
            for d in [pt(delta.x, 0.), pt(0., delta.y)] {
                if d == Vec2::ZERO {
                    continue;
                }
                let next = m.slide_past_people(self.p, d, self.face, self.h);
                if next == self.p {
                    continue;
                }
                let ledge = if m.grounded && m.stance != Stance::Crawl {
                    WALK_STEP
                } else {
                    0.
                };
                let ground = support(&m.solids, next, self.h + ledge);
                let up = if m.grounded && self.vy <= 0. && self.h - ground < 0.21 {
                    ground
                } else {
                    ground.max(self.h)
                };
                if fits(&m.solids, next, self.face, m.stance, up) {
                    self.p = next;
                    self.h = up;
                } else if m.grounded && m.hint.is_empty() {
                    for (pose, msg) in [
                        (Stance::Squat, "J   下蹲通过"),
                        (Stance::Crawl, "N   趴下通过"),
                    ] {
                        if pose != m.stance
                            && fits(
                                &m.solids,
                                next + dir(self.face) * 0.15,
                                self.face,
                                pose,
                                self.h,
                            )
                        {
                            m.hint = msg;
                            break;
                        }
                    }
                }
            }
        }
        if dt > 0. {
            let moved = self.p - old;
            m.step_speed = moved.length() / dt;
            if before > 0. || recoil != Vec2::ZERO {
                if (travel.x - moved.x).abs() > 0.001 {
                    self.velocity.x = 0.;
                }
                if (travel.y - moved.y).abs() > 0.001 {
                    self.velocity.y = 0.;
                }
            } else {
                self.velocity = moved / dt;
            }
        }
        let floor = support(&m.solids, self.p, self.h);
        let level = m.stance.height();
        let start_vy = self.vy;
        let mut ny = self.h + (self.vy - 0.5 * GRAVITY * dt) * dt;
        self.vy -= GRAVITY * dt;
        for b in &m.solids {
            if b.base >= self.h + level - 0.004 && b.base < ny + level && b.gap(self.p) < R {
                ny = b.base - level;
                self.vy = 0.;
            }
        }
        let drop = (-self.vy).max(0.);
        m.grounded = ny <= floor + 0.001;
        // Stop at the contact plane, not at the end of an overshooting frame.
        let fall_height = if m.grounded && start_vy < 0. && drop > 0. {
            start_vy * start_vy / (2. * GRAVITY) + self.h - floor
        } else {
            0.
        };
        if m.grounded {
            if self.vy < -3. {
                m.landing = (-self.vy / 8.).min(1.);
            }
            self.vy = 0.;
            self.h = floor;
        } else {
            self.h = ny;
        }
        m.water = water(self.p, self.h);
        if m.water > 0.3 {
            m.jump_cycle = jump::Jump::default();
            m.air = AirPose::default();
        } else {
            m.air = m.jump_cycle.step(
                dt,
                self.phase,
                (self.h - floor).max(0.),
                self.vy,
                (2. * GRAVITY * fall_height.max(0.)).sqrt(),
                self.p,
            );
            if m.air.weight > 0. {
                m.landing = m.air.absorb;
            }
        }
        // Match the visible entry ring. Use speed at the contact plane
        // for dry impacts so the last frame's overshoot cannot add weight.
        if let Some(strength) =
            m.fx.swim(dt, self.p, self.velocity.length(), m.water, was, drop)
        {
            m.foot_cue = Some(FootCue::Splash(strength));
        } else if fall_height > 0. {
            let speed = (2. * GRAVITY * fall_height).sqrt();
            if speed > 2.6 {
                m.foot_cue = Some(FootCue::Land(speed));
            }
        }
        if m.water > 0.3 {
            m.jump_buffer = 0.;
            m.air_grab = 0.;
            m.landing = 0.;
            m.hint = if m.water >= 0.62 {
                "WASD 游泳   Shift 加速"
            } else {
                ""
            };
        }
        self.phase += old.distance(self.p)
            * match m.stance {
                Stance::Stand => crate::models::gait::cadence(self.velocity.length()),
                Stance::Squat => 5.2,
                Stance::Crawl => 7.8,
            };
        // Sample once per simulation step, after collision response. Never
        // integrate on a draw call (shadows and the body share this pose).
        m.follow.step(self.velocity, dt);
        self.raid.stride = self.phase;
        if self.p.abs().max_element() > 1599. {
            self.p = START;
            self.reset_motion();
            self.say("已返回博学广场".into());
        } else if fall_height > 0. {
            self.land_from_height(fall_height);
        }
    }
    pub fn reset_motion(&mut self) {
        self.chase.reset();
        self.head_pitch = 0.;
        self.attack_timer = 0.;
        self.attack_cooldown = 0.;
        self.thrown = None;
        self.dodge_timer = 0.;
        self.dodge_cooldown = 0.;
        self.dodge_dir = Vec2::ZERO;
        self.vehicle_action = None;
        self.vehicle_pending = None;
        self.h = 0.;
        self.vy = 0.;
        self.velocity = Vec2::ZERO;
        self.motion = Motion::default();
    }
    pub fn practice(&mut self) {
        if !self.can_travel() {
            return;
        }
        if self.trial {
            self.say("计时中无法传送".into());
            return;
        }
        self.reset_motion();
        self.bird = false;
        self.park_vehicle();
        self.clear_activity();
        self.h = library::DECK;
        self.p = library::CENTER
            + match self.practice_spot {
                0 => pt(-10., 46.1),
                1 => pt(10., 46.7),
                _ => pt(0., 37.),
            };
        self.say(
            [
                "图书馆西侧   /   空格攀爬",
                "图书馆东侧   /   J 下蹲  N 趴下",
                "图书馆入口   /   G 开门",
            ][self.practice_spot]
                .into(),
        );
        self.practice_spot = (self.practice_spot + 1) % 3;
        self.yaw = 0.;
        self.face = 0.;
        self.pitch = 0.15;
        self.zoom = 4.;
        self.path.clear();
        self.dorm = None;
    }
}

impl Motion {
    pub fn immersion(&self) -> f32 {
        self.dive.depth
            + self.water
                * (1.247
                    - 0.42 * self.crouch
                    - 0.73 * self.crawl
                    - 0.174 * self.fx.pace
                    - 0.032 * (self.fx.stroke * 2.).sin())
    }
}
impl Game {
    pub fn check_turn(&mut self, previous: f32) {
        let m = &self.motion;
        if m.stance == Stance::Crawl && !fits(&m.solids, self.p, self.face, m.stance, self.h) {
            self.face = previous;
        }
    }
    pub fn movement_prompt(&self, font: &Font) -> bool {
        if self.bike
            || self.driving
            || self.bird
            || self.ttl > 0.
            || (self.motion.water > 0.3 && (self.can_dive() || screen_width() > 922.))
        {
            return false;
        }
        let msg = self.library_hint().unwrap_or(self.motion.hint);
        if msg.is_empty() {
            return false;
        }
        let x = screen_width() * 0.5;
        let y = screen_height() * 0.68;
        overlay::rounded(
            Rect::new(x - 121., y, 242., 39.),
            12.,
            overlay::tint(overlay::NIGHT, 0.94),
        );
        label(font, msg, x, y + 26., 18, c(0xffdb98), true);
        true
    }
    pub fn body_pose(&self) -> Ride {
        if self.motion.dive.submerged() {
            return Ride::Action(self.motion.dive.pose(&self.motion));
        }
        if let Some(t) = self.motion.fatal_fall {
            return Ride::Action(
                self.motion
                    .spill
                    .map_or_else(|| Pose::collapse(t), |s| s.pose(t)),
            );
        }
        if !self.bike
            && !self.driving
            && !self.vehicle_action_active()
            && let Some(pose) = self.motion.crash.pose(self.face)
        {
            return Ride::Action(pose);
        }
        if let Some(pose) = self.vehicle_action_pose() {
            return Ride::Action(pose);
        }
        let m = &self.motion;
        let armed_firearm = self.has_firearm_rig();
        if m.crouch + m.crawl + m.landing + m.water == 0.
            && m.air.weight == 0.
            && self.vy == 0.
            && !m.climbing()
            && !self.event_active()
            && self.attack_timer <= 0.
            && self.dodge_timer <= 0.
            && !armed_firearm
            && !(self.mode == PlayMode::Invasion && self.raid.cast_pose().is_some())
        {
            if self.pursuit.is_none()
                && (self.nearby().is_some()
                    || self.deliveries.tracking.is_some()
                    || self.journal.active.is_some()
                    || self.library_hint().is_some())
            {
                return Ride::Walk;
            }
            return match self.weapon {
                incident::Weapon::Stick | incident::Weapon::Stone => Ride::Ready(self.weapon),
                _ => Ride::Walk,
            };
        }
        let (cast_kind, cast) = if self.mode == PlayMode::Invasion {
            self.raid.cast_pose().unwrap_or((CastKind::None, 0.))
        } else {
            (CastKind::None, 0.)
        };
        let mut pose = Pose {
            swim: ease((m.water - 0.31) / 0.62),
            stroke: m.fx.stroke,
            pace: m.fx.pace,
            crouch: m.crouch,
            crawl: m.crawl,
            air: m.air,
            jump: if m.air.weight > 0. {
                m.air.tuck
            } else if self.vy > 0. {
                ease(self.vy / 5.9)
            } else {
                ease((-self.vy) / 15.)
            },
            land: m.landing,
            attack: if self.attack_timer > 0. {
                (1. - self.attack_timer / incident::SWING_TIME).clamp(0.0001, 1.)
            } else {
                0.
            },
            weapon: self.weapon,
            inset: self.attack_inset,
            ready: self.dodge_timer > 0.
                && matches!(
                    self.weapon,
                    incident::Weapon::Stick | incident::Weapon::Stone
                ),
            sidestep: (PI * self.dodge_timer / DODGE_TIME).sin().max(0.)
                * self.dodge_dir.dot(dir(self.face).perp()),
            brace: self
                .pursuit
                .as_ref()
                .map_or(0., |p| (p.caught * 4.).min(1.) * 0.46),
            cast_kind,
            cast,
            firearm: armed_firearm,
            aim_pitch: if armed_firearm {
                (if self.eye_view() {
                    self.head_pitch
                } else {
                    self.pitch
                })
                .clamp(-0.95, 0.95)
            } else {
                0.
            },
            recoil: if armed_firearm {
                self.raid.recoil_norm()
            } else {
                0.
            },
            ..Default::default()
        };
        if let Some(c) = m.current {
            let k = c.age / c.duration;
            let h = c.high - self.h;
            pose.grip = ease(k / 0.20) * ease((0.88 - k) / 0.17);
            pose.pull = ease((k - 0.16) / 0.43) * ease((1. - k) / 0.25);
            pose.grab = vec3(0., h + 0.017, -(c.edge - self.p).dot(dir(self.face)) - 0.04);
            pose.jump = ease((0.57 - k) * 4.);
        }
        if self.mode == PlayMode::Invasion
            && let Some(hit) = self.raid.recoil_pose(self.face)
        {
            pose.flinch = hit.flinch;
            pose.away = hit.away;
            pose.crouch = pose.crouch.max(hit.crouch);
        }
        Ride::Action(pose)
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum CastKind {
    #[default]
    None,
    Fire,
    Skill,
    Support,
    Ultimate,
}
#[derive(Clone, Copy, Default)]
pub struct Pose {
    swim: f32,
    slope: f32,
    submerged: bool,
    struggle: f32,
    slack: f32,
    stroke: f32,
    pace: f32,
    brace: f32,
    sidestep: f32,
    catch: f32,
    wave: f32,
    receive: f32,
    glance: f32,
    crouch: f32,
    mount: f32,
    mount_step: f32,
    crawl: f32,
    jump: f32,
    air: AirPose,
    land: f32,
    fall: f32,
    tumble: Option<spill::Tumble>,
    grip: f32,
    pull: f32,
    grab: Vec3,
    attack: f32,
    inset: f32,
    ready: bool,
    weapon: incident::Weapon,
    flinch: f32,
    away: Vec2,
    pub cast_kind: CastKind,
    pub cast: f32,
    pub firearm: bool,
    pub aim_pitch: f32,
    pub recoil: f32,
}
impl Pose {
    pub(crate) fn collapse(fall: f32) -> Self {
        Self {
            fall,
            ..Default::default()
        }
    }
    pub fn with_baton(mut self) -> Self {
        self.ready = true;
        self.weapon = incident::Weapon::Stick;
        self
    }
    pub fn held(self) -> Option<(incident::Weapon, f32)> {
        (self.weapon != incident::Weapon::Fist && (self.ready || self.attack > 0.))
            .then_some((self.weapon, self.attack))
    }
    pub fn punching(self) -> bool {
        self.weapon == incident::Weapon::Fist && self.attack > 0.
    }
    #[must_use]
    pub fn alarmed(
        mut self,
        sprint: f32,
        shield: f32,
        sidestep: f32,
        glance: f32,
        counter: f32,
    ) -> Self {
        // Layer reactions on the hit pose without losing the knockback vector.
        self.crouch = (self.crouch + 0.08 * sprint).min(1.);
        self.brace = shield * 0.70;
        self.sidestep = sidestep * 0.46;
        self.glance = glance;
        let (load, extend) = incident::counter_pose(counter);
        self.brace = self.brace.max(load);
        self.catch = extend;
        self
    }
    pub fn vehicle_mount(phase: f32, entering: bool) -> Self {
        let p = phase.clamp(0., 1.);
        let q = if entering { p } else { 1. - p };
        // Smooth bell envelope: starts and finishes cleanly at 0 with zero snap.
        let env = ease(q / 0.28) * ease((1. - q) / 0.30);
        let step = (PI * q).sin().max(0.);
        Self {
            mount: env,
            mount_step: step,
            ..Default::default()
        }
    }
    pub fn stagger(flinch: f32, face: f32, away: Vec2) -> Self {
        let forward = dir(face);
        Self {
            flinch,
            away: pt(away.dot(forward.perp()), -away.dot(forward)),
            crouch: flinch * 0.31,
            ..Default::default()
        }
    }
    pub fn release_hand() -> Vec3 {
        let weapon = incident::Weapon::Stone;
        let pose = Self {
            attack: weapon.impact(),
            weapon,
            ..Default::default()
        };
        pose.arm(1., 0., 0.)[2] + vec3(-0.03, 0.02, -0.03)
    }
    pub fn blend(self) -> f32 {
        if self.attack > 0. {
            ease(self.attack / 0.18) * ease((1. - self.attack) / 0.23)
        } else if self.flinch > 0. {
            ease(self.flinch / 0.55)
        } else if self.mount > 0.
            && self.crouch + self.crawl + self.jump + self.land + self.swim + self.sidestep.abs()
                == 0.
        {
            self.mount
        } else if self.cast > 0.
            && self.crouch + self.crawl + self.jump + self.land + self.swim + self.sidestep.abs()
                == 0.
        {
            ease(self.cast / 0.16) * ease((1. - self.cast) / 0.22)
        } else {
            1.
        }
    }
    // Weight shifts precede the hand. Shoulders unwind through contact,
    // then settle after the hips have already started to return.
    fn load(self) -> f32 {
        let peak = self.weapon.impact() - 0.20;
        ease(self.attack / peak) * ease((self.weapon.impact() - self.attack) / 0.20)
    }
    fn follow(self) -> f32 {
        let u = self.attack - self.weapon.impact();
        if self.punching() {
            // A straight punch reaches full extension at contact.
            ease(1. + u / 0.20) * ease(1. - u / 0.36)
        } else {
            ease((u + 0.17) / 0.29) * ease((1. - self.attack) / 0.33)
        }
    }
    fn twist(self) -> f32 {
        let mut t = -0.54 * self.load()
            + 0.70 * self.follow()
            + 0.28 * self.flinch * self.away.x
            + 0.20 * self.mount_step;
        if self.cast > 0. && self.cast_kind != CastKind::None {
            let u = self.cast.clamp(0., 1.);
            t += match self.cast_kind {
                CastKind::Fire => 0.22 * (u * PI).sin(),
                CastKind::Skill => {
                    let wind = ease(u / 0.30) * (1. - ease((u - 0.28) / 0.14));
                    let thrust = ease((u - 0.28) / 0.20) * (1. - ease((u - 0.65) / 0.35));
                    -0.36 * wind + 0.42 * thrust
                }
                CastKind::Support => 0.16 * (u * PI).sin(),
                CastKind::Ultimate => 0.28 * ((u - 0.44) * 3.0).clamp(0., 1.).sin(),
                CastKind::None => 0.,
            };
        }
        t
    }
    pub fn stick_direction(phase: f32) -> Vec3 {
        let lift = ease(phase / 0.28);
        let sweep = ease((phase - 0.275) / 0.36);
        let rest = ease((phase - 0.635) / 0.365);
        let raised = vec3(0.25, 0.78, 0.55);
        let lowered = vec3(0.18, -0.87, 0.43);
        let ready = lowered.lerp(raised, lift) + Vec3::X * (1.5 * lift * (1. - lift));
        let finish = vec3(-0.88, -0.34, -0.28);
        // Carry the tip in an arc around the wrist, at fixed length.
        let arc =
            ready.lerp(finish, sweep) + vec3(0.24, -0.16, -1.27) * (4. * sweep * (1. - sweep));
        (arc.lerp(lowered, rest) - Vec3::Z * (2. * rest * (1. - rest))).normalize()
    }
    pub fn wave(time: f32) -> Self {
        let phase = time.rem_euclid(3.4);
        let raise = ease(phase / 0.38) * ease((2.15 - phase) / 0.45);
        Self {
            wave: raise,
            glance: (time * 8.).sin() * raise * 0.15,
            ..Default::default()
        }
    }
    pub fn receive(phase: f32) -> Self {
        Self {
            receive: phase,
            ..Default::default()
        }
    }
    pub fn catch(phase: f32) -> Self {
        Self {
            catch: ease(phase),
            ..Self::default()
        }
    }
    pub fn grip_slide(self) -> f32 {
        self.inset * 0.32 * ease((self.attack - 0.11) / 0.21) * ease((1. - self.attack) / 0.31)
    }
    pub fn guard_attack(phase: f32, inset: f32) -> Self {
        let phase = phase.clamp(0., 1.);
        Self {
            attack: phase.max(0.0001),
            inset,
            weapon: incident::Weapon::Stick,
            crouch: (PI * phase).sin().max(0.) * 0.19,
            ..Default::default()
        }
    }
    fn hip(self) -> Vec3 {
        if self.fall > 0. {
            return self.fall_hip();
        }
        vec3(
            0.054 * self.sidestep + 0.065 * self.load() - 0.052 * self.follow()
                + self.flinch * self.away.x * 0.09
                + 0.065 * self.mount_step,
            0.878
                - 0.146 * self.sidestep.abs()
                - 0.065 * self.load()
                - 0.074 * self.follow()
                - 0.413 * self.crouch
                - 0.085 * self.mount
                - 0.739 * self.crawl
                - 0.102 * self.jump
                - 0.451 * self.pull
                - 0.143 * self.land,
            0.134 * self.crouch
                + 0.045 * self.mount
                + 0.103 * self.pull
                + 0.061 * self.land
                + 0.064 * self.load()
                - 0.12 * self.follow()
                + 0.11 * self.flinch * self.away.y,
        )
    }
    fn lean(self) -> f32 {
        let mut l = -0.67 * self.crouch - 0.16 * self.mount - 1.442 * self.crawl - 0.94 * self.pull
            + if self.air.weight > 0. {
                self.air.lean()
            } else {
                -0.15 * self.jump - 0.3 * self.land
            }
            - self.swim * (0.21 + 1.11 * self.pace)
            - self.slope * 0.65
            + self.struggle * (0.56 + 0.12 * self.stroke.sin())
            - self.slack * 0.48
            + self.brace * 0.28
            + self.load() * 0.07
            - self.follow() * 0.24
            + self.flinch * (0.11 + 0.37 * self.away.y)
            - self.catch * 0.31;
        if self.cast > 0. && self.cast_kind != CastKind::None {
            let u = self.cast.clamp(0., 1.);
            l += match self.cast_kind {
                CastKind::Fire => 0.09 * (u * PI).sin(),
                CastKind::Skill => {
                    let wind = ease(u / 0.30) * (1. - ease((u - 0.28) / 0.14));
                    let lunge = ease((u - 0.28) / 0.18) * (1. - ease((u - 0.62) / 0.38));
                    0.18 * wind - 0.34 * lunge
                }
                CastKind::Support => 0.14 * (u * PI).sin(),
                CastKind::Ultimate => {
                    let arch = ease(u / 0.42) * (1. - ease((u - 0.44) / 0.18));
                    let surge = ease((u - 0.44) / 0.22) * (1. - ease((u - 0.72) / 0.28));
                    0.32 * arch - 0.38 * surge
                }
                CastKind::None => 0.,
            };
        }
        l
    }
    fn rotation(self) -> Quat {
        if self.fall > 0. {
            return self.fall_rotation();
        }
        let roll =
            0.32 * self.swim * self.pace * self.stroke.sin() + self.twist() + self.air.twist();
        Quat::from_rotation_z(
            -0.28 * self.sidestep - 0.35 * self.flinch * self.away.x + 0.09 * self.follow(),
        ) * Quat::from_rotation_x(self.lean())
            * Quat::from_rotation_y(roll)
    }
    fn body(self, v: Vec3) -> Vec3 {
        self.hip() + self.rotation() * (v - Vec3::Y * 0.878)
    }
    pub fn torso(self, s: &mut Scene, mark: street::Mark, yaw: f32) {
        let world = Quat::from_rotation_y(-yaw);
        let pivot = s.origin + Vec3::Y * 0.878;
        let rot = world * self.rotation() * world.inverse();
        street::pose(s, mark, pivot, rot, world * (self.hip() - Vec3::Y * 0.878));
    }
    pub fn head(self, s: &mut Scene, mark: street::Mark, yaw: f32) {
        let world = Quat::from_rotation_y(-yaw);
        let pivot = s.origin + world * vec3(0., 1.49, -0.04);
        let angle = 0.58 * self.crouch
            + 0.91 * self.crawl
            + 0.67 * self.pull
            + self.swim * (0.14 + 0.86 * self.pace)
            - 0.82 * self.slack
            - self.brace * 0.4;
        street::pose(
            s,
            mark,
            pivot,
            world
                * Quat::from_rotation_y(
                    -self.twist() * 0.68 + self.glance * 0.72
                        - if self.tumble.is_some() {
                            0.
                        } else {
                            1.13 * ease((self.fall - 0.23) / 0.29)
                        },
                )
                * Quat::from_rotation_x(angle + self.follow() * 0.14)
                * world.inverse(),
            Vec3::ZERO,
        );
    }
    pub(crate) fn underwater(self) -> bool {
        self.submerged
    }
    // Jump and recovery layer over locomotion. Dedicated actions keep
    // their target hands and feet (ledge, weapon, vehicle or water).
    pub(crate) fn uses_gait(self) -> bool {
        (self.air.weight > 0. || self.firearm && self.jump + self.land == 0.)
            && self.crouch
                + self.crawl
                + self.swim
                + self.cast
                + self.grip
                + self.mount
                + self.attack
                + self.flinch
                + self.brace
                + self.sidestep.abs()
                == 0.
    }
    // Bend toward a pole while keeping both segments the same length.
    pub(crate) fn joint(hip: Vec3, end: Vec3, pole: Vec3, length: f32) -> Vec3 {
        let axis = end - hip;
        let unit = axis.normalize_or_zero();
        // A folded limb or a pole parallel to the bone has no unique bend
        // plane. Pick a stable perpendicular instead of collapsing the joint.
        let projected = pole - unit * unit.dot(pole);
        let bend = if projected.length_squared() > 1e-8 {
            projected.normalize()
        } else if unit == Vec3::ZERO {
            -Vec3::Z
        } else {
            unit.any_orthonormal_vector()
        };
        (hip + end) * 0.5
            + bend
                * (length * length - axis.length_squared() * 0.25)
                    .max(0.)
                    .sqrt()
    }
    pub fn leg(self, side: f32, wave: f32, weight: f32) -> [Vec3; 3] {
        let width = if self.tumble.is_some() {
            self.rotation() * Vec3::X
        } else {
            Vec3::X
        };
        let hip = self.hip() + width * side * 0.098;
        if self.fall > 0. {
            return self.fall_leg(hip, side);
        }
        let w = wave.sin() * weight;
        let mut ankle = vec3(
            side * 0.128,
            0.122 + 0.089 * (-wave.cos()).max(0.) * weight,
            0.22 * w,
        );
        ankle = ankle.lerp(
            vec3(
                side * 0.172,
                0.122 + 0.04 * (-wave.cos()).max(0.) * weight,
                0.129 * w,
            ),
            self.crouch,
        );
        ankle = ankle.lerp(
            vec3(side * (0.147 + 0.038 * w), 0.208, 0.742 + 0.045 * w),
            self.crawl,
        );
        let lead = if side < 0. { 1. } else { 0. };
        ankle = if self.air.weight > 0. {
            ankle.lerp(self.air.ankle(side), self.air.weight)
        } else {
            ankle.lerp(
                vec3(side * 0.148, 0.235 + 0.18 * lead, 0.148 - 0.28 * lead),
                self.jump,
            )
        };
        ankle = ankle.lerp(
            vec3(side * 0.164, 0.118 + 0.14 * lead, 0.152 - 0.432 * lead),
            self.pull,
        );
        // Flutter kick trails the hips. Treading uses a slower alternating knee tuck.
        let beat = (self.stroke * 3.).sin() * side;
        let tread = vec3(side * 0.26, 0.33 + 0.15 * side * self.stroke.cos(), 0.23);
        let kick = hip + vec3(0.055 * side, -0.135 + 0.15 * beat, 0.717 + 0.04 * beat);
        ankle = ankle.lerp(tread.lerp(kick, self.pace), self.swim);
        ankle = ankle.lerp(
            vec3(side * 0.19, 0.27 + side * 0.095, 0.31 + side * 0.24),
            self.brace,
        );
        let lead = (self.sidestep * side).max(0.);
        ankle.x += 0.19 * side * self.sidestep.abs();
        ankle.y += 0.105 * lead;
        ankle.z -= 0.09 * self.sidestep * side;
        if self.mount > 0. {
            // Natural step-over: right leg swings smoothly over saddle/sill while left foot plants.
            if side > 0. {
                ankle.x += 0.16 * self.mount_step;
                ankle.y += 0.24 * self.mount_step;
                ankle.z -= 0.08 * self.mount_step;
            } else {
                ankle.x -= 0.04 * self.mount;
                ankle.z += 0.04 * self.mount;
            }
        }
        if self.attack > 0. {
            let step = ease(self.attack / 0.39) * ease((1. - self.attack) / 0.34);
            let lift = if side < 0. {
                (PI * step).sin() * 0.065
            } else {
                0.044 * self.follow()
            };
            let plant = vec3(
                side * (0.12 + 0.085 * step),
                0.122 + lift,
                side * (0.04 + 0.19 * step),
            );
            ankle = ankle.lerp(plant, self.blend() * (1. - 0.42 * weight));
        }
        if self.flinch > 0. {
            let step = if side * self.away.x + 0.32 * side >= 0. {
                1.
            } else {
                0.16
            };
            ankle.x += self.flinch * (side * 0.065 + self.away.x * 0.15 * step);
            ankle.z += self.away.y * self.flinch * step * 0.23;
            ankle.y += step * 0.078 * (PI * self.flinch).sin();
        }
        ankle.y += self.slope * 0.36 + self.struggle * 0.12 * beat;
        ankle = ankle.lerp(hip + vec3(0.15 * side, -0.38, 0.67), self.slack);
        ankle = hip + (ankle - hip).clamp_length_max(0.79);
        let knee = Self::joint(
            hip,
            ankle,
            vec3(
                side * (0.12 + self.crawl * 2.8),
                -0.035 - self.swim * self.pace,
                -1. + self.crawl,
            ),
            0.397,
        );
        [hip, knee, ankle]
    }
    fn attack_wrist(self, side: f32, shoulder: Vec3, wrist: Vec3) -> Vec3 {
        let (windup, arc, finish) = match self.weapon {
            incident::Weapon::Fist => {
                // Keep the off hand up as the right fist extends and retracts.
                let guard = shoulder + vec3(-0.06 * side, 0.03, -0.25);
                let raised = wrist.lerp(guard, self.blend());
                if side < 0. {
                    return raised;
                }
                let t = self.attack - self.weapon.impact();
                let reach = ease(1. + t / 0.22) * ease(1. - t / 0.28);
                return raised.lerp(shoulder + vec3(-0.12, 0.10, -0.59), reach);
            }
            _ if side < 0. => {
                let counter = shoulder + vec3(-0.17, -0.12, -0.49);
                let tuck = shoulder + vec3(-0.22, -0.32, 0.065);
                return wrist.lerp(counter, self.load()).lerp(tuck, self.follow());
            }
            incident::Weapon::Stick => (
                vec3(0.54, 1.42, 0.17),
                vec3(0.32, 1.36, -1.45 + self.inset * 1.36),
                vec3(-0.32, 0.97, -0.42),
            ),
            incident::Weapon::Stone => (
                vec3(0.36, 1.69, 0.22),
                vec3(0.41, 1.86, -1.45),
                vec3(-0.12, 0.85, -0.54),
            ),
        };
        let split = self.weapon.impact() - 0.19;
        let through = self.weapon.impact() + 0.18;
        if self.attack < split {
            wrist.lerp(windup, ease(self.attack / split))
        } else if self.attack < through {
            // A continuous quadratic curve carries momentum past the
            // contact frame instead of stopping and reversing there.
            let u = ease((self.attack - split) / (through - split));
            windup.lerp(arc, u).lerp(arc.lerp(finish, u), u)
        } else {
            finish.lerp(wrist, ease((self.attack - through) / (1. - through)))
        }
    }
    pub fn arm(self, side: f32, wave: f32, weight: f32) -> [Vec3; 3] {
        let shoulder = self.body(vec3(0.193 * side, 1.363, -0.028));
        if self.fall > 0. {
            return self.fall_arm(shoulder, side);
        }
        let w = wave.sin() * weight;
        let mut wrist = vec3(side * 0.262, 0.864, -0.11 - 0.18 * w);
        wrist = wrist.lerp(vec3(side * 0.285, 0.568, -0.389 - 0.135 * w), self.crouch);
        wrist = wrist.lerp(vec3(side * 0.283, 0.067, -0.891 - 0.135 * w), self.crawl);
        wrist = if self.air.weight > 0. {
            wrist.lerp(shoulder + self.air.hand(side), self.air.weight)
        } else {
            wrist.lerp(vec3(side * 0.344, 1.28 + side * 0.21, -0.43), self.jump)
        };
        wrist = wrist.lerp(self.grab + Vec3::X * side * 0.236, self.grip);
        let a = self.stroke + if side > 0. { 0. } else { PI };
        let sweep = vec3(
            side * (0.31 + 0.135 * a.sin()),
            -0.20 + 0.042 * a.cos(),
            -0.278 - 0.16 * a.cos(),
        );
        let recovery = a.sin().max(0.);
        let crawl = vec3(
            side * (0.09 + 0.21 * a.sin().abs()),
            0.405 * a.sin() - 0.052,
            -0.61 * a.cos(),
        );
        wrist = wrist.lerp(shoulder + sweep.lerp(crawl, self.pace), self.swim);
        wrist = wrist.lerp(
            shoulder + vec3(side * 0.29, 0.16 + side * 0.19, -0.415),
            self.brace,
        );
        wrist = wrist.lerp(
            shoulder + vec3(side * 0.32, -0.20, -0.34),
            self.sidestep.abs(),
        );
        if self.mount > 0. {
            wrist = wrist.lerp(
                shoulder + vec3(side * 0.13, -0.20 + 0.04 * self.mount_step, -0.34),
                self.mount,
            );
        }
        wrist = wrist.lerp(shoulder + vec3(-side * 0.06, -0.09, -0.59), self.catch);
        if side > 0. && self.wave > 0. {
            wrist = wrist.lerp(shoulder + vec3(0.19 + self.glance, 0.44, -0.22), self.wave);
        }
        if self.receive > 0. {
            wrist = wrist.lerp(vec3(side * 0.21, 1.04, -0.41), self.receive);
        }
        wrist = wrist.lerp(shoulder + vec3(side * 0.26, 0.01, -0.38), self.flinch);
        if self.attack > 0. {
            wrist = self.attack_wrist(side, shoulder, wrist);
        }
        if self.firearm && self.swim < 0.15 && self.crawl < 0.15 && self.grip < 0.15 {
            // Align both wrists directly onto the third-person weapon's shoulder-mounted grips.
            let rot_pitch = Quat::from_rotation_x(-self.aim_pitch);
            let gun_origin = vec3(
                0.24,
                1.392 - self.aim_pitch.sin() * 0.10,
                -0.44 + 0.05 * self.recoil,
            );
            wrist = if side > 0. {
                gun_origin + rot_pitch * vec3(0.0, -0.08, 0.16)
            } else {
                gun_origin + rot_pitch * vec3(-0.02, -0.02, -0.14)
            };
        }
        if self.cast > 0. && self.cast_kind != CastKind::None {
            let u = self.cast.clamp(0., 1.);
            let k = ease(u / 0.16) * ease((1. - u) / 0.22);
            let target = match self.cast_kind {
                CastKind::None => wrist,
                CastKind::Fire => {
                    if side > 0. {
                        let recoil = (u * PI).sin();
                        shoulder + vec3(-0.07, 0.08 + 0.07 * recoil, -0.60 + 0.18 * recoil)
                    } else {
                        shoulder + vec3(0.08, -0.02 + 0.03 * (u * PI).sin(), -0.32)
                    }
                }
                CastKind::Skill => {
                    let gather = shoulder + vec3(-side * 0.14, -0.06, -0.26);
                    let thrust = shoulder + vec3(side * 0.16, 0.10, -0.62);
                    gather.lerp(thrust, ease((u - 0.28) / 0.22))
                }
                CastKind::Support => {
                    if side > 0. {
                        shoulder + vec3(0.11, 0.54, -0.22)
                    } else {
                        shoulder + vec3(0.06, -0.04, -0.30)
                    }
                }
                CastKind::Ultimate => {
                    let raise = shoulder + vec3(side * 0.20, 0.56, -0.14);
                    let slam = shoulder + vec3(-side * 0.06, 0.04, -0.62);
                    raise.lerp(slam, ease((u - 0.44) / 0.22))
                }
            };
            wrist = wrist.lerp(target, k);
        }
        // Reach and scull upward as air runs low, then let both arms drift.
        if self.submerged {
            let forward = 0.5 + 0.5 * a.cos();
            wrist = shoulder
                + vec3(
                    side * (0.14 + 0.29 * (1. - forward)),
                    0.2 * a.sin() - 0.06,
                    -0.6 * forward,
                );
        }
        wrist.y -= self.slope * 0.31;
        wrist = wrist.lerp(
            shoulder
                + vec3(
                    side * (0.3 + 0.12 * a.sin()),
                    0.14 + 0.41 * a.sin(),
                    -0.32 + 0.19 * a.cos(),
                ),
            self.struggle,
        );
        wrist = wrist.lerp(shoulder + vec3(side * 0.26, -0.48, 0.16 * side), self.slack);
        let hand = shoulder + (wrist - shoulder).clamp_length_max(0.615);
        let elbow = Self::joint(
            shoulder,
            hand,
            vec3(
                side * (0.29 + self.crawl * 1.65),
                -0.63 + self.crawl * 0.42 + self.swim * self.pace * (0.8 + recovery),
                0.96,
            ),
            0.312,
        );
        [shoulder, elbow, hand]
    }
    pub fn shoe(self, s: &mut Scene, mark: street::Mark, ankle: Vec3, yaw: f32) {
        let turn = Quat::from_rotation_y(-yaw);
        let pivot = s.origin + turn * ankle;
        let rotation = if let Some(tumble) = self.tumble {
            tumble.shoe(self.fall, ankle)
        } else {
            Quat::from_rotation_z(ankle.x.signum() * 1.28 * ease((self.fall - 0.4) / 0.32))
                * Quat::from_rotation_x(
                    -1.22 * self.crawl
                        - 0.31 * self.jump
                        - 1.41 * self.swim * self.pace
                        - 1.22 * ease((self.fall - 0.15) / 0.34),
                )
        };
        street::pose(s, mark, pivot, turn * rotation * turn.inverse(), Vec3::ZERO);
    }
}

impl Game {
    // Equivalent lift from tyre compliance, motor work over the contact
    // arc and a fraction of the incoming kinetic energy. Use the component
    // across the edge, never the length of a frame or sideways steering.
    fn vehicle_rise_allowed(&self, across: Vec2) -> f32 {
        let radius = street::tyre_radius(self.driving, self.scooter);
        let normal_speed = self.velocity.dot(across).max(0.);
        let thrust = self.suspension.drive.dot(across).max(0.);
        let resting = radius * 0.38;
        let work = radius * 0.92 * thrust / 9.81;
        let momentum = 0.24 * normal_speed.powi(2) / (2. * 9.81);
        (resting + work + momentum).min(radius * 0.8).min(0.185)
    }

    fn blocked_rise(&self, from: Vec2, to: Vec2, rise: f32) -> bool {
        if rise <= 0.06 {
            return false;
        }
        if rise > 0.185 {
            return true;
        }
        let mid = (from + to) * 0.5;
        let slope =
            |axis: Vec2| vehicle_ground(mid + axis * 0.06) - vehicle_ground(mid - axis * 0.06);
        let normal = pt(slope(Vec2::X), slope(Vec2::Y)).normalize_or_zero();
        rise > self.vehicle_rise_allowed(normal)
    }

    fn vehicle_shape(car: bool) -> (f32, f32, f32) {
        if car {
            (1.28, 1.01, 1.53)
        } else {
            (0.51, 0.355, 1.94)
        }
    }
    // Rotation alone can swing a wheel through a railing or over a kerb.
    // Sweep both ends at the same resolution as forward travel.
    pub fn limit_vehicle_turn(&mut self, previous: f32) {
        let delta = self.face - previous;
        if delta.abs() < 1e-6 {
            return;
        }
        let (half, r, head) = Self::vehicle_shape(self.driving);
        let count = (delta.abs() * half / 0.08).ceil().max(1.) as usize;
        let mut angle = previous;
        for i in 1..=count {
            let next = previous + delta * (i as f32 / count as f32);
            let blocked = [-half, -half * 0.5, half * 0.5, half].iter().any(|&arm| {
                let a = self.p + dir(angle) * arm;
                let b = self.p + dir(next) * arm;
                let level = vehicle_ground(b);
                self.blocked_rise(a, b, level - vehicle_ground(a))
                    || self.motion.solids.iter().any(|s| {
                        s.overlaps(b, r, level + 0.095, level + head) && s.gap(b) < s.gap(a) - 1e-6
                    })
            });
            if blocked {
                if self.driving || (self.bike && self.eye_view()) {
                    self.velocity = dir(angle) * self.velocity.dot(dir(self.face));
                }
                self.face = angle;
                return;
            }
            angle = next;
        }
    }
    // Check the wheelbase as well as the centre and both ends. Allow
    // backtracking out of a contact when the distance is increasing.
    pub fn vehicle_step(&mut self, dt: f32) {
        let (half, r, head) = Self::vehicle_shape(self.driving);
        let axis = dir(self.face) * half;
        let delta = self.velocity * dt;
        let steps = (delta.length() / 0.1).ceil().max(1.);
        let mut contact = None;
        let mut force = 0.;
        let mut climbed = 0.;
        for _ in 0..steps as usize {
            for d in [pt(delta.x / steps, 0.), pt(0., delta.y / steps)] {
                if d == Vec2::ZERO {
                    continue;
                }
                let next = self.p + d;
                let h = vehicle_ground(next);
                let mut blocked = false;
                let mut trailing_rise = 0.;
                let trailing = if axis.dot(d) >= 0. { -axis } else { axis };
                for offset in [-axis, -axis * 0.5, Vec2::ZERO, axis * 0.5, axis] {
                    let q = next + offset;
                    let level = vehicle_ground(q);
                    let previous = vehicle_ground(self.p + offset);
                    let rise = level - previous;
                    if offset == trailing && rise > 0.06 {
                        trailing_rise = rise;
                    }
                    if self.blocked_rise(self.p + offset, q, rise) {
                        // d is axis-aligned; keep a stopped wheel at exactly
                        // zero speed even with a fractional simulation step.
                        let normal = -d / d.abs().max_element();
                        let incoming = -self.velocity.dot(normal);
                        if incoming > force {
                            force = incoming;
                            contact = Some((xyz(q, level + 0.52), normal));
                        }
                        blocked = true;
                        break;
                    }
                    if let Some(b) = self.motion.solids.iter().find(|b| {
                        b.overlaps(q, r, level + 0.095, level + head)
                            && b.gap(q) < b.gap(q - d) - 1e-6
                    }) {
                        // SDF gradient gives the outward normal, even at an oblique corner.
                        let grad = |e: Vec2| b.gap(q + e * 0.005) - b.gap(q - e * 0.005);
                        let normal = pt(grad(Vec2::X), grad(Vec2::Y))
                            .try_normalize()
                            .unwrap_or(-d.normalize());
                        let incoming = -self.velocity.dot(normal);
                        if incoming > force {
                            force = incoming;
                            contact = Some((xyz(q - normal * r, level + 0.52), normal));
                        }
                        blocked = true;
                        break;
                    }
                }
                if !blocked {
                    // Account for the step once at the trailing probe. Slowing
                    // at the centre can strand the rear wheel on the same lip.
                    climbed += trailing_rise;
                    self.p = next;
                    self.h = h;
                }
            }
        }
        if let Some((at, n)) = contact {
            let tangent = self.velocity + n * force;
            let bounce = if force > 2.2 { 0.16 } else { 0. };
            self.velocity = tangent * 0.86 + n * (force * bounce);
            self.motion.fx.hit(at, n, force);
            // Defer until the traffic pass so a wall and a car in one
            // tick do not charge two separate injuries for the same stop.
            self.motion
                .wall_hit
                .strongest(incident::crash::Hit::seated(force, -n, self.driving));
        }
        if climbed > 0. {
            let radius = street::tyre_radius(self.driving, self.scooter);
            self.velocity *= (-0.22 * climbed / radius).exp();
        }
        self.wet_vehicle(dt);
    }
    pub fn vehicle_room(&self, scene: &Scene, car: bool) -> bool {
        if self.attack_timer > 0.
            || self.thrown.is_some()
            || self.dodge_timer > 0.
            || (self.h - surface_height(self.p, self.h + 0.08)).abs() > 0.12
            || self.vy.abs() > 0.35
            || !self.motion.can_ride()
        {
            return false;
        }
        let (half, radius, head) = Self::vehicle_shape(car);
        let axis = dir(if car || self.eye_view() {
            self.yaw
        } else {
            self.face
        }) * half;
        let mut moving = Vec::new();
        if !self.sightseeing() {
            self.props.contacts_near(self.p, &mut moving);
        }
        self.library.contacts(&mut moving);
        moving.extend(self.pursuit.as_ref().and_then(|p| p.parked_car()));
        [-axis, -axis * 0.5, Vec2::ZERO, axis * 0.5, axis]
            .into_iter()
            .all(|offset| {
                let p = self.p + offset;
                let level = vehicle_ground(p);
                water(p, level) < 0.01
                    && !scene
                        .solids
                        .as_deref()
                        .unwrap_or_default()
                        .iter()
                        .chain(&moving)
                        .any(|b| b.overlaps(p, radius, level + 0.095, level + head))
            })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motion_review_jump_tucks_at_apex_then_reaches_for_landing() {
        let mut g = Game::default();
        let mut peak = 0_f32;
        for i in 0..48 {
            g.foot_step(1. / 60., i == 0, false);
            let Ride::Action(pose) = g.body_pose() else {
                panic!("lost jump pose at {i}")
            };
            let mut high = 0_f32;
            for side in [-1., 1.] {
                let [a, b, c] = pose.leg(side, 0., 0.);
                assert!(
                    (a.distance(b) - 0.397).abs() < 0.002 && (c.distance(b) - 0.397).abs() < 0.002
                );
                high = high.max(c.y);
            }
            peak = peak.max(g.h);
            if i == 23 {
                assert!(high > 0.32, "apex ankle {high}");
            }
            if i == 45 {
                assert!(high < 0.16, "before contact {high}");
            }
        }
        assert!((peak - 1.16).abs() < 0.015 && g.motion.grounded);
    }
    #[test]
    fn motion_review_joint_parallel_to_bend_pole_preserves_bones() {
        for end in [Vec3::ZERO, -Vec3::Z * 0.41, Vec3::Y * 0.24] {
            let joint = Pose::joint(Vec3::ZERO, end, end, 0.397);
            assert!((joint.length() - 0.397).abs() < 0.0001);
            assert!((joint.distance(end) - 0.397).abs() < 0.0001);
        }
    }
    #[test]
    fn contact_tiles_preserve_nearby_fixtures_and_their_order() {
        let mut scene = world();
        let solids = scene.solids.as_deref().unwrap();
        assert!(scene.contacts_grid.is_some());
        for i in -40..=40 {
            let edge = pt(i as f32, ((i * 37) % 49) as f32) * CONTACT_TILE;
            for delta in [-0.001, 0., 0.001] {
                let p = edge + pt(delta, -delta);
                let near = |s: &Solid| s.gap(p) < 23.;
                assert!(
                    scene
                        .contact_candidates(p)
                        .filter(near)
                        .eq(solids.iter().copied().filter(near)),
                    "{p:?}"
                );
            }
        }
        // A modified scene must fall back to the complete ordered list.
        scene.collider(Vec3::Y, Vec3::ONE);
        assert!(
            scene
                .contact_candidates(Vec2::ZERO)
                .eq(scene.solids.as_ref().unwrap().iter().copied())
        );
    }

    fn advance(g: &mut Game, frames: usize, speed: f32, jump: bool) {
        for frame in 0..frames {
            g.velocity = dir(g.face) * speed;
            g.foot_step(1. / 60., jump && frame == 0, false);
            assert!(g.p.is_finite() && g.h.is_finite());
        }
    }
    fn sortie_runner() -> Game {
        let mut g = Game::default();
        g.start_extraction();
        g.p = Vec2::ZERO;
        g.h = 0.;
        g.yaw = 0.;
        g.face = 0.;
        g.motion.grounded = true;
        g
    }

    #[test]
    fn sortie_mantle_hold_keeps_momentum_and_a_clear_body() {
        for hz in [30, 60, 144] {
            let dt = 1. / hz as f32;
            for (gap, height) in [(0.293, 1.05), (0.78, 1.42), (1.45, 1.98)] {
                let mut g = sortie_runner();
                let wall = Solid::new(pt(0., -gap - 1.), 0., pt(4., 2.), 0., height);
                g.motion.solids.push(wall);
                let wish = Vec2::NEG_Y;
                g.velocity = wish * 5.2;
                let mut frames = 0;
                let mut last = 0.;
                for frame in 0..hz {
                    let (p, eye) = (g.p, g.h + g.motion.head_height());
                    g.velocity = chase::fps_velocity(g.velocity, wish, 5.2, g.motion.grounded, dt);
                    g.foot_step_with_input(dt, frame == 0, frames == 0, wish);
                    assert!(g.p.y <= p.y && g.h + g.motion.head_height() >= eye - 0.0001);
                    assert!(fits(&g.motion.solids, g.p, g.face, Stance::Stand, g.h));
                    if let Some((phase, rise, edge)) = g.motion.mantle_phase() {
                        if frames == 0 {
                            assert!(((frame + 1) as f32 * dt - MANTLE_HOLD).abs() < dt);
                        }
                        assert!(phase > last && phase < 1. && rise > 0.);
                        assert!(edge.distance(vec3(0., height, -gap)) < 0.002);
                        last = phase;
                        frames += 1;
                    } else if frames > 0 {
                        break;
                    }
                }
                assert!(
                    frames > 0 && frames as f32 * dt <= 0.42,
                    "{hz} Hz, {height} m"
                );
                assert!(g.motion.grounded && !g.motion.climbing() && g.p.y < -gap);
                assert_eq!(g.h, height);
                assert!(g.velocity.dot(wish) > 5.);
            }
        }
    }

    #[test]
    fn sortie_mantle_taps_and_early_release_keep_a_normal_jump() {
        let wish = Vec2::NEG_Y;
        for hz in [30, 60, 144] {
            let dt = 1. / hz as f32;
            for threshold in [dt, 0.125] {
                let mut g = sortie_runner();
                g.motion
                    .solids
                    .push(Solid::new(pt(0., -1.4), 0., pt(4., 2.), 0., 1.45));
                for i in 0..hz {
                    g.velocity = chase::fps_velocity(g.velocity, wish, 5.2, g.motion.grounded, dt);
                    g.foot_step_with_input(dt, i == 0, (i + 1) as f32 * dt <= threshold, wish);
                    assert!(i > 0 || g.vy > 0.);
                    assert!(!g.motion.climbing() && g.p.y > -0.12);
                }
                assert!(g.motion.grounded && g.h == 0.);
            }
        }
    }

    #[test]
    fn sortie_mantle_respects_input_clearance_and_landing_buffer() {
        let wall = Solid::new(pt(0., -1.4), 0., pt(4., 2.), 0., 0.94);
        let dt = 1. / 60.;
        for wish in [Vec2::ZERO, Vec2::Y, Vec2::X] {
            let mut g = sortie_runner();
            g.motion.solids.push(wall);
            for i in 0..15 {
                g.foot_step_with_input(dt, i == 0, true, wish);
                assert!(g.vy > 0. && !g.motion.climbing());
            }
        }
        let mut g = sortie_runner();
        g.motion
            .solids
            .extend([wall, Solid::new(Vec2::ZERO, 0., pt(4., 0.5), 2.02, 2.15)]);
        for i in 0..60 {
            g.velocity = Vec2::NEG_Y * 5.2;
            g.foot_step(dt, i == 0, true);
            assert!(!g.motion.climbing() && g.p.y > -0.12);
        }
        // Press just before a landing, then release. No movement is
        // needed for the jump to fire, and a held key never repeats it.
        let mut g = sortie_runner();
        g.h = 0.14;
        g.vy = -2.6;
        let mut launches = 0;
        for i in 0..100 {
            let old = g.vy;
            g.foot_step(dt, i == 0, i > 8);
            if old <= 0. && g.vy > 0. {
                launches += 1;
            }
        }
        assert_eq!(launches, 1);
        assert!(g.motion.grounded);

        // Input is also buffered during the last part of the mantle.
        let mut g = sortie_runner();
        g.motion.solids.push(Solid { top: 1.45, ..wall });
        let mut queued = false;
        for i in 0..60 {
            let tap = !queued && g.motion.mantle_phase().is_some_and(|(k, _, _)| k > 0.74);
            queued |= tap;
            g.foot_step_with_input(dt, i == 0 || tap, i < 10, Vec2::NEG_Y);
            if queued && g.vy > 0. {
                break;
            }
        }
        assert!(queued && g.h > 1.45 && g.vy > 0.);
    }

    #[test]
    fn sortie_mantle_never_combines_walkable_risers() {
        // Both steps fit under the old 1 m ledge probe. Together they
        // qualify as a wall, yet neither one requires a mantle.
        let mut g = sortie_runner();
        g.motion.solids.extend([
            Solid::new(pt(0., -0.53), 0., pt(4., 0.36), 0., 0.16),
            Solid::new(pt(0., -1.71), 0., pt(4., 2.), 0., 0.32),
        ]);
        assert!(g.motion.ledge(g.p, 0., 0., 1.68).is_some());
        assert!(g.motion.mantle(g.p, 0., 0.).is_none());
        // Start moving with the hold already armed and both step faces
        // still ahead. Waiting to arm during the walk misses this seam.
        for _ in 0..12 {
            g.foot_step_with_input(1. / 60., false, true, Vec2::ZERO);
        }
        g.velocity = Vec2::NEG_Y * 5.2;
        for _ in 0..12 {
            g.foot_step(1. / 60., false, true);
            assert!(!g.motion.climbing());
        }

        let scene = world();
        for (x, start, end, floor) in [
            (library::NORTH_STAIR_X, -65., -46., 0.),
            (6.2, 65., 46., 0.),
            (8.52, -11.15, 2.84, library::DECK),
        ] {
            for (hz, tap, hold) in [(30, false, false), (60, true, false), (144, true, true)] {
                let mut g = sortie_runner();
                g.p = library::CENTER + pt(x, start);
                g.h = floor;
                let wish = Vec2::Y * (end - start).signum();
                g.yaw = if wish.y > 0. { PI } else { 0. };
                g.face = g.yaw;
                let dt = 1. / hz as f32;
                let mut pressed = false;
                for i in 0..3 * hz {
                    let z = g.p.y - library::CENTER.y;
                    if (end - z) * wish.y <= 0. {
                        break;
                    }
                    if i % 16 == 0 {
                        g.nearby_solids(&scene);
                    }
                    let jump = tap && !pressed && g.h > floor + 0.25;
                    pressed |= jump;
                    g.velocity = chase::fps_velocity(g.velocity, wish, 9.54, g.motion.grounded, dt);
                    g.foot_step_with_input(dt, jump, hold && pressed, wish);
                    assert!(!g.motion.climbing(), "x={x}, z={z}, {hz} Hz");
                }
                assert_eq!(pressed, tap);
                assert!(
                    (g.p.y - library::CENTER.y - end).abs() < 0.35,
                    "stuck at {:?} on x={x}, {hz} Hz",
                    g.p
                );
            }
        }
    }

    #[test]
    fn running_jump_catches_a_ledge_but_a_low_beam_blocks_it() {
        let wall = Solid::new(pt(0., -3.7), 0., pt(5., 3.), 0., 2.45);
        let mut g = Game {
            p: Vec2::ZERO,
            ..Default::default()
        };
        g.motion.solids.push(wall);
        advance(&mut g, 1, 6., true);
        assert!(g.vy > 0. && !g.motion.climbing());
        advance(&mut g, 22, 6., false);
        assert!(g.motion.climbing());
        advance(&mut g, 90, 0., false);
        assert_eq!(g.h, wall.top);
        g.reset_motion();
        g.p = pt(0., -1.8);
        g.motion
            .solids
            .extend([wall, Solid::new(pt(0., -1.8), 0., pt(4., 0.9), 2.01, 2.11)]);
        advance(&mut g, 90, 4., true);
        assert!(g.p.y > -2. && g.h == 0.);
    }
    #[test]
    fn sightseeing_dismount_inside_a_barrier_leaves_a_way_out() {
        let mut stage = Scene::stage();
        let p = pt(-392.6, 63.);
        stage.cube(p.x - 1., 2., p.y, 0.2, 4., 4., 0x666666);
        let mut g = Game {
            mode: PlayMode::Sightseeing,
            driving: true,
            p,
            ..Default::default()
        };
        g.request_vehicle(VehicleKind::Car, &stage);
        g.step_vehicle_action(1.);
        g.nearby_solids(&stage);
        assert!(fits(&g.motion.solids, p, 0., Stance::Stand, 0.));
        assert!(!fits(&g.motion.solids, p - Vec2::X, 0., Stance::Stand, 0.));
        g.p += Vec2::Y;
        g.nearby_solids(&stage);
        assert!(!fits(&g.motion.solids, p, 0., Stance::Stand, 0.));
    }

    #[test]
    fn mounting_checks_takeoff_and_both_ends_of_the_vehicle() {
        let s = Scene::stage();
        let mut g = Game {
            p: library::CENTER + pt(0., 35.22),
            h: library::DECK,
            ..Default::default()
        };
        assert!(!g.vehicle_room(&s, false) && !g.vehicle_room(&s, true));
        g.library.open = true;
        g.library.step(1.);
        assert!(!g.vehicle_room(&s, true));
        g.h = 0.;
        g.p = START;
        assert!(g.vehicle_room(&s, true));
        g.motion
            .solids
            .push(Solid::new(g.p - Vec2::Y * 2., 0., pt(3., 3.), 0., 2.4));
        advance(&mut g, 1, 0., true);
        assert!(g.motion.climbing() && !g.vehicle_room(&s, false));
    }
    #[test]
    fn pushing_against_an_overhang_does_not_cancel_the_jump() {
        let scene = world();
        for rate in [20., 30., 60., 90., 144.] {
            let dt = 1. / rate;
            let mut g = Game {
                p: library::CENTER + pt(-10., 43.012),
                h: library::DECK + 1.06,
                ..Default::default()
            };
            g.nearby_solids(&scene);
            for frame in 0..(rate * 1.85) as i32 {
                g.velocity = pt(0., -4.2);
                g.foot_step(dt, frame == 0, true);
            }
            assert!(
                (g.h - library::DECK - 3.3).abs() < 0.01,
                "{rate} {} {:?}",
                g.h,
                g.p
            );
        }
    }
    #[test]
    fn vehicles_fit_real_passages_and_enter_water() {
        let scene = world();
        for car in [false, true] {
            let mut g = Game {
                driving: car,
                bike: !car,
                p: pt(113., -349.),
                velocity: pt(0., -13.),
                ..Default::default()
            };
            g.nearby_solids(&scene);
            for _ in 0..40 {
                g.vehicle_step(0.025);
            }
            assert!(
                g.p.y < -354.2 && g.motion.water > 0.15 && g.velocity.length() < 10.,
                "{:?} {}",
                g.p,
                g.motion.water
            );
            g.p = pt(0., -256.);
            g.reset_motion();
            g.velocity = pt(0., -13.);
            for _ in 0..60 {
                g.nearby_solids(&scene);
                g.vehicle_step(0.025);
            }
            assert!(g.p.y < -274., "{:?}", g.p);
        }
    }
    #[test]
    fn continuous_run_from_plinth_to_awnings_then_fall() {
        let s = world();
        let mut g = Game::default();
        g.practice();
        g.nearby_solids(&s);
        for rise in [1.06, 3.30, 5.46] {
            let top = library::DECK + rise;
            let base = g.h;
            advance(&mut g, 1, 0., true);
            if top - base > 1.62 {
                assert!(g.vy > 0.);
            }
            advance(&mut g, 22, 0., false);
            assert!(
                g.motion.climbing(),
                "{} {:?} {} vy={} {}",
                top,
                g.p,
                g.h,
                g.vy,
                g.motion.hint
            );
            advance(&mut g, 76, 0., false);
            assert!((g.h - top).abs() < 0.02, "{} {:?}", g.h, g.p);
            if rise < 5.4 {
                advance(&mut g, 90, 4., false);
            }
        }
        g.face = PI;
        advance(&mut g, 108, 7., false);
        assert!(g.h <= library::DECK && g.p.y > library::CENTER.y + library::APRON);
        advance(&mut g, 147, 7., false);
        assert_eq!(g.h, 0.);
    }
    #[test]
    fn crawl_passes_under_the_table_and_standing_requires_headroom() {
        let s = world();
        let mut g = Game {
            practice_spot: 1,
            ..Default::default()
        };
        g.practice();
        g.nearby_solids(&s);
        advance(&mut g, 60, 4.2, false);
        assert!((g.p - library::CENTER).y > 44.39);
        g.change_stance(Stance::Squat);
        advance(&mut g, 20, 1.8, false);
        assert!(((g.p - library::CENTER).y - 44.1).abs() < 0.25);
        g.change_stance(Stance::Stand);
        assert_eq!(g.motion.stance, Stance::Squat);
        advance(&mut g, 99, 1.8, false);
        assert!(
            (42. ..42.2).contains(&(g.p - library::CENTER).y),
            "{:?}",
            g.p
        );
        g.change_stance(Stance::Crawl);
        advance(&mut g, 77, 0.91, false);
        assert!(
            (40.6..41.2).contains(&(g.p - library::CENTER).y),
            "{:?}",
            g.p
        );
        g.change_stance(Stance::Squat);
        assert_eq!(g.motion.stance, Stance::Crawl);
        advance(&mut g, 155, 0.91, false);
        assert!((g.p - library::CENTER).y < 39., "{:?}", g.p);
        g.change_stance(Stance::Stand);
        assert_eq!(g.motion.stance, Stance::Stand);
    }
    #[test]
    fn real_doors_can_open_and_the_desk_lends_one_book() {
        let s = world();
        let mut g = Game {
            practice_spot: 2,
            ..Default::default()
        };
        g.practice();
        g.nearby_solids(&s);
        advance(&mut g, 62, 4.2, false);
        assert!((g.p - library::CENTER).y > 34.6 && (g.p - library::CENTER).y < 35.1);
        assert!(g.library_action());
        g.library.step(1.);
        g.nearby_solids(&s);
        advance(&mut g, 147, 4.2, false);
        assert!(
            (26.6..27.2).contains(&(g.p - library::CENTER).y),
            "{:?}",
            g.p
        );
        assert!(g.library_action() && g.library.checked_out);
        assert!(g.library_action() && !g.library.checked_out);
    }
    #[test]
    fn library_doors_block_when_closed_and_allow_smooth_round_trips() {
        let scene = world();
        for side in [-1., 1.] {
            let heading = if side > 0. { 0. } else { PI };
            let start = |x| Game {
                p: library::CENTER + pt(x, side * 37.),
                yaw: heading,
                face: heading,
                h: library::DECK,
                ..Default::default()
            };
            let depth = |g: &Game| (g.p - library::CENTER).y * side;
            let step = |g: &mut Game| {
                g.library.step(1. / 60.);
                g.nearby_solids(&scene);
                advance(g, 1, 4.2, false);
                g.nearby_solids(&scene);
            };
            let mut g = start(0.);
            for _ in 0..55 {
                step(&mut g);
            }
            assert!(depth(&g) > 34.55, "closed door, side {side}");
            assert!(g.library_action(), "door prompt, side {side}");
            for _ in 0..45 {
                g.library.step(1. / 60.);
            }

            for outward in [false, true] {
                if outward {
                    g.yaw += PI;
                    g.face += PI;
                }
                g.nearby_solids(&scene);
                let mut previous = g.camera(&scene.walls).position;
                for _ in 0..if outward { 108 } else { 90 } {
                    step(&mut g);
                    let camera = g.camera(&scene.walls).position;
                    assert!((g.h - library::DECK).abs() < 0.02, "floor, side {side}");
                    assert!(
                        camera.is_finite()
                            && (camera.y - previous.y).abs() < 0.05
                            && !g.motion.camera_hit(camera.xz(), camera.y),
                        "camera during crossing, side {side}"
                    );
                    previous = camera;
                }
                assert!(
                    if outward {
                        depth(&g) > 36.
                    } else {
                        depth(&g) < 30.
                    },
                    "side {side}, outward {outward}: {}",
                    depth(&g)
                );
            }

            let mut wall = start(4.6);
            wall.library.open = true;
            wall.library.step(1.);
            for _ in 0..90 {
                step(&mut wall);
            }
            assert!(depth(&wall) > 34.55, "adjacent wall, side {side}");
        }
    }

    #[test]
    fn houde_paths_leave_room_for_the_approach_and_six_lower_doors() {
        let scene = world();
        let boxes = scene.solids.as_deref().unwrap();
        let passage = |x, z| {
            let p = library::CENTER + pt(x, z);
            assert!(fits(boxes, p, 0., Stance::Stand, 0.), "blocked at {p:?}");
        };
        for side in [-1., 1.] {
            for j in 0..=22 {
                let z = library::STAIR_END + 0.5 + j as f32;
                passage(0., z);
                passage(side * 9., z);
            }
            for j in 0..=14 {
                passage(side * 17.075, library::APRON + 1. + j as f32);
                for z in [-20., 20.] {
                    passage(side * (library::BASE_X + 1.5 - j as f32), z);
                }
            }
        }
    }
    #[test]
    fn roof_traces_preserve_the_light_well_and_distinct_teaching_blocks() {
        let scene = world();
        let roof = |x, z| support(scene.solids.as_deref().unwrap(), pt(x, z), 100.);
        let rim = library::DECK + library::HEIGHT;
        let hall = |x, z| roof(x + library::CENTER.x, z + library::CENTER.y);
        for k in [-1., 1.] {
            assert!((hall(k * 36., 0.) - (rim - 5.2)).abs() < 0.5);
            assert!((hall(k * 40., 29.) - rim).abs() < 0.5);
            assert!(hall(k * 46., 29.) <= library::DECK + 0.01);
            assert!((hall(0., k * 33.) - rim).abs() < 0.5);
            assert!(hall(0., k * 42.) <= library::DECK + 0.01);
        }
        assert!(hall(0., 0.) < rim - 30.);
        // Both west light wells and the larger east court must stay open.
        assert!((18. ..19.).contains(&roof(-220., -258.)));
        assert!((20. ..22.).contains(&roof(-144., -252.)));
        for x in [-179., -130.] {
            assert!(roof(x, -261.) < 0.1);
        }
        assert!(roof(140., -267.) < 0.1 && roof(140., -238.) < 0.1);
        assert!(roof(140., -279.) > 20. && roof(140., -255.) > 20.);
        assert!(roof(0., -330.) > 22. && roof(0., -302.) > 28.);
        assert!((9. ..10.).contains(&roof(0., -314.)));
        for k in [-1., 1.] {
            assert!(roof(k * 54., -264.) < 0.1);
            assert!(roof(k * 39., -334.) < 0.1);
            assert!(roof(k * 63., -246.) > 24.);
        }
    }

    #[test]
    fn garden_visits_land_on_clear_ground_and_do_not_skip_the_trial() {
        let s = world();
        let mut g = Game {
            bike: true,
            bird: true,
            ..Default::default()
        };
        for _ in 0..6 {
            g.visit_garden();
            g.nearby_solids(&s);
            assert!(!g.bird && !g.bike && !g.driving);
            assert!(
                fits(&g.motion.solids, g.p, g.face, Stance::Stand, g.h),
                "{:?}",
                g.p
            );
            assert!((g.h - surface_height(g.p, 0.)).abs() < 0.001);
            let cam = g.camera(&s.walls);
            assert!(
                cam.position.distance(cam.target) > 2.3,
                "blocked view at {:?}",
                g.p
            );
        }
        let p = g.p;
        g.trial = true;
        g.visit_garden();
        assert_eq!(g.p, p);
    }

    #[test]
    fn bole_stairs_allow_both_approaches_in_both_directions() {
        let s = world();
        let turn = Vec2::from_angle(std::f32::consts::FRAC_PI_4);
        for x in [-4.1, 4.1] {
            let at = |z| pt(234., -193.) + turn.rotate(pt(x, z));
            for (a, b) in [(at(-1.), at(12.5)), (at(12.5), at(-1.))] {
                let mut g = Game {
                    p: a,
                    h: surface_height(a, 0.),
                    ..Default::default()
                };
                let inc = (b - a) / 270.;
                g.face = inc.x.atan2(-inc.y);
                for i in 0..270 {
                    if i % 30 == 0 {
                        g.nearby_solids(&s);
                    }
                    let h = g.h;
                    g.velocity = inc * 60.;
                    g.foot_step(1. / 60., false, false);
                    assert!((g.h - h).abs() < 0.155);
                }
                assert!(
                    g.p.distance(b) < 0.1,
                    "stopped at {:?}, expected {b:?}",
                    g.p
                );
                assert!((g.h - boxue::grade(b)).abs() < 0.01);
            }
        }
    }

    #[test]
    fn slopes_and_steps_support_riders_and_walkers() {
        let s = world();
        for (a, b, peak) in [
            (pt(0., -255.), pt(0., -303.), 0.71),
            (
                pt(0., -244.) + dir(0.59) * 12.,
                pt(0., -244.) + dir(0.59) * 34.,
                0.71,
            ),
            (pt(150., -201.), pt(145., -172.), 5.),
            (pt(298., -336.), pt(269., -349.), 5.9),
        ] {
            for bike in [false, true] {
                let mut g = Game {
                    p: a,
                    bike,
                    h: boxue::grade(a),
                    ..Default::default()
                };
                let mut high = 0f32;
                for (start, end) in [(a, b), (b, a)] {
                    let inc = (end - start) / 480.;
                    g.face = inc.x.atan2(-inc.y);
                    for i in 0..480 {
                        if i % 35 == 0 {
                            g.nearby_solids(&s);
                        }
                        g.velocity = inc * 60.;
                        let last = g.h;
                        if bike {
                            g.vehicle_step(1. / 60.);
                        } else {
                            g.foot_step(1. / 60., false, false);
                        }
                        high = high.max(g.h);
                        assert!(
                            (g.h - last).abs() < 0.17,
                            "abrupt change {:?} {} {}",
                            g.p,
                            last,
                            g.h
                        );
                        assert!(
                            (g.h - boxue::grade(g.p)).abs() < 0.009,
                            "ground at {:?} {}",
                            g.p,
                            g.h
                        );
                    }
                    assert!(
                        g.p.distance(end) < 18.5,
                        "{bike} {:?} expected near {end:?}",
                        g.p
                    );
                }
                if !bike {
                    assert!(high >= peak, "{a:?} {high}");
                }
            }
        }
    }

    #[test]
    fn wheel_radius_drive_and_normal_speed_control_kerb_clearance() {
        let mut g = Game {
            bike: true,
            ..Game::default()
        };
        let slow = g.vehicle_rise_allowed(Vec2::X);
        assert!(slow > 0.08 && slow < 0.10);
        g.velocity = Vec2::Y * 12.;
        assert_eq!(slow, g.vehicle_rise_allowed(Vec2::X));
        g.suspension.drive = Vec2::X * 4.;
        assert!(g.vehicle_rise_allowed(Vec2::X) > 0.152);
        g.suspension.drive = Vec2::ZERO;
        g.velocity = Vec2::X * 10.;
        assert!(g.vehicle_rise_allowed(Vec2::X) > 0.152);
        g.scooter = true;
        assert!(g.vehicle_rise_allowed(Vec2::X) < 0.145);
        g.driving = true;
        assert!(g.vehicle_rise_allowed(Vec2::X) < 0.20);
    }

    #[test]
    fn rear_approaches_clear_the_retaining_edge_and_lower_lawns() {
        let scene = world();
        let solids = scene.solids.as_deref().unwrap();
        let approach = |a: Vec2, b: Vec2| {
            for i in 0..=48 {
                let p = a.lerp(b, i as f32 / 48.);
                assert!(
                    fits(solids, p, 0., Stance::Stand, 0.),
                    "blocked approach {p:?}"
                );
            }
        };
        approach(pt(316., 10.), pt(316., 20.));
        approach(pt(280., -45.625), pt(329., -45.625));
        approach(pt(209., 6.), pt(238., 6.));
        let at = |x, z| library::CENTER + pt(x, z);
        for k in [-1., 1.] {
            approach(at(k * 30., -63.), at(k * 30., -49.));
            approach(at(k * 17.375, 63.), at(k * 17.375, 49.));
            for z in [-20., 20.] {
                approach(at(k * 65., z), at(k * 53.5, z));
            }
        }
        for p in [pt(232.19, -14.), pt(273.7, 47.8), pt(329., -40.585)] {
            assert!(
                !fits(solids, p, 0., Stance::Stand, 0.),
                "missing solid {p:?}"
            );
        }
    }
    #[test]
    fn science_spans_and_meiling_approaches_are_passable() {
        let scene = world();
        for (x, z) in [(167.8, 6.), (173.25, -42.)] {
            let p = pt(x, z);
            assert!(
                scene
                    .contact_candidates(p)
                    .any(|b| b.overlaps(p, 0.2, 4., 5.))
            );
            for offset in [-1., 0., 1.] {
                let q = p + pt(0., offset);
                assert!(
                    !scene
                        .contact_candidates(q)
                        .any(|b| b.overlaps(q, 1., 0.16, 3.8))
                );
            }
        }
        for p in [
            pt(170.47, -46.76),
            pt(205., 32.75),
            pt(202.2, -4.8),
            pt(225.6, -13.5),
            pt(149.4, 60.7),
            pt(255.3, -370.82),
            pt(259.6, -358.4),
        ] {
            assert!(!clear(&scene.walls, p, 0.14), "missing footprint at {p:?}");
            let h = boxue::grade(p);
            assert!(
                scene
                    .contact_candidates(p)
                    .any(|b| b.overlaps(p, 0.14, h + 0.12, h + 1.6)),
                "missing solid at {p:?}"
            );
        }
        let grade = |p| boxue::grade(p) + campus::grade(p);
        for case in 0..5 {
            let mut g = Game::default();
            match case {
                0 => g.mode = PlayMode::Sightseeing,
                1 => g.mode = PlayMode::Daily,
                2 => g.start_invasion(0),
                3 => g.start_extraction(),
                _ => {
                    g.deploy_defense(0);
                    g.step_insertion(0.1, &scene, true);
                }
            }
            for (start, end) in [
                (pt(107., -42.), pt(107., 6.)),
                (pt(107., 6.), pt(107., 52.)),
                (pt(107., 52.), pt(139., 52.)),
                (pt(107., 6.), pt(136., 6.)),
                (pt(140.5, 14.), pt(140.5, -3.)),
                (pt(107., -42.), pt(146., -42.)),
                (pt(146., -42.), pt(163., -42.)),
                (pt(163., -42.), pt(162., -61.)),
                (pt(162., -61.), pt(161., -74.)),
                (pt(169., -74.), pt(149., -74.)),
                (pt(149., -74.), pt(137., -77.)),
                (pt(137., -77.), pt(137., -101.)),
                (pt(161., -74.), pt(161., -85.)),
                (pt(161., -85.), pt(154., -107.)),
                (pt(90., -93.), pt(104., -96.)),
                (pt(90., -62.), pt(105., -63.)),
                (pt(224., -208.), pt(224., -226.)),
                (pt(224., -226.), pt(235., -231.)),
                (pt(235., -231.), pt(241., -236.)),
                (pt(241., -236.), pt(233., -247.)),
                (pt(233., -247.), pt(231., -265.)),
                (pt(231., -265.), pt(237., -276.)),
                (pt(237., -276.), pt(240., -290.)),
                (pt(158., 6.), pt(180., 6.)),
                (pt(163., -42.), pt(186., -42.)),
                (pt(134., 54.), pt(166., 54.)),
                (pt(258., -383.8), pt(250., -369.)),
                (pt(268., -383.8), pt(260., -369.)),
                (pt(241., -366.8), pt(254., -366.8)),
                (pt(251., -366.8), pt(257., -357.)),
                (pt(257., -357.), pt(269., -349.)),
            ] {
                for (a, b) in [(start, end), (end, start)] {
                    assert!(
                        clear_segment(&scene.walls, a, b, 0.41),
                        "map {a:?} to {b:?}"
                    );
                    let delta = b - a;
                    g.reset_motion();
                    g.p = a;
                    g.h = grade(a);
                    g.face = delta.x.atan2(-delta.y);
                    for _ in 0..40 {
                        g.nearby_solids(&scene);
                        advance(&mut g, 10, delta.length() * 0.15, false);
                    }
                    assert!(
                        g.p.distance(b) < 0.2 && (g.h - grade(b)).abs() < 0.15,
                        "mode {case} from {a:?} to {b:?} stopped at {:?} height {}",
                        g.p,
                        g.h
                    );
                }
            }
        }
    }
    #[test]
    fn campus_gates_have_separate_open_lanes_and_solid_landmarks() {
        let scene = world();
        let out = (GATE - pt(359., -323.)).normalize();
        let right = -out.perp();
        let east = zhiyuan::PLACES[36].center;
        let west = zhiyuan::PLACES[38].center;
        for p in [
            GATE + right * 15.7,
            GATE + right * 16. + out * 3.68,
            GATE - right * 12.75,
            GATE + right * 7.65,
            east - Vec2::Y * 9.72,
            east - Vec2::Y * 17.6,
            west + pt(-10.3, -10.05),
            pt(-484., 93.56),
            pt(-517., 93.6),
            pt(-509., 125.52),
            pt(-501., 115.),
            pt(-514.3, 75.13),
            pt(-514.3, 81.26),
            pt(407., 114.),
        ] {
            assert!(!clear(&scene.walls, p, 0.18), "missing map footprint {p:?}");
            assert!(
                scene
                    .contact_candidates(p)
                    .any(|b| b.overlaps(p, 0.18, 0.35, 1.66)),
                "missing solid {p:?}"
            );
        }
        for center in [GATE, east, west] {
            assert!(
                !scene
                    .contact_candidates(center)
                    .any(|b| b.overlaps(center, 1., 4., 9.)),
                "old lintel over {center:?}"
            );
        }
        for mode in [PlayMode::Daily, PlayMode::Sightseeing, PlayMode::Invasion] {
            for (center, normal) in [
                (GATE, out),
                (GATE - right * 12.04, out),
                (GATE - right * 13.46, out),
                (east, Vec2::X),
                (east - Vec2::Y * 7.08, Vec2::X),
                (west, -Vec2::X),
                (pt(-509., 110.7), Vec2::X),
                (pt(-518.5, 120.5), pt(-47., 186.3).normalize()),
                (west + pt(-10.3, -8.4), -Vec2::X),
            ] {
                for sign in [-1., 1.] {
                    let step = normal * sign;
                    let mut g = Game {
                        mode,
                        p: center - step * 6.,
                        face: step.x.atan2(-step.y),
                        ..Default::default()
                    };
                    for _ in 0..18 {
                        g.nearby_solids(&scene);
                        advance(&mut g, 10, 4.2, false);
                    }
                    assert!(
                        (g.p - center).dot(step) > 6.
                            && (g.p - center).dot(step.perp()).abs() < 0.2,
                        "lane {center:?} to {step:?} blocked at {:?}",
                        g.p
                    );
                }
            }
        }
    }

    #[test]
    fn boxue_lawn_letters_block_their_footprint_but_leave_two_walks() {
        let scene = world();
        let z = boxue::COURT + 3.95;
        for x in [-3.35, -1.92, 0.02, 1.74, 3.125] {
            let p = pt(x, z);
            assert!(!clear(&scene.walls, p, 0.22));
            assert!(
                scene
                    .contact_candidates(p)
                    .any(|b| b.overlaps(p, 0.22, 1., 1.7))
            );
        }
        for mode in [PlayMode::Daily, PlayMode::Sightseeing, PlayMode::Invasion] {
            for x in [-5., 0., 5.] {
                let p = pt(x, z + 3.);
                let mut g = Game {
                    mode,
                    p,
                    h: boxue::grade(p),
                    face: 0.,
                    ..Default::default()
                };
                for _ in 0..10 {
                    g.nearby_solids(&scene);
                    advance(&mut g, 10, 4.2, false);
                }
                if x == 0. {
                    assert!((z + 0.2..z + 0.85).contains(&g.p.y), "front {:?}", g.p);
                } else {
                    assert!(clear(&scene.walls, pt(x, z), 0.65));
                    assert!(g.p.y < z - 3.5, "side {:?}", g.p);
                }
            }
        }
    }

    #[test]
    fn boxue_steps_and_recessed_doors_match_the_walking_map() {
        let scene = world();
        let obstacles = scene.solids.as_ref().unwrap();
        for (x, z) in [
            (0., -344.29),
            (107.88, -247.7),
            (114.45, -247.7),
            (111.17, -244.42),
            (-102.22, -264.),
        ] {
            let p = pt(x, z);
            assert!(!clear(&scene.walls, p, 0.22), "missing wall {p:?}");
            assert!(
                obstacles.iter().any(|b| b.overlaps(p, 0.22, 0.2, 2.)),
                "missing solid {p:?}"
            );
        }
        for mode in [PlayMode::Daily, PlayMode::Sightseeing, PlayMode::Invasion] {
            for (x, start, end, height) in [
                (0., -355., -345.42, 1.66),
                (-1.7, -355., -345.42, 1.66),
                (107.88, -240., -246.8, 0.),
                (114.45, -240., -246.8, 0.),
                (147.2, -240., -246.8, 0.),
            ] {
                let mut g = Game {
                    mode,
                    p: pt(x, start),
                    ..Default::default()
                };
                for (z, y) in [(end, height), (start, 0.)] {
                    let target = pt(x, z);
                    assert!(clear(&scene.walls, target, 0.36));
                    g.face = if g.p.y < z { PI } else { 0. };
                    let n = (g.p.distance(target) * 60. / 4.2).round() as usize;
                    for i in (0..n).step_by(12) {
                        g.nearby_solids(&scene);
                        advance(&mut g, (n - i).min(12), 4.2, false);
                    }
                    assert!(
                        g.p.distance(target) < 0.14 && (g.h - y).abs() < 0.04,
                        "to {target:?} y={y}, reached {:?} y={}",
                        g.p,
                        g.h
                    );
                }
            }
        }
    }

    #[test]
    fn boxue_portal_bridge_and_portico_have_clear_spans() {
        let scene = world();
        let solids = scene.solids.as_deref().unwrap();
        // Sample both the collision volumes and the map used for routes.
        for (a, b, y) in [
            (pt(0., -270.), pt(0., -320.), 3.8),
            (pt(-43., -314.), pt(43., -314.), 4.5),
            (pt(-230., -251.), pt(-196., -251.), 3.8),
            (pt(96., -255.25), pt(148., -255.25), 3.8),
        ] {
            for i in 0..=32 {
                let p = a.lerp(b, i as f32 / 32.);
                assert!(clear(&scene.walls, p, 1.2), "map {p:?}");
                assert!(
                    !solids.iter().any(|b| b.overlaps(p, 1.2, 0., y)),
                    "span {p:?}"
                );
            }
        }
        for k in [-1., 1.] {
            for i in 0..=36 {
                let p = pt(0., boxue::COURT) + dir(k * i as f32 * PI / 72.) * 35.9;
                assert!(fits(solids, p, 0., Stance::Stand, 0.), "inside arc {p:?}");
            }
        }
    }
    #[test]
    fn library_both_wings_walk_the_full_floor_and_keep_the_facade_solid() {
        let scene = world();
        for sign in [-1., 1.] {
            let mut g = Game {
                p: library::CENTER + pt(0., -30.6),
                h: library::DECK,
                ..Default::default()
            };
            for (x, z) in [
                (35.7, -30.6),
                (35.7, 30.6),
                (27.1, 30.6),
                (27.1, 8.5),
                (18.65, 8.5),
                (18.65, -30.6),
                (-35.7, -30.6),
            ] {
                let target = library::CENTER + pt(sign * x, z);
                let delta = target - g.p;
                g.face = delta.x.atan2(-delta.y);
                let frames = (delta.length() * 60. / 7.7).round() as usize;
                for i in (0..frames).step_by(24) {
                    g.nearby_solids(&scene);
                    advance(&mut g, 24.min(frames - i), 7.7, false);
                }
                assert!(
                    g.p.distance(target) < 0.22 && (g.h - library::DECK).abs() < 0.03,
                    "expected {target:?}, got {:?} at {}",
                    g.p,
                    g.h
                );
            }
            g.nearby_solids(&scene);
            advance(&mut g, 60, 7.7, false);
            let x = (g.p - library::CENTER).x.abs();
            assert!((36.25..library::WING_EDGE).contains(&x), "outside {x}");
        }
    }

    #[test]
    fn library_wing_guidance_reaches_the_portal_from_reading_aisles() {
        let scene = world();
        for (x, z, goal) in [
            (35.7, 17.8, 2),
            (-27.1, -24., 0),
            (24.3, -13., 0),
            (-31.7, 8.5, 2),
        ] {
            let mut g = Game {
                p: library::CENTER + pt(x, z),
                h: library::DECK,
                goal,
                ..Default::default()
            };
            g.library.open = true;
            g.library.step(1.);
            let side = if goal == 0 { 1. } else { -1. };
            for _ in 0..1800 {
                if (g.p - library::CENTER).y * side > 35.4 {
                    break;
                }
                g.navigate(&scene.walls);
                let delta = g.path[1] - g.p;
                g.face = delta.x.atan2(-delta.y);
                g.nearby_solids(&scene);
                advance(&mut g, 1, 4.2, false);
            }
            assert!(
                (g.p - library::CENTER).y * side > 35.4,
                "from {x} {z}, stalled at {:?} via {:?}",
                g.p,
                g.path
            );
        }
    }
    #[test]
    fn library_gallery_has_two_walkable_stairs_and_a_continuous_balcony() {
        let scene = world();
        for sign in [-1., 1.] {
            for pace in [4.2, 7.7] {
                let mut g = Game {
                    p: library::CENTER + pt(sign * 8.52, -11.15),
                    h: library::DECK,
                    ..Default::default()
                };
                let mut walk = |x: f32, z: f32, dh: f32| {
                    let target = library::CENTER + pt(sign * x, z);
                    let delta = target - g.p;
                    g.face = delta.x.atan2(-delta.y);
                    let frames = (delta.length() * 60. / pace).round() as usize;
                    for i in (0..frames).step_by(24) {
                        g.nearby_solids(&scene);
                        advance(&mut g, 24.min(frames - i), pace, false);
                    }
                    assert!(
                        g.p.distance(target) < 0.23 && (g.h - library::DECK - dh).abs() < 0.22,
                        "expected {target:?} at +{dh}, got {:?} at {} ({pace} m/s)",
                        g.p,
                        g.h
                    );
                };
                walk(8.52, 2.84, 5.10);
                walk(13.95, 2.84, 5.10);
                walk(13.95, -18.90, 5.10);
                walk(-13.95, -18.90, 5.10);
                walk(-13.95, 2.84, 5.10);
                walk(-8.52, 2.84, 5.10);
                walk(-8.52, -11.15, 0.);
            }
        }
    }
    #[test]
    fn hui_north_entrance_walks_both_ways_without_jumping() {
        let s = world();
        let rot = Vec2::from_angle(life::FIELD_ANGLE);
        let at = |x| life::FIELD + rot.rotate(pt(x, -33.));
        for mode in [PlayMode::Daily, PlayMode::Sightseeing, PlayMode::Invasion] {
            let mut g = Game {
                mode,
                p: at(-98.),
                ..Default::default()
            };
            for end in [at(-56.), at(-98.)] {
                let d = end - g.p;
                g.face = d.x.atan2(-d.y);
                for _ in 0..40 {
                    g.nearby_solids(&s);
                    advance(&mut g, 15, 4.2, false);
                }
                assert!(g.p.distance(end) < 0.16, "north walk stopped at {:?}", g.p);
                assert!(g.h.abs() < 0.1);
            }
        }
    }
    #[test]
    fn zhiyuan_outside_flight_reaches_food_and_returns_without_jumps() {
        let s = world();
        for mode in [PlayMode::Daily, PlayMode::Sightseeing, PlayMode::Invasion] {
            let start = pt(-348., -109.);
            let portico = pt(-348., -102.64);
            let turn = pt(-335.4, -102.64);
            let across = pt(-335.4, -99.92);
            let landing = pt(-344.45, -99.92);
            let door = pt(-344.45, -96.8);
            let side = pt(-337., -96.8);
            let aisle = pt(-337., -88.7);
            let counter = pt(-354., -88.7);
            let mut g = Game {
                mode,
                p: start,
                ..Default::default()
            };
            let walk = |g: &mut Game, target: Vec2| {
                let delta = target - g.p;
                g.face = delta.x.atan2(-delta.y);
                let n = (delta.length() * 60. / 4.2).round() as usize;
                for i in (0..n).step_by(15) {
                    g.nearby_solids(&s);
                    advance(g, (n - i).min(15), 4.2, false);
                }
                assert!(
                    g.p.distance(target) < 0.16,
                    "{target:?}, got {:?}, y={}",
                    g.p,
                    g.h
                );
            };
            walk(&mut g, portico);
            for stop in [turn, across] {
                walk(&mut g, stop);
                assert!((g.h - 2.565).abs() < 0.04, "{:?} {}", g.p, g.h);
            }
            for stop in [landing, door, side, aisle, counter] {
                walk(&mut g, stop);
                assert!((g.h - 5.13).abs() < 0.04, "{:?} {}", g.p, g.h);
            }
            assert!(matches!(g.nearby(), Some(life::Service::Food(_))));
            let below = Game {
                p: counter,
                mode,
                ..Default::default()
            };
            assert!(!matches!(below.nearby(), Some(life::Service::Food(_))));
            for stop in [aisle, side, door, landing, across, turn, portico, start] {
                walk(&mut g, stop);
            }
            assert!(g.h.abs() < 0.08);
            for x in [-353.3, -359.5, -365.7] {
                g.p = pt(x, -109.);
                walk(&mut g, pt(x, -101.));
                assert!((g.h - 0.28).abs() < 0.04, "porch at {x}: {}", g.h);
                walk(&mut g, pt(x, -96.));
                assert!(g.h.abs() < 0.08);
                walk(&mut g, pt(x, -109.));
            }
            // The west entrance should remain accessible at street level.
            g.p = pt(-395., -81.);
            walk(&mut g, pt(-380., -81.));
            assert!(g.h.abs() < 0.08);
            walk(&mut g, pt(-395., -81.));
        }
    }
    #[test]
    fn wenxi_keeps_the_campus_on_both_sides_of_the_cut_connected() {
        let s = world();
        let mut g = Game::default();
        for p in [pt(-450., 94.), pt(-451., 107.6), pt(-415., 101.)] {
            g.p = p;
            g.nearby_solids(&s);
            assert!(!fits(&g.motion.solids, p, 0., Stance::Stand, 0.), "{p:?}");
        }
        assert!(!clear(&s.walls, pt(-451., 100.), 0.4));
        for (a, b) in [
            (pt(-504., 87.), pt(-402., 87.)),
            (pt(-402., 87.), pt(-406., 111.)),
            (pt(-406., 111.), pt(-497., 111.)),
            (pt(-345., -184.), pt(-345., -170.)),
            (pt(-345., -170.), pt(-341., -170.)),
        ] {
            for i in 0..=120 {
                let p = a.lerp(b, i as f32 / 120.);
                assert!(clear(&s.walls, p, 0.43), "{p:?}");
            }
        }
    }
    #[test]
    fn stairways_reach_the_raised_doors_from_both_squares() {
        let s = world();
        for (side, x) in [
            (-1., -library::NORTH_STAIR_X),
            (-1., library::NORTH_STAIR_X),
            (1., -6.2),
            (1., 6.2),
        ] {
            for pace in [4.2, 7.7] {
                let mut g = Game {
                    p: library::CENTER + pt(0., side * library::ARRIVAL),
                    ..Default::default()
                };
                let walk = |g: &mut Game, frames: usize| {
                    for i in (0..frames).step_by(40) {
                        g.nearby_solids(&s);
                        advance(g, (frames - i).min(40), pace, false);
                    }
                };
                let walk_to = |g: &mut Game, target: Vec2| {
                    let delta = library::CENTER + target - g.p;
                    g.face = delta.x.atan2(-delta.y);
                    walk(g, (delta.length() * 60. / pace).round() as usize);
                    assert!(
                        g.p.distance(library::CENTER + target) < 0.2,
                        "{target:?} at {:?}",
                        g.p
                    );
                };
                let (lower, upper, doorway) = if side > 0. {
                    (
                        pt(x, library::NAME_END + 1.),
                        pt(x, library::APRON - 1.),
                        pt(0., 37.),
                    )
                } else {
                    (
                        pt(x, -library::ARRIVAL),
                        pt(x, library::NORTH_LANDING_Z),
                        pt(0., library::NORTH_LANDING_Z),
                    )
                };
                walk_to(&mut g, lower);
                walk_to(&mut g, upper);
                walk_to(&mut g, doorway);
                g.face = if side > 0. { 0. } else { PI };
                walk(&mut g, 440);
                assert!(
                    (g.h - library::DECK).abs() < 0.01 && g.library_hint().is_some(),
                    "{:?} {}",
                    g.p,
                    g.h
                );
                assert!(g.library_action());
                walk_to(&mut g, doorway);
                walk_to(&mut g, upper);
                walk_to(&mut g, lower);
                walk_to(&mut g, pt(0., side * library::ARRIVAL));
                assert_eq!(g.h, 0.);
                assert!((g.p - library::CENTER).y * side > library::STAIR_END);
            }
        }
    }
    #[test]
    fn south_library_exit_guidance_leads_from_the_hall_to_the_square() {
        let scene = world();
        follow_library_exit(&scene, pt(0., 23.), library::DECK, 0, 1000);
    }
    #[test]
    fn north_library_exit_guidance_uses_the_stairs_from_both_levels() {
        let scene = world();
        follow_library_exit(&scene, pt(0., 29.), library::DECK, 2, 4000);
        for side in [-1., 1.] {
            follow_library_exit(&scene, pt(side * 8., -49.), library::DECK, 2, 2800);
            follow_library_exit(&scene, pt(side * 42., -55.9), 2.7, 2, 1800);
            follow_library_exit(&scene, pt(side * 2., -56.), 0.9, 2, 1800);
            follow_library_exit(&scene, pt(side * 30., -49.), 0., 2, 2000);
        }
    }
    fn follow_library_exit(scene: &Scene, start: Vec2, h: f32, goal: usize, frames: usize) {
        let mut g = Game {
            p: library::CENTER + start,
            h,
            goal,
            ..Default::default()
        };
        g.library.open = true;
        g.library.step(1.);
        for _ in 0..frames {
            g.navigate(&scene.walls);
            let delta = g.path[1] - g.p;
            g.face = delta.x.atan2(-delta.y);
            g.nearby_solids(scene);
            advance(&mut g, 1, 4.2, false);
            let q = g.p - library::CENTER;
            if goal == 2 && h >= library::DECK * 0.5 && (-library::STAIR_END..-53.).contains(&q.y) {
                assert!((q.x.abs() - library::NORTH_STAIR_X).abs() < library::NORTH_STAIR_HALF);
                if start.x != 0. {
                    assert_eq!(q.x.signum(), start.x.signum());
                }
            }
            if g.p.distance(stop(goal)) < 0.5 {
                assert_eq!(g.h, 0.);
                return;
            }
        }
        panic!("from {start:?}, stalled at {:?} via {:?}", g.p, g.path);
    }
    #[test]
    fn north_library_short_steps_reach_the_inscription_but_not_the_hall() {
        let scene = world();
        for x in [-14., 0., 14.] {
            for pace in [4.2, 7.7] {
                let mut g = Game {
                    p: library::CENTER + pt(x, -library::ARRIVAL),
                    face: PI,
                    ..Default::default()
                };
                for _ in 0..11 {
                    g.nearby_solids(&scene);
                    advance(&mut g, 40, pace, false);
                }
                let q = g.p - library::CENTER;
                if x == 0. {
                    assert!((q.y + library::STAIR_END).abs() < 0.5, "{q:?}");
                    assert_eq!(g.h, 0.);
                } else {
                    assert!((-54. ..-52.).contains(&q.y), "{q:?}");
                    assert!((g.h - 0.9).abs() < 0.01);
                }
            }
        }
    }
    #[test]
    fn south_library_inscription_blocks_the_central_approach() {
        let s = world();
        for pace in [4.2, 7.7] {
            let mut g = Game {
                p: library::CENTER + pt(0., library::ARRIVAL),
                face: 0.,
                ..Default::default()
            };
            for _ in 0..11 {
                g.nearby_solids(&s);
                advance(&mut g, 40, pace, false);
            }
            let q = g.p - library::CENTER;
            assert!(
                q.x.abs() < 0.1 && (library::NAME_END..library::NAME_END + 0.5).contains(&q.y),
                "{q:?}"
            );
            assert!(g.h > 0. && g.h < library::DECK);
        }
    }
    #[test]
    fn sports_hall_steps_and_pool_bridges_are_continuous() {
        let scene = world();
        let walk = |g: &mut Game| {
            for _ in 0..8 {
                g.nearby_solids(&scene);
                advance(g, 36, 4.2, false);
            }
        };
        for x in [-175.5, -216., -134.] {
            let mut g = Game {
                p: pt(x, 421.),
                face: PI,
                ..Default::default()
            };
            walk(&mut g);
            assert!(
                (g.h - 6.63).abs() < 0.01 && g.p.y > 440.,
                "{:?} {}",
                g.p,
                g.h
            );
            g.face = 0.;
            walk(&mut g);
            assert!(g.h == 0. && g.p.y < 423., "{:?} {}", g.p, g.h);
        }
        for x in [-219., -131.] {
            let mut g = Game {
                p: pt(x, 557.),
                face: PI,
                h: 6.63,
                ..Default::default()
            };
            walk(&mut g);
            assert!(
                (g.h - 7.05).abs() < 0.01 && g.p.y > 576.,
                "{:?} {}",
                g.p,
                g.h
            );
            let road = pt(x, 564.);
            assert!(clear(&scene.walls, road, 2.2));
            assert!(
                !scene
                    .solids
                    .as_ref()
                    .unwrap()
                    .iter()
                    .any(|b| b.overlaps(road, 2.2, 0.1, 4.))
            );
        }
    }

    #[test]
    fn extended_pool_bridges_reach_the_north_deck() {
        let s = world();
        for x in [-219., -131.] {
            for z in 563..=601 {
                let p = pt(x, z as f32);
                assert!(
                    s.solids
                        .as_ref()
                        .unwrap()
                        .iter()
                        .any(|b| b.gap(p) < 0.025 && (6.7..7.16).contains(&b.top)),
                    "deck {p:?}"
                );
            }
        }
        assert!(!clear(&s.walls, pt(-167., 672.), 0.25));
        assert!(clear_segment(
            &s.walls,
            pt(-249., 692.),
            pt(-110., 692.),
            1.4
        ));
    }
    #[test]
    fn stadium_lanes_and_access_bays_stay_open() {
        let scene = world();
        let solids = scene.solids.as_ref().unwrap();
        for i in 0..128 {
            let t = i as f32 / 128. * TAU;
            let (p, angle) = sports::runner(t);
            let ahead = sports::runner(t + 0.001).0;
            assert!(dir(angle).dot((ahead - p).normalize()) > 0.99);
            assert!(fits(solids, p, angle, Stance::Stand, 0.));
        }
        for side in [-1., 1.] {
            for end in [-1., 1.] {
                for i in 0..=10 {
                    let t = 9.5_f32 * 0.071;
                    let r = 59. + i as f32;
                    let p = landmarks::track(pt(side * r * t.sin(), end * (42.195 + r * t.cos())));
                    assert!(
                        clear(&scene.walls, p, 1.6) && fits(solids, p, 0., Stance::Stand, 0.),
                        "blocked at {p:?}"
                    );
                }
            }
            let mut g = Game {
                p: landmarks::track(pt(52.04 * side, 68.)),
                face: landmarks::TRACK_ANGLE,
                ..Default::default()
            };
            g.nearby_solids(&scene);
            advance(&mut g, 78, 4.2, false);
            assert!(g.h >= 1.77, "{:?} {}", g.p, g.h);
            g.face += side * PI * 0.5;
            for _ in 0..4 {
                g.nearby_solids(&scene);
                advance(&mut g, 36, 4.2, false);
            }
            assert!(g.h > 6.5, "{:?} {}", g.p, g.h);
        }
    }

    #[test]
    fn boxue_east_courtyard_and_main_arch_are_open() {
        let scene = world();
        for (p, angle) in [(pt(95., -255.25), PI * 0.5), (pt(0., -256.), 0.)] {
            let mut g = Game {
                p,
                face: angle,
                ..Default::default()
            };
            for _ in 0..8 {
                g.nearby_solids(&scene);
                advance(&mut g, 78, 4.2, false);
            }
            assert!(g.p.distance(p) > 42. && g.h == 0., "{:?}", g.p);
        }
    }
    #[test]
    fn destinations_and_service_aisles_remain_walkable() {
        let s = world();
        let mut g = Game::default();
        for i in 0..zhiyuan::PLACES.len() {
            g.visit(i, true);
            g.nearby_solids(&s);
            assert!(
                fits(&g.motion.solids, g.p, g.face, Stance::Stand, 0.),
                "{} {:?}",
                i,
                g.p
            );
            if life::HALLS.contains(&i) || life::PARCELS.contains(&i) {
                for _ in 0..5 {
                    g.nearby_solids(&s);
                    advance(&mut g, 71, 4., false);
                }
                assert!(g.nearby().is_some(), "{} {:?}", i, g.p);
            }
        }
        for p in (0..7).map(stop).chain([START]) {
            g.p = p;
            g.nearby_solids(&s);
            assert!(fits(&g.motion.solids, p, 0., Stance::Stand, 0.), "{p:?}");
        }
    }
    #[test]
    fn held_jump_cannot_pass_through_walls_and_prone_turns_are_checked() {
        let mut g = Game {
            p: Vec2::ZERO,
            ..Default::default()
        };
        g.motion
            .solids
            .push(Solid::new(pt(0., -1.), 0., pt(6., 0.15), 0., 5.));
        advance(&mut g, 75, 7.7, true);
        assert!(g.p.y > -0.65 && g.h == 0.);
        g.change_stance(Stance::Crawl);
        assert_eq!(g.motion.stance, Stance::Stand);
        g.face = PI * 0.5;
        g.change_stance(Stance::Crawl);
        assert_eq!(g.motion.stance, Stance::Crawl);
        g.face = 0.;
        g.check_turn(PI * 0.5);
        assert_ne!(g.face, 0.);
    }
    #[test]
    fn swimming_area_is_open_on_foot_and_resets_return_to_standing() {
        let s = world();
        let mut g = Game {
            p: pt(113., -352.),
            ..Default::default()
        };
        g.nearby_solids(&s);
        advance(&mut g, 146, 4., false);
        assert!(g.motion.water > 0.85 && !g.motion.can_ride());
        g.change_stance(Stance::Squat);
        g.visit_zhiyuan();
        assert!(g.motion.can_ride());
        assert_eq!(g.motion.stance, Stance::Stand);
    }
    #[test]
    fn zhiyuan_front_steps_and_ramp_lead_to_the_same_landing() {
        let s = world();
        for i in [39, 40] {
            let e = residence::entry(i);
            let l = residence::lobby(i).unwrap();
            for lane in [0., 3.53] {
                let mut g = Game {
                    p: e.point(lane, 6.55),
                    face: e.yaw,
                    ..Default::default()
                };
                let walk = |g: &mut Game, to: Vec2| {
                    let steps = (g.p.distance(to) / 0.07).ceil() as usize;
                    let delta = (to - g.p) / steps as f32;
                    let mut jump = 0_f32;
                    for j in 0..steps {
                        if j % 30 == 0 {
                            g.nearby_solids(&s);
                        }
                        let old = g.h;
                        g.velocity = delta * 60.;
                        g.foot_step(1. / 60., false, false);
                        jump = jump.max((g.h - old).abs());
                    }
                    assert!(
                        g.p.distance(to) < 0.02,
                        "{i} {lane} stopped at {:?}, wanted {to:?}",
                        g.p
                    );
                    jump
                };
                g.h = surface_height(g.p, 1.);
                let rise = walk(&mut g, e.point(lane, 1.52));
                if lane == 0. {
                    assert!((rise - 0.125).abs() < 0.001);
                } else {
                    assert!(rise < 0.01);
                    walk(&mut g, e.point(0., 1.52));
                }
                assert!((g.h - 0.305).abs() < 0.001);
                walk(&mut g, l.point(0., 1.42));
                assert!((g.h - 0.44).abs() < 0.001);
                walk(&mut g, e.point(0., 6.55));
                assert!((g.h - 0.055).abs() < 0.001);
            }
        }
    }

    #[test]
    fn east_drive_follows_grade_and_crosses_all_three_bands() {
        let s = world();
        for car in [true, false] {
            let mut g = Game {
                p: pt(79.35, 102.),
                driving: car,
                bike: !car,
                face: PI,
                ..Default::default()
            };
            let mut bands = 0;
            let mut prev = false;
            let mut peak = 0_f32;
            for j in 0..1530 {
                if j % 45 == 0 {
                    g.nearby_solids(&s);
                }
                let from = g.p;
                g.velocity = Vec2::Y * 12.;
                g.vehicle_step(1. / 60.);
                g.suspension.step(from, g.p, g.face, 1. / 60., car, false);
                let riding = g.suspension.pulse > 0.;
                if riding && !prev {
                    bands += 1;
                }
                peak = peak.max(g.h);
                prev = riding;
            }
            assert!(g.p.y > 407. && g.h.abs() < 0.001, "stopped at {:?}", g.p);
            assert!(peak > 0.48);
            assert_eq!(bands, 3);
        }
    }

    #[test]
    fn zhiyuan_courtyards_are_reachable_beside_the_lobby() {
        let s = world();
        let boxes = s.solids.as_ref().unwrap();
        for i in [39, 40] {
            let e = residence::entry(i);
            let l = residence::lobby(i).unwrap();
            assert!(dir(e.yaw).x < -0.99 && dir(l.yaw).x < -0.99);
            assert!(l.center.x > residence::court_center(i).x);
            let path = [
                e.approach(),
                e.point(0., -7.4),
                e.point(6.1, -7.4),
                e.point(6.1, -17.6),
                residence::court_center(i),
            ];
            for leg in path.windows(2) {
                for step in 0..=64 {
                    let p = leg[0].lerp(leg[1], step as f32 / 64.);
                    assert!(
                        clear(&s.walls, p, 0.38)
                            && fits(boxes, p, e.yaw, Stance::Stand, surface_height(p, 1.)),
                        "{} {p:?}",
                        zhiyuan::PLACES[i].name
                    );
                }
            }
        }
    }
    #[test]
    fn residential_gates_are_clear_at_eye_level_and_on_foot() {
        let s = world();
        let boxes = s.solids.as_ref().unwrap();
        let mut bad = Vec::new();
        for i in buildings::dorm_ids() {
            let e = residence::entry(i);
            let p = zhiyuan::PLACES[i];
            let mut g = Game::default();
            g.visit(i, true);
            assert!(g.p.distance(e.approach()) < 0.001);
            assert!(dir(g.face).dot(dir(e.yaw)) > 0.999);
            let through = residence::lobby(i).is_some();
            if let Some(l) = residence::lobby(i) {
                // Follow the passage axis up to the landing. Stop short
                // of a closed door when it faces the street directly.
                let run = (l.center - e.center).dot(dir(e.yaw));
                let turn = if dir(e.yaw).dot(dir(l.yaw)) > 0.99 {
                    e.point(0., 2.5 - run)
                } else {
                    e.point(0., -run)
                };
                let target = l.point(0., 1.32);
                for (a, b) in [(e.approach(), turn), (turn, target)] {
                    for k in 0..=96 {
                        let q = a.lerp(b, k as f32 / 96.);
                        if !clear(&s.walls, q, 0.38)
                            || !fits(boxes, q, l.yaw, Stance::Stand, surface_height(q, 1.))
                        {
                            bad.push((
                                p.name,
                                q,
                                boxes.iter().find(|b| b.overlaps(q, 0.38, 0., 1.9)),
                            ));
                            break;
                        }
                    }
                }
            }
            let to = if through { -35 } else { 4 };
            for j in to..=44 {
                let q = e.point(e.lane(), j as f32 * 0.25);
                if !fits(boxes, q, e.yaw, Stance::Stand, surface_height(q, 1.))
                    || !clear(&s.walls, q, 0.38)
                {
                    bad.push((
                        p.name,
                        q,
                        boxes.iter().find(|b| b.overlaps(q, 0.38, 0., 1.9)),
                    ));
                    break;
                }
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
    #[test]
    fn dodge_has_one_fixed_distance_no_drift_and_stops_at_thin_walls() {
        for fps in [20., 30., 60., 144., 240.] {
            for side in [-1., 1.] {
                for wall in [false, true] {
                    let mut g = Game {
                        p: Vec2::ZERO,
                        ..Game::default()
                    };
                    g.motion.grounded = true;
                    if wall {
                        g.motion
                            .solids
                            .push(Solid::new(pt(side, 0.), 0., pt(0.04, 5.), 0., 2.));
                    }
                    g.start_dodge(side);
                    g.start_attack();
                    assert_eq!(g.attack_timer, 0.);
                    for _ in 0..fps as usize {
                        g.foot_step(1. / fps, false, false);
                    }
                    let dist = side * g.p.x;
                    if wall {
                        assert!((0.59..0.71).contains(&dist), "{fps} {dist}");
                    } else {
                        assert!((dist - 1.85).abs() < 0.002, "{fps} {dist}");
                    }
                    assert_eq!(g.velocity, Vec2::ZERO);
                }
            }
        }
    }

    #[test]
    fn a_turn_cannot_sweep_the_front_wheel_through_a_wall() {
        for car in [false, true] {
            let (half, radius, _) = Game::vehicle_shape(car);
            let wall = Solid::new(pt(radius + 0.09, -half), 0., pt(0.08, 3.), 0., 2.3);
            let mut g = Game {
                p: Vec2::ZERO,
                face: 0.65,
                driving: car,
                bike: !car,
                ..Game::default()
            };
            g.motion.solids.push(wall);
            g.limit_vehicle_turn(0.);
            assert!(g.face < 0.65);
            assert!(wall.gap(g.p + dir(g.face) * half) >= radius);
        }
    }

    #[test]
    fn kerb_crossings_respect_wheel_size_power_and_frame_rate() {
        for fps in [13., 20., 60., 91., 144.] {
            for (car, scooter, speed, thrust, crosses) in [
                (true, false, 12., 0., true),
                (false, false, 6., 0., true),
                (false, false, 1., 0., false),
                (false, false, 1., 4., true),
                (false, true, 9., 0., false),
            ] {
                for z in [242., 322.5] {
                    let mut g = Game {
                        p: pt(85.6, z),
                        face: PI * 0.5,
                        driving: car,
                        bike: !car,
                        scooter,
                        velocity: pt(speed, 0.),
                        ..Game::default()
                    };
                    g.h = vehicle_ground(g.p);
                    g.suspension.drive = Vec2::X * thrust;
                    for _ in 0..(fps * 3.6 / speed).ceil() as usize {
                        g.vehicle_step(1. / fps);
                    }
                    if z > 300. || crosses {
                        assert!(g.p.x > 88.3, "{car} {scooter} {fps} {speed} {z} {:?}", g.p);
                        if z < 300. {
                            let ratio = g.velocity.x / speed;
                            assert!((0.82..0.94).contains(&ratio), "{ratio}");
                        }
                    } else {
                        assert!(
                            g.p.x < 87.3 && g.velocity.x <= 0.,
                            "{car} {scooter} {speed} {fps} {:?} {:?}",
                            g.p,
                            g.velocity
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn powered_restart_at_a_kerb_and_axle_support_are_continuous() {
        let scene = world();
        for fps in [13., 60., 144.] {
            for first in [false, true] {
                let mut g = Game {
                    p: pt(86.78, 242.),
                    bike: true,
                    first_person: first,
                    face: PI * 0.5,
                    mode: PlayMode::Sightseeing,
                    ..Game::default()
                };
                g.h = vehicle_ground(g.p);
                g.nearby_solids(&scene);
                let dt = 1. / fps;
                for _ in 0..(fps * 2.) as usize {
                    if first {
                        g.steer_bike(Vec2::Y, street::Drive::Normal, false, true, dt);
                    } else {
                        g.ride(Vec2::X, street::Drive::Normal, false, true, dt);
                    }
                    let old = g.p;
                    g.vehicle_step(dt);
                    g.road_step(old, dt, &scene.walls);
                    if g.p.x > 88.3 {
                        break;
                    }
                }
                assert!(g.p.x > 88.3, "{fps} {first} {:?}", g.p);
            }
        }
        let mut s = street::Suspension::default();
        let mut previous = vehicle_ground(pt(86., 242.));
        let mut peak_pitch = 0f32;
        for i in 0..=260 {
            let p = pt(86. + i as f32 * 0.01, 242.);
            let h = vehicle_ground(p);
            s.follow_grade([p - Vec2::X * 0.01, p], Vec2::X, h, false, false, 0.01);
            let hub = h + s.road_lift;
            assert!(
                (hub - previous).abs() < 0.02 && hub >= previous - 0.001,
                "{i} {hub} {previous}"
            );
            peak_pitch = peak_pitch.max(s.road_pitch.unwrap());
            previous = hub;
        }
        assert!(peak_pitch > 0.10 && s.road_pitch.unwrap().abs() < 0.001);
    }

    #[test]
    fn stadium_fence_blocks_fast_riders_but_its_opening_is_passable() {
        let scene = world();
        for car in [true, false] {
            for gate in [true, false] {
                // The side gate opens directly onto the stands, so use the
                // north gate for an uninterrupted full-speed crossing.
                let (start, angle) = if gate {
                    (pt(0., -sports::field::END - 43.), landmarks::TRACK_ANGLE)
                } else {
                    (pt(43., 21.), landmarks::TRACK_ANGLE + PI * 0.5)
                };
                let mut g = Game {
                    p: landmarks::track(start),
                    face: angle,
                    driving: car,
                    bike: !car,
                    ..Game::default()
                };
                g.velocity = dir(g.face) * if car { 23. } else { 16.5 };
                g.nearby_solids(&scene);
                for _ in 0..10 {
                    g.vehicle_step(0.05);
                }
                let local = Vec2::from_angle(-landmarks::TRACK_ANGLE).rotate(g.p - STADIUM);
                if gate {
                    assert!(local.y < -sports::field::END - 49., "{local:?}");
                } else {
                    assert!(
                        local.x < sports::field::RAIL && g.velocity.dot(dir(g.face)) <= 0.,
                        "{local:?}"
                    );
                }
            }
        }
    }
    #[test]
    fn attacks_blend_at_both_ends_and_move_continuously_through_contact() {
        for weapon in [
            incident::Weapon::Fist,
            incident::Weapon::Stick,
            incident::Weapon::Stone,
        ] {
            let at = |attack| Pose {
                attack,
                weapon,
                ..Pose::default()
            };
            let hand = |k| at(k).arm(1., 0., 0.)[2];
            assert!(at(0.001).blend() < 0.01 && at(0.999).blend() < 0.01);
            if weapon == incident::Weapon::Fist {
                let hit = hand(weapon.impact());
                assert!(at(0.20).twist() < -0.3 && at(weapon.impact()).twist() > 0.5);
                assert!(hit.z < hand(0.18).z - 0.3 && hit.z < hand(0.68).z - 0.3);
            } else {
                assert!(hand(weapon.impact() - 0.02).distance(hand(weapon.impact() + 0.02)) > 0.06);
                assert!(at(0.24).twist() < -0.3 && at(0.61).twist() > 0.5);
            }
            for i in 1..=180 {
                let t = i as f32 / 180.;
                let prev = (i - 1) as f32 / 180.;
                assert!(hand(prev).distance(hand(t)) < 0.085, "{weapon:?} {t}");
                for side in [-1., 1.] {
                    let [a, b, c] = at(t).arm(side, 0., 0.);
                    assert!(
                        (a.distance(b) - 0.312).abs() < 0.001
                            && (b.distance(c) - 0.312).abs() < 0.001
                    );
                }
                let dir = Pose::stick_direction(t);
                assert!(
                    (dir.length() - 1.).abs() < 0.0001
                        && dir.distance(Pose::stick_direction(prev)) < 0.14
                );
            }
        }
    }
    #[test]
    fn firearm_pose_keeps_two_handed_arm_lengths_across_pitch() {
        for pitch in [-0.8f32, -0.4, 0.0, 0.3, 0.6] {
            let pose = Pose {
                firearm: true,
                aim_pitch: pitch,
                recoil: 0.3,
                ..Pose::default()
            };
            for side in [-1., 1.] {
                let [a, b, c] = pose.arm(side, 0., 0.);
                assert!(
                    (a.distance(b) - 0.312).abs() < 0.001,
                    "pitch {pitch} side {side}"
                );
                assert!(
                    (b.distance(c) - 0.312).abs() < 0.001,
                    "pitch {pitch} side {side}"
                );
            }
        }
    }
}
