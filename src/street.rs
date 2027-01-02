//! Gameplay placements, in local metres. These are estimates, not a site survey.
use super::*;
pub(crate) mod gang;
pub(crate) const RAID_RIDE_MULT: f32 = 1.55;
const RISE: f32 = 0.062;
const HALF: f32 = 0.265;
const ROAD: f32 = 0.022;
#[derive(Clone, Copy)]
pub struct Hump {
    pub p: Vec2,
    pub(crate) angle: f32,
    pub(crate) span: f32,
}
const fn hump(x: f32, z: f32, span: f32, angle: f32) -> Hump {
    Hump {
        p: Vec2::new(x, z),
        angle,
        span,
    }
}
const E: f32 = PI * 0.5;
// The first two are gameplay fixtures on the Z approach. The next three
// follow the visible yellow/black bands on the axial road (56889 B and D).
pub const HUMPS: [Hump; 74] = [
    hump(-395.086, 68., 7.1, -0.01075),
    hump(-395.946, -12., 7.1, -0.01075),
    hump(82., 110.8, 10.04, 0.),
    hump(82., 165.6, 10.04, 0.),
    hump(82., 397., 10.04, 0.),
    // Other approaches are simulated unless annotated below.
    hump(-417., 87., 10.4, E),
    hump(-270., 87., 10.4, E),
    hump(234., 78.55, 5.55, E),
    hump(-80., 68., 11.4, 0.),
    // Library east approach. Fainter candidate in 56889 B (2326,3811).
    // Keep the model lane centre and span, adjust only along the street.
    hump(84., 63., 11.4, 0.),
    hump(-86., 397., 10., 0.),
    hump(-255., 435., 10.4, 0.),
    hump(-250., -43., 10., 0.),
    hump(-250., 26., 10., 0.),
    hump(254., 127., campus::LAB_DRIVE - 0.6, 0.),
    hump(254., 379., 10.4, 0.),
    hump(251.5, 570., 10.4, -0.01582),
    hump(
        -7. - campus::SOUTH_OFFSET,
        681.,
        campus::SOUTH_LANE - 0.6,
        0.,
    ),
    hump(
        -7. + campus::SOUTH_OFFSET,
        681.,
        campus::SOUTH_LANE - 0.6,
        0.,
    ),
    // The simulated gate hump spans the motor lanes after the median
    // ends, leaving the narrow cycle lane outside the inbound rail clear.
    hump(428.871, -400.988, 15.2, 0.71718),
    hump(278., -238.14, campus::LINK_WIDTH - 0.6, 0.762),
    // Inferred approaches, grouped by route. Keep the three image anchors
    // above separate from these estimates in the survey and map.
    // Zhiyuan dormitory exits, the north link and the Huiyuan bend.
    hump(-395.28, 50., 7.1, -0.01075),
    hump(-396.473, -61., 7.1, -0.01075),
    hump(-391., -144.2, 7.1, 0.17367),
    hump(-327., -110., 7.1, E),
    hump(-420.5, 171., 7.1, 0.35399),
    hump(-451.25, 283.5, 7.1, 0.15102),
    hump(-443.4, 357.2, 7.1, -0.25615),
    // Ligong Avenue, both sides of the library and the teaching precinct.
    hump(-376., 87., 10.4, E),
    hump(-230., 87., 10.4, E),
    hump(-101., 87., 10.4, E),
    hump(104., 87., 10.4, E),
    hump(282., 87., 10.4, E),
    hump(-80., -192., 11.4, 0.),
    hump(84., -192., 11.4, 0.),
    hump(-80., -15., 11.4, 0.),
    hump(84., -55., 11.4, 0.),
    hump(-208., -217., campus::BOXUE_DRIVE - 0.6, E),
    hump(-99., -217., campus::BOXUE_DRIVE - 0.6, E),
    hump(103., -216.553, campus::BOXUE_DRIVE - 0.6, E + 0.02353),
    hump(216., -213.894, campus::BOXUE_DRIVE - 0.6, E + 0.02353),
    // West loop, library service road and west side of the central lawn.
    hump(-250., -177., 10., 0.),
    hump(-250., -94., 10., 0.),
    hump(-250., 66., 10., 0.),
    hump(-214., -32., 7.8, E),
    hump(-255., 158., 10.4, 0.),
    hump(-255., 260., 10.4, 0.),
    hump(-255., 393., 10.4, 0.),
    hump(-86., 110., 10., 0.),
    hump(-86., 188., 10., 0.),
    hump(-86., 310., 10., 0.),
    // North gate approach, Yueyuan and Zhuoyuan.
    hump(331.7, -294.4, 18.4, 0.762),
    hump(254., -161., 10.4, 0.),
    hump(254., -48., 10.4, 0.),
    hump(254., 45., 10.4, 0.),
    hump(254., 214., campus::LAB_DRIVE - 0.6, 0.),
    hump(254., 324., 10.4, 0.),
    hump(253.5, 443.6, 10.4, -0.01582),
    hump(250.25, 649., 10.4, -0.01582),
    hump(224., 412., 8.4, E),
    hump(285., 412.323, 8.4, E + 0.01042),
    // Sports venues and the two separate carriageways at the south gate.
    hump(-363.1, 414.3, 9.4, E - 0.02702),
    hump(-126., 412.237, 9.4, E - 0.00592),
    hump(-255., 545., 10.4, 0.),
    hump(-146., 566., 8.4, E),
    hump(
        -7. - campus::SOUTH_OFFSET,
        583.,
        campus::SOUTH_LANE - 0.6,
        0.,
    ),
    hump(
        -7. + campus::SOUTH_OFFSET,
        583.,
        campus::SOUTH_LANE - 0.6,
        0.,
    ),
    // Dachuang Road. Approximate stations from wut-jianhu 17b951b,
    // modes.ridges 22–27, projected onto our two 8.4 m carriageway
    // segments. Retain the 3.2 m sequence, not a single broad ramp.
    // © OpenStreetMap contributors, ODbL 1.0. See docs/SURVEY.md.
    hump(378.312, -154.729, 7.9, -0.054002),
    hump(379.444, -133.786, 7.9, -0.054002),
    hump(379.616, -130.591, 7.9, -0.054002),
    hump(379.789, -127.395, 7.9, -0.054002),
    hump(381.323, -80.764, 7.9, -0.013333),
    hump(381.560, -62.965, 7.9, -0.013333),
    // Keep the previous band IDs stable when splitting the approach.
    hump(234., 95.45, 5.55, E),
];
// A raised cosine has a continuous slope at both joins.
fn profile(d: f32) -> f32 {
    if d.abs() >= HALF {
        0.
    } else {
        RISE * (0.5 + 0.5 * (PI * d / HALF).cos())
    }
}
impl Hump {
    pub fn height(self, p: Vec2) -> f32 {
        let d = p - self.p;
        if d.length_squared() > self.span * self.span * 0.25 + 0.1 {
            return 0.;
        }
        let n = dir(self.angle);
        if d.perp_dot(n).abs() > self.span * 0.5 {
            return 0.;
        }
        profile(d.dot(n))
    }
    // Minimum hub height for a circular tyre to clear the profile, relative
    // to its resting height. A large wheel starts to climb before its axle
    // is directly above the leading edge. Keep the finite span at the ends.
    fn support(self, p: Vec2, radius: f32, axis: Vec2) -> f32 {
        let d = p - self.p;
        if d.length_squared() > self.span * self.span * 0.25 + 0.5 {
            return 0.;
        }
        let n = dir(self.angle);
        let x = d.dot(n);
        let lateral = d.dot(n.perp());
        let cross = axis.dot(n);
        if x.abs() >= HALF + radius * cross.abs() || lateral.abs() > self.span * 0.5 {
            return 0.;
        }
        // Roll in the wheel's own plane. Along a band the tyre cannot
        // reach sideways to pick up the crest or roll past its end.
        let mut y = profile(x);
        if cross.abs() < 0.001 {
            return y;
        }
        for i in 0..=10 {
            let s = (HALF * i as f32 / 10.).copysign(x);
            let gap = (s - x) / cross;
            if gap.abs() < radius && (lateral + gap * axis.dot(n.perp())).abs() <= self.span * 0.5 {
                y = y.max(profile(s) + (radius * radius - gap * gap).sqrt() - radius);
            }
        }
        y
    }
    fn draw(self, s: &mut Scene) {
        s.yaw = self.angle;
        s.origin = xyz(self.p, ROAD + 0.003 + campus::grade(self.p));
        let segments = (self.span / 0.48).round() as i32;
        let size = self.span / segments as f32;
        for i in 0..segments {
            let x = (i as f32 + 0.5) * size - self.span * 0.5;
            let w = size * 0.493;
            let color = if i % 2 == 0 { 0xe7a525 } else { 0x25292b };
            for j in 0..10 {
                let a = HALF * (j as f32 * 0.2 - 1.);
                let b = a + HALF * 0.2;
                let l = vec3(x - w, profile(a), a);
                let r = vec3(x - w, profile(b), b);
                let t = Vec3::X * (2. * w);
                s.face(
                    [l, l + t, r + t, r],
                    shade(color, 0.89 + (a * 8.).sin() * 0.09),
                );
                if i == 0 || i == segments - 1 {
                    let u = if i == 0 { Vec3::ZERO } else { t };
                    s.face(
                        [l + u, r + u, r + u - Vec3::Y * r.y, l + u - Vec3::Y * l.y],
                        c(0x25292b),
                    );
                }
            }
            for k in [-1., 1.] {
                s.floor(x + k * 0.14, 0., 0.038, 0.045, RISE + 0.002, 0x77756b);
                s.floor(
                    x,
                    0.098 * k,
                    0.138,
                    0.019,
                    profile(0.098) + 0.004,
                    if i % 2 == 0 { 0xffdd7c } else { 0x9c9991 },
                );
            }
        }
        // Dark tapered end pieces leave the gutter open. The aerial markings
        // are narrow alternating blocks, without extra transverse strips.
        for k in [-1., 1.] {
            let x = k * (self.span * 0.5 - 0.069);
            s.floor(x, 0., 0.135, 0.093, RISE + 0.003, 0x25292b);
            for z in [-0.106, 0.106] {
                s.floor(x, z, 0.07, 0.037, profile(z) + 0.005, 0xd0cec0);
            }
        }
        s.yaw = 0.;
        s.origin = Vec3::ZERO;
    }
}
pub fn ground(p: Vec2) -> f32 {
    HUMPS.iter().map(|h| h.height(p)).fold(0., f32::max)
}

// Predict a crossing from actual travel so looking to the side doesn't
// trigger warnings for a parallel lane or a gap at the kerb.
pub fn approaching(p: Vec2, velocity: Vec2) -> bool {
    if velocity.length_squared() < 16. {
        return false;
    }
    HUMPS.iter().any(|h| {
        let n = dir(h.angle);
        let approach = velocity.dot(n);
        if approach.abs() < 0.5 {
            return false;
        }
        let d = p - h.p;
        let t = -d.dot(n) / approach;
        (0. ..=1.65).contains(&t) && (d + velocity * t).perp_dot(n).abs() <= h.span * 0.5
    })
}

#[derive(Clone, Copy, Default)]
struct Spring {
    y: f32,
    v: f32,
    contact: f32,
}
impl Spring {
    fn update(&mut self, floor: f32, dt: f32, car: bool) -> f32 {
        let rise = floor - self.contact;
        self.contact = floor;
        let omega = if car { 17. } else { 24. };
        // Sprung contact with limited tyre compression. Let a crest unload
        // the wheel instead of following the descending slope instantly.
        let accel = omega * omega * (floor - self.y) - 1.22 * omega * self.v;
        self.v += accel * dt;
        if rise > 0. {
            self.v += (rise / dt - self.v).max(0.) * (1. - (-100. * dt).exp());
        }
        self.v = self.v.clamp(-1.45, if car { 1.1 } else { 1.86 });
        self.y += self.v * dt;
        if self.y < floor - 0.009 {
            self.y = floor - 0.009;
            self.v = self.v.max(0.);
        }
        if self.y <= 0. {
            self.y = 0.;
            self.v = (-self.v * 0.18).max(0.);
        }
        if self.y < 0.0001 && self.v.abs() < 0.01 && floor == 0. {
            self.y = 0.;
            self.v = 0.;
        }
        rise.max(0.)
    }
}
// Separate the sprung frame from the wheel hubs. Positive travel shortens
// the fork or rear shock, negative travel extends it on the far side.
#[derive(Default)]
struct Strut {
    height: f32,
    rate: f32,
    travel: f32,
}
impl Strut {
    fn step(&mut self, hub: f32, front: bool, brake: f32, dt: f32) {
        let omega = if front { 42. } else { 48. };
        let preload = brake * if front { 0.018 } else { -0.006 };
        self.rate +=
            (omega * omega * (hub - preload - self.height) - 1.32 * omega * self.rate) * dt;
        self.height += self.rate * dt;
        let limit = if front { 0.045 } else { 0.036 };
        self.travel = (hub - self.height).clamp(-0.019, limit);
        self.height = hub - self.travel;
        if self.travel >= limit {
            self.rate = self.rate.max(0.);
        } else if self.travel <= -0.019 {
            self.rate = self.rate.min(0.);
        }
    }
}

pub(crate) fn tyre_radius(car: bool, scooter: bool) -> f32 {
    if car {
        0.355
    } else if scooter {
        0.165
    } else {
        ebike::RADIUS
    }
}

// Absolute heights are independent of the instantaneous collision height
// at the vehicle centre. A receding kerb cannot pull a tyre down with it.
#[derive(Default)]
struct GradeWheel {
    hub: f32,
    vertical: f32,
    frame: Strut,
}
impl GradeWheel {
    fn step(&mut self, floor: f32, front: bool, dt: f32) {
        self.hub += (self.vertical - 4.905 * dt) * dt;
        self.vertical -= 9.81 * dt;
        if self.hub <= floor {
            self.hub = floor;
            self.vertical = 0.;
        }
        self.frame.step(self.hub, front, 0., dt);
    }
}

struct GradeRide {
    p: Vec2,
    axis: Vec2,
    wheels: [GradeWheel; 4],
    rider: f32,
    speed: f32,
    nod: f32,
    rate: f32,
}

#[derive(Default)]
pub struct Suspension {
    grade: Option<GradeRide>,
    pub(crate) road_roll: Option<f32>,
    pub(crate) seat_lift: f32,
    pub(crate) head_pitch: f32,
    // Camera-only seat travel (metres) and nod (radians), separate from wheel
    // contacts so increasing the kick never changes speed loss or lap times.
    pub(crate) bump: Vec2,
    bump_rate: Vec2,
    wheels: [Spring; 4],
    struts: [Strut; 2],
    bar_angle: f32,
    bar_rate: f32,
    last_face: Option<f32>,
    pub lift: f32,
    pub pitch: f32,
    pub roll: f32,
    pub pulse: f32,
    pub spin: f32,
    pub throttle: f32,
    // Drive acceleration at the tyre, excluding coast and braking.
    pub(crate) drive: Vec2,
    pub(crate) road_lift: f32,
    pub(crate) road_pitch: Option<f32>,
    pub lever: f32,
    pub brake: f32,
    pub lean: f32,
    pub steer: f32,
    /// Cosmetic steering rack for the car. Independent of handlebar physics.
    pub(crate) cabin_steer: f32,
    pub rider_lift: f32,
    pub rider_pitch: f32,
    lift_rate: f32,
    pitch_rate: f32,
    compression: f32,
    steering_input: f32,
    pub thumps: [f32; 2],
}
impl Suspension {
    // Follow the circular contact patch over a sharp lip. On flat ground
    // and slopes the axle samples suffice. Refine only discontinuities.
    pub(crate) fn follow_grade(
        &mut self,
        path: [Vec2; 2],
        axis: Vec2,
        h: f32,
        car: bool,
        scooter: bool,
        dt: f32,
    ) {
        let [from, p] = path;
        let track = if car { 0.934 } else { 0. };
        let n = if car { 4 } else { 2 };
        let radius = tyre_radius(car, scooter);
        let half = if car { 1.258 } else { 0.59 };
        let hub = |p: Vec2, axis: Vec2, i: usize| {
            let q = p
                + axis * if i.is_multiple_of(2) { half } else { -half }
                + axis.perp() * if i < 2 { -track } else { track };
            let base = traversal::vehicle_ground(q);
            let mut level = base;
            for side in [-1., 1.] {
                let along = axis * side;
                let high = traversal::vehicle_ground(q + along * radius);
                let rise = high - base;
                if !(0.045..=0.19).contains(&rise) || rise >= radius {
                    continue;
                }
                let mut lo = 0.;
                let mut hi = radius;
                for _ in 0..6 {
                    let mid = (lo + hi) * 0.5;
                    if traversal::vehicle_ground(q + along * mid) > base + rise * 0.5 {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                level = level.max(high + (radius * radius - hi * hi).sqrt() - radius);
            }
            level
        };
        let distance = from.distance(p);
        let teleport = distance > 4. || dt > 0.25;
        if teleport
            || self
                .grade
                .as_ref()
                .is_some_and(|r| r.p.distance_squared(from) > 0.01)
        {
            self.grade = None;
        }
        let ride = self.grade.get_or_insert_with(|| {
            let origin = if teleport { p } else { from };
            let mut wheels: [GradeWheel; 4] = Default::default();
            let mut rider = 0.;
            for (i, w) in wheels.iter_mut().enumerate().take(n) {
                w.hub = hub(origin, axis, i);
                w.frame.height = w.hub;
                rider += w.hub / n as f32;
            }
            GradeRide {
                p: origin,
                axis,
                wheels,
                rider,
                speed: 0.,
                nod: 0.,
                rate: 0.,
            }
        });
        // Sample the swept tyre arcs, including yaw, at most 6 cm apart.
        // The struts and the rider are integrated independently of render FPS.
        let dt = if teleport { 0. } else { dt.max(0.) };
        let sweep = ride.p.distance(p) + ride.axis.distance(axis) * (half + track);
        let count = (dt * 180.).max(sweep / 0.06).ceil().clamp(1., 80.) as usize;
        let step = dt / count as f32;
        let mut center = 0.;
        for k in 1..=count {
            let t = k as f32 / count as f32;
            let at = ride.p.lerp(p, t);
            let heading = ride.axis.lerp(axis, t).try_normalize().unwrap_or(axis);
            for (i, w) in ride.wheels.iter_mut().enumerate().take(n) {
                w.step(hub(at, heading, i), i.is_multiple_of(2), step);
            }
            let [a, b, c, d] = ride.wheels.each_ref().map(|w| w.frame.height);
            let front = if car { (a + c) * 0.5 } else { a };
            let rear = if car { (b + d) * 0.5 } else { b };
            center = (front + rear) * 0.5;
            let incline = ((front - rear) / (2. * half)).atan();
            self.road_pitch = Some(incline);
            if car {
                self.road_roll = Some(((c + d - a - b) / (4. * track)).atan());
            }
            // Let bent arms and legs isolate the head from the fork. Keep
            // the torso within reach of the saddle even on a hard landing.
            let seat = 0.39 * front + 0.61 * rear;
            ride.speed += (28. * 28. * (seat - ride.rider) - 46. * ride.speed) * step;
            ride.rider += ride.speed * step;
            ride.rider = ride.rider.clamp(center - 0.026, center + 0.045);
            ride.rate += (30. * 30. * (0.26 * incline - ride.nod) - 49. * ride.rate) * step;
            ride.nod += ride.rate * step;
        }
        ride.p = p;
        ride.axis = axis;
        self.road_lift = center - h;
        self.seat_lift = ride.rider - center;
        self.head_pitch = ride.nod;
    }

    pub fn travel(&self, front: bool) -> f32 {
        let i = usize::from(!front);
        let grade = self.grade.as_ref().map_or(0., |r| r.wheels[i].frame.travel);
        (self.struts[i].travel + grade).clamp(-0.019, if front { 0.045 } else { 0.036 })
    }

    pub fn bars(&self) -> f32 {
        self.steer + self.bar_angle
    }

    pub fn center_steering(&mut self) {
        self.steering_input = 0.;
        self.cabin_steer = 0.;
    }

    pub fn rider_input(&mut self, throttle: f32, brake: bool, speed: f32, dt: f32) {
        self.throttle += (throttle - self.throttle) * (1. - (-12. * dt).exp());
        let squeeze = if brake { 1. } else { 0. };
        self.lever += (squeeze - self.lever) * (1. - (-26. * dt).exp());
        let dive = if brake { (speed / 6.).min(1.) } else { 0. };
        self.brake += (dive - self.brake) * (1. - (-11. * dt).exp());
    }

    pub fn bank(&mut self, turn: f32, speed: f32, dt: f32) {
        let yaw_rate = turn / dt.max(0.001);
        let lean = (yaw_rate * speed / 9.81).atan().clamp(-0.88, 0.88) * 0.22;
        let steer = (1.18 * yaw_rate / speed.max(2.)).atan().clamp(-0.38, 0.38);
        self.lean += (lean - self.lean) * (1. - (-7.5 * dt).exp());
        self.steer += (steer - self.steer) * (1. - (-13. * dt).exp());
    }

    fn rider_step(&mut self, dt: f32, speed: f32, scooter: bool) {
        let [front, rear] = if scooter {
            [self.wheels[0].y, self.wheels[1].y]
        } else {
            // Deflection at the bars is visual only. A glancing hit must
            // never rotate the player's heading or take away control.
            self.bar_rate -= (1156. * self.bar_angle + 29. * self.bar_rate) * dt;
            self.bar_angle += self.bar_rate * dt;
            // Part of the spring compression is felt through the grips
            // and seat before the chassis has finished rising.
            self.struts.each_ref().map(|s| s.height + 0.68 * s.travel)
        };
        // Integrate at tyre contact resolution. The saddle carries more weight
        // than the grips. Head pitch is damped separately to keep the horizon readable.
        let seat = 0.39 * front + 0.61 * rear;
        let (frequency, damping, nod, neck) = if scooter {
            (34., 36., 0.14 + 0.29 * (speed / 11.).min(1.), 49.)
        } else {
            // At a crawl the rider follows the saddle. After a hard hit
            // the rider unloads, then settles back down through bent arms.
            let load = self.compression;
            self.compression *= (-1.85 * dt).exp();
            (28., 46. - 37. * load, 0.12 + 0.295 * load, 56. - 38. * load)
        };
        self.lift_rate +=
            (frequency * frequency * (seat - self.rider_lift) - damping * self.lift_rate) * dt;
        self.rider_lift += self.lift_rate * dt;
        let target = (front - rear) * nod;
        self.pitch_rate += (40. * 40. * (target - self.rider_pitch) - neck * self.pitch_rate) * dt;
        self.rider_pitch += self.pitch_rate * dt;
    }

    // Distribute the impulse along the rising tyre contact patch. Integrating
    // height, rather than applying a kick per frame, also handles partial hits.
    fn ebike_impact(&mut self, front: bool, rise: f32, across: f32, side: f32) -> f32 {
        let load = traversal::ease((across - 1.) / 11.5);
        self.compression = self.compression.max(load);
        let kick = load * rise / RISE;
        if front {
            self.bar_rate += 4.2 * side * kick;
        }
        self.lift_rate += kick * if front { 0.68 } else { 1.32 };
        self.pitch_rate += kick * if front { 1.77 } else { -1.22 };
        (0.055 * across + 0.39 * load).min(1.)
    }
    pub fn step(
        &mut self,
        from: Vec2,
        to: Vec2,
        angle: f32,
        dt: f32,
        car: bool,
        scooter: bool,
    ) -> f32 {
        if dt <= 0. {
            return 1.;
        }
        let axis = dir(angle);
        let ebike = !car && !scooter;
        let prev = self.last_face.replace(angle).unwrap_or(angle);
        let turn = if ebike {
            (angle - prev).sin().atan2((angle - prev).cos())
        } else {
            0.
        };
        let radius = tyre_radius(car, scooter);
        let track = if car { 0.934 } else { 0. };
        let base = if car { 1.258 } else { 0.59 };
        let n = if car { 4 } else { 2 };
        let velocity = (to - from) / dt;
        // Cull once for the full swept wheelbase before substepping the tyres.
        let reach = base + track + HALF + radius + 0.5 * from.distance(to);
        let mid = (from + to) * 0.5;
        let nearby: Vec<_> = HUMPS
            .iter()
            .filter(|h| h.p.distance_squared(mid) <= (0.5 * h.span + reach).powi(2))
            .map(|h| (h, dir(h.angle)))
            .collect();
        let count = (dt * 240.)
            .ceil()
            .max((to.distance(from) / 0.065).ceil())
            .max(1.) as i32;
        let mut loss = 0.;
        let speed = velocity.length();
        let step = dt / count as f32;
        self.pulse = (self.pulse - dt).max(0.);
        for j in 1..=count {
            let t = j as f32 / count as f32;
            let p = from.lerp(to, t);
            let heading = dir(angle - (1. - t) * turn);
            for i in 0..n {
                let offset = heading * if i % 2 == 0 { base } else { -base }
                    + heading.perp() * if i < 2 { -track } else { track };
                let hub_velocity = velocity + offset.perp() * (turn / dt);
                let rolling = if ebike && i == 0 {
                    dir(angle - (1. - t) * turn + self.steer)
                } else {
                    heading
                };
                let mut surface = 0.;
                let mut across = 0.;
                let mut side = 0.;
                for &(h, normal) in &nearby {
                    let height = h.support(p + offset, radius, rolling);
                    if height > surface {
                        surface = height;
                        let normal_speed = hub_velocity.dot(normal);
                        across = normal_speed.abs();
                        side = -normal_speed.signum() * normal.dot(rolling.perp());
                    }
                }
                let rise = self.wheels[i].update(surface, step, car);
                if rise > 0. && across > 0.25 {
                    // Integrate actual tyre climb, not frames in contact. The
                    // rear axle kicks the seat harder and reverses the nod.
                    let load = ((across - 0.25) / 13.).min(1.);
                    let share = if car { 0.5 } else { 0.64 };
                    let axle = if i % 2 == 0 {
                        pt(26., 19.)
                    } else {
                        pt(33., -16.)
                    };
                    self.bump_rate += axle * (rise * share * load);
                }
                if ebike {
                    self.struts[i].step(self.wheels[i].y, i == 0, self.brake, step);
                }
                loss += rise * (if ebike { across.min(speed) } else { speed }).min(21.);
                if !car && rise > 0. && across > 0.25 {
                    let sound = if scooter {
                        (rise / step / 3.2).min(1.)
                    } else {
                        self.ebike_impact(i == 0, rise, across, side)
                    };
                    if surface >= 0.018 && surface - rise < 0.018 {
                        self.thumps[i] = sound;
                    }
                }
                if surface > 0.003 {
                    self.pulse = 0.62;
                }
            }
            // Short, damped rebound. Run on the same swept substeps even
            // after leaving the strip, including a high-speed single-frame pass.
            self.bump_rate -= (self.bump * 784. + self.bump_rate * 22.) * step;
            self.bump =
                (self.bump + self.bump_rate * step).clamp(pt(-0.036, -0.034), pt(0.065, 0.034));
            if !car {
                self.rider_step(step, speed, scooter);
            }
        }
        let [a, b, c, d] = if ebike {
            [self.struts[0].height, self.struts[1].height, 0., 0.]
        } else {
            self.wheels.map(|v| v.y)
        };
        self.lift = (a + b + c + d) / n as f32;
        self.pitch = ((a + c - b - d) / (base * n as f32)).atan();
        self.roll = if car {
            ((c + d - a - b) / (track * 4.)).atan()
        } else {
            0.
        };
        self.spin = (self.spin + (to - from).dot(axis) / radius) % (50. * TAU);
        (-loss / n as f32 * if car { 0.064 } else { 0.14 }).exp()
    }
    pub fn pose(&self, s: &mut Scene, mark: Mark, p: Vec2, angle: f32) {
        let yaw = Quat::from_rotation_y(-angle);
        let rot = yaw
            * Quat::from_rotation_x(self.pitch)
            * Quat::from_rotation_z(self.roll - self.lean)
            * yaw.conjugate();
        pose(s, mark, xyz(p, 0.), rot, Vec3::Y * self.lift);
    }
}
// Transform only vertices belonging to the actor just submitted.
pub type Mark = (usize, usize);
pub fn mark(s: &Scene) -> Mark {
    (
        s.parts.len().saturating_sub(1),
        s.parts.last().map_or(0, |m| m.vertices.len()),
    )
}
pub fn pose(s: &mut Scene, mark: Mark, center: Vec3, rot: Quat, offset: Vec3) {
    for (i, m) in s.parts[mark.0..].iter_mut().enumerate() {
        let start = if i == 0 { mark.1 } else { 0 };
        for v in &mut m.vertices[start..] {
            v.position = center + rot * (v.position - center) + offset;
            v.normal = (rot * v.normal.truncate()).extend(v.normal.w);
        }
    }
}
// Fictional guard posts for gameplay. Positive local Z is the open doorway.
pub const POSTS: [Vec2; 8] = [
    Vec2::new(-405., 73.),
    Vec2::new(-34., -84.),
    Vec2::new(18., 79.),
    Vec2::new(-267., 405.),
    Vec2::new(30., 710.),
    // Game post beside the crossing: the approach clears the rail end.
    Vec2::new(370., -379.),
    Vec2::new(239., 112.),
    Vec2::new(92., 337.),
];
pub fn door(i: usize) -> Vec2 {
    POSTS[i] + pt(0., 2.1)
}
pub fn build(s: &mut Scene) {
    for h in HUMPS {
        h.draw(s);
    }
    for p in POSTS {
        s.origin = xyz(p, 0.);
        s.wall(p.x, p.y, 3.18, 2.66);
        s.floor(0., 1.14, 4.62, 5.8, 0.025, 0xbdbcb5);
        s.cube(0., 0.055, 1.64, 1.48, 0.11, 0.52, 0x9d9c94);
        s.cube(0., 0.08, 0., 3.45, 0.16, 2.92, 0x8a9193);
        s.cube(0., 2.88, 0., 3.8, 0.22, 3.38, 0x364b58);
        s.cube(0., 2.69, 0., 3.51, 0.32, 3.04, 0x284a65);
        s.cube(0., 1.27, -1.25, 3.1, 2.54, 0.13, 0x66767b);
        for a in [-1., 1.] {
            s.cube(a * 1.54, 0.6, 0., 0.14, 1.2, 2.52, 0x697a83);
            s.cube(a * 1.54, 1.82, 0., 0.12, 1.36, 2.5, 0x45748a);
            s.cube(a * 1.04, 0.56, 1.21, 0.97, 1.12, 0.14, 0x536774);
            s.cube(a * 1.04, 1.82, 1.21, 0.99, 1.39, 0.11, 0x45748a);
            s.cube(a * 1.04, 1.06, 1.26, 1.07, 0.08, 0.22, 0xe7e7db);
            for x in [0.54, 1.52] {
                s.cube(a * x, 1.29, 1.25, 0.088, 2.56, 0.12, 0xc2c6c2);
            }
        }
        s.cube(0., 3.13, 0., 0.88, 0.19, 0.34, 0x324452);
        s.cube(-0.21, 3.23, 0., 0.36, 0.13, 0.28, 0x407abb);
        s.cube(0.21, 3.23, 0., 0.36, 0.13, 0.28, 0xab392c);
        s.origin = Vec3::ZERO;
    }
    gang::build(s);
}

fn bench(s: &mut Scene) {
    for leg in [-0.91, 0.91] {
        s.cube(0., 0.24, leg, 0.63, 0.48, 0.11, 0x403f3d);
    }
    for j in 0..5 {
        s.cube(
            (j as f32 - 2.) * 0.122,
            0.47,
            0.,
            0.104,
            0.06,
            2.4,
            0x795443,
        );
        s.cube(
            0.34,
            0.68 + j as f32 * 0.094,
            0.,
            0.066,
            0.079,
            2.4,
            0x795443,
        );
    }
}

pub fn signs(font: &Font) -> (Mesh, RenderTarget) {
    let (base, rt) = sign(font, "校   园   保   安", 1.56, 2.69, 2.87, 0.29);
    let mut mesh = Mesh {
        texture: base.texture.clone(),
        vertices: vec![],
        indices: vec![],
    };
    for p in POSTS {
        let i = mesh.vertices.len() as u16;
        for v in &base.vertices {
            let mut q = *v;
            q.position += xyz(p, 0.);
            mesh.vertices.push(q);
        }
        mesh.indices.extend(base.indices.iter().map(|j| i + *j));
    }
    (mesh, rt)
}

#[derive(Clone, Copy)]
enum Kind {
    Bench,
    Barricade,
    Cone,
}
struct Prop {
    p: Vec2,
    yaw: f32,
    kind: Kind,
    broken: bool,
}
impl Prop {
    fn gap(&self, p: Vec2) -> f32 {
        let along = dir(self.yaw);
        let r = p - self.p;
        let bounds = match self.kind {
            Kind::Cone => pt(0.18, 0.18),
            Kind::Bench => pt(1.2, 0.36),
            Kind::Barricade => pt(0.22, 0.99),
        };
        let outside = pt(r.dot(along), r.dot(along.perp())).abs() - bounds;
        outside.max(Vec2::ZERO).length() + outside.max_element().min(0.)
    }
}
struct Shard {
    p: Vec3,
    v: Vec3,
    size: Vec3,
    spin: f32,
    yaw: f32,
    rot: f32,
    color: u32,
}
pub struct Props {
    items: Vec<Prop>,
    pieces: Vec<Shard>,
}
const fn bench_position(side: f32, index: i32) -> Vec2 {
    Vec2::new(side * (boxue::MAST_X - 1.36), -169. + 16. * index as f32)
}
impl Default for Props {
    fn default() -> Self {
        let mut items = vec![];
        let mut add = |x, z, yaw, kind| {
            items.push(Prop {
                p: pt(x, z),
                yaw,
                kind,
                broken: false,
            })
        };
        for k in [-1., 1.] {
            for i in 0..6 {
                // The west commemorative seat and its sculpture form one fixed landmark.
                let p = bench_position(k, i);
                if p != gang::PLACE {
                    add(p.x, p.y, if k < 0. { PI } else { 0. }, Kind::Bench);
                }
            }
        }
        for (x, z, a) in [
            (-392.6, 63., 0.),
            (-397.8, 27., 0.),
            (-21., -119., 0.),
            (16., -179., 0.),
            (-84., 59., 0.),
            (-406., 88., E),
            (-115., 99., E),
            (-23., 640., 0.),
            (8., 618., 0.),
            (81., 148., 0.),
            (-254., 460., 0.),
        ] {
            add(x, z, a, Kind::Barricade);
            for d in [-2.2, 2.2] {
                let p = pt(x, z) + dir(a) * d;
                add(p.x, p.y, a, Kind::Cone);
            }
        }
        Self {
            items,
            pieces: vec![],
        }
    }
}
impl Props {
    pub fn contacts_near(&self, p: Vec2, out: &mut Vec<traversal::Solid>) {
        for item in &self.items {
            if item.broken || item.p.distance_squared(p) > 16. * 16. {
                continue;
            }
            let mut area = |x, w, d, base, top| {
                out.push(traversal::Solid::new(
                    item.p + dir(item.yaw).perp() * x,
                    item.yaw,
                    pt(w, d),
                    base,
                    top,
                ));
            };
            match item.kind {
                Kind::Bench => {
                    area(0., 0.61, 2.4, 0.44, 0.5);
                    area(0.34, 0.066, 2.4, 0.63, 1.096);
                }
                Kind::Barricade => area(0., 1.98, 0.14, 0., 1.06),
                Kind::Cone => area(0., 0.3, 0.3, 0., 0.65),
            }
        }
    }
    pub fn step(&mut self, dt: f32) {
        for q in &mut self.pieces {
            if q.v == Vec3::ZERO {
                continue;
            }
            q.v.y -= 9.81 * dt;
            q.p += q.v * dt;
            q.rot += q.spin * dt;
            let floor = q.size.y * 0.5 + 0.032;
            if q.p.y <= floor {
                q.p.y = floor;
                q.v = vec3(q.v.x * 0.61, -q.v.y * 0.29, q.v.z * 0.61);
                q.spin *= -0.52;
                if q.v.y < 0.29 {
                    q.v = Vec3::ZERO;
                    q.rot = 0.;
                }
            }
        }
    }
    // At walking speed fixtures block movement. Test only approaching
    // contacts so a player can back away or move alongside a railing.
    pub fn blocks(&self, old: Vec2, new: Vec2, face: f32, car: bool, cycle: bool) -> bool {
        let (half, r) = if car {
            (1.47, 1.05)
        } else if cycle {
            (0.39, 0.39)
        } else {
            (0., 0.29)
        };
        self.items.iter().any(|item| {
            if item.broken || item.p.distance_squared(new) > 36. {
                return false;
            }
            let gap = |p: Vec2| {
                (-1..=1)
                    .map(|k| item.gap(p + dir(face) * (k as f32 * half)))
                    .fold(f32::INFINITY, f32::min)
            };
            let dist = gap(new);
            dist < r && dist < gap(old) - 0.000001
        })
    }
    pub fn strike(&mut self, old: Vec2, new: Vec2, v: Vec2, car: bool) -> bool {
        let mut hit = false;
        if v.length_squared() < 6.25 {
            return false;
        }
        for item in &mut self.items {
            if item.broken || new.distance_squared(item.p) > 36. {
                continue;
            }
            let radius = if car { 1.05 } else { 0.39 };
            let end = new + v.normalize() * if car { 1.47 } else { 0.39 };
            if !(0..=8).any(|i| item.gap(old.lerp(end, i as f32 / 8.)) < radius) {
                continue;
            }
            item.broken = true;
            hit = true;
            let mut rng = light::Seed(item.p.x.to_bits() ^ item.p.y.to_bits());
            for j in 0..8 {
                let (size, color) = match item.kind {
                    Kind::Bench => (
                        vec3(0.14, 0.075, 0.46 + rng.unit() * 0.6),
                        if j < 2 { 0x43484b } else { 0x906344 },
                    ),
                    Kind::Barricade => (
                        vec3(0.38 + rng.unit() * 0.36, 0.078, 0.12),
                        if j % 2 == 0 { 0xe9dbbd } else { 0xb95b29 },
                    ),
                    Kind::Cone => (
                        vec3(0.14, 0.074, 0.11),
                        if j < 3 { PAPER } else { 0xd56021 },
                    ),
                };
                self.pieces.push(Shard {
                    p: xyz(item.p, 0.47 + rng.unit() * 0.42),
                    v: xyz(
                        v * 0.24 + pt(rng.signed(), rng.signed()) * 2.6,
                        1.2 + rng.unit() * 2.4,
                    ),
                    color,
                    size,
                    spin: rng.signed() * 9.,
                    yaw: rng.unit() * PI,
                    rot: 0.,
                });
            }
        }
        hit
    }
    pub fn draw(&self, s: &mut Scene, eye: Vec2) {
        for item in &self.items {
            if item.broken || eye.distance_squared(item.p) > 105. * 105. {
                continue;
            }
            s.origin = xyz(item.p, 0.);
            s.yaw = item.yaw;
            match item.kind {
                Kind::Bench => bench(s),
                Kind::Cone => {
                    s.cube(0., 0.075, 0., 0.38, 0.095, 0.38, 0x333635);
                    for i in 0..5 {
                        let y = 0.125 + 0.116 * i as f32;
                        let r = 0.171 - i as f32 * 0.027;
                        s.rod(
                            Vec3::Y * y,
                            Vec3::Y * (y + 0.116),
                            r,
                            r - 0.027,
                            if i % 2 == 1 { PAPER } else { 0xe46927 },
                            10,
                        );
                    }
                }
                Kind::Barricade => {
                    for side in [-0.74, 0.74] {
                        s.cube(side, 0.12, 0., 0.19, 0.19, 0.61, 0x404449);
                        s.cube(side, 0.59, 0., 0.116, 1.06, 0.13, 0xd6c9b1);
                    }
                    for h in [0.56, 0.94] {
                        s.cube(0., h, 0., 1.98, 0.223, 0.12, 0xece0cd);
                        for i in -3..=3 {
                            let x = i as f32 * 0.28;
                            for z in [-0.064, 0.064] {
                                s.face(
                                    [
                                        vec3(x - 0.12, h - 0.11, z),
                                        vec3(x + 0.015, h - 0.11, z),
                                        vec3(x + 0.12, h + 0.11, z),
                                        vec3(x - 0.015, h + 0.11, z),
                                    ],
                                    c(0xce5523),
                                );
                            }
                        }
                    }
                }
            }
        }
        for piece in &self.pieces {
            if piece.p.xz().distance_squared(eye) > 85. * 85. {
                continue;
            }
            s.origin = piece.p;
            s.yaw = piece.yaw;
            let start = mark(s);
            let d = piece.size;
            s.cube(0., 0., 0., d.x, d.y, d.z, piece.color);
            pose(
                s,
                start,
                piece.p,
                Quat::from_rotation_x(piece.rot),
                Vec3::ZERO,
            );
        }
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Drive {
    Slow,
    Normal,
    Boost,
}

impl Game {
    // Handlebar steering stays independent of mouse look, even while coasting.
    pub fn steer_bike(&mut self, keys: Vec2, drive: Drive, braking: bool, road: bool, dt: f32) {
        let input = &mut self.suspension.steering_input;
        *input += (keys.x - *input) * (1. - (-14. * dt).exp());
        let grip = if road { 10.8 } else { 7.6 };
        // Preserve only forward speed after a collision. Redirecting lateral
        // or rebound velocity into the obstacle causes repeated impacts.
        let speed = self.velocity.dot(dir(self.face)).max(0.);
        let rate = (grip / speed.max(1.)).min(2.05);
        self.face += *input * rate * dt;
        let axis = dir(self.face);
        self.velocity = axis * speed;
        let push = if keys.y > 0. { axis } else { Vec2::ZERO };
        self.ride(push, drive, braking, road, dt);
    }
    // In third person WASD sets a heading. Preserve momentum while turning.
    pub fn ride(&mut self, d: Vec2, drive: Drive, braking: bool, road: bool, dt: f32) {
        let v = self.velocity.length();
        let powered = !braking && d.length_squared() >= 0.01;
        let boost = drive == Drive::Boost;
        let slow = drive == Drive::Slow && !self.scooter;
        let throttle = if !powered {
            0.
        } else if slow {
            0.46
        } else {
            1.
        };
        self.suspension.rider_input(throttle, braking, v, dt);
        let raid_mult = if self.mode == PlayMode::Invasion {
            RAID_RIDE_MULT
        } else {
            1.
        };
        let pedalling = self.borrowed.is_some_and(life::parking::Bike::pedal);
        let top = if slow {
            8. / 3.6
        } else if pedalling {
            (if road { 5.1 } else { 3.8 }) * if boost { 1.34 } else { 1. }
        } else {
            (match (road, self.scooter) {
                (true, false) => 9.5,
                (true, true) => 11.,
                (false, false) => 6.25,
                (false, true) => 7.5,
            }) * if !boost {
                1.
            } else if road {
                1.5
            } else {
                1.65
            } * raid_mult
        };
        // The motor eases in with the twist grip and tapers near cruising speed.
        // Cutting power or applying the brake always takes effect immediately.
        let torque = if self.scooter {
            1.
        } else {
            self.suspension.throttle * (1.06 - 0.28 * (v / top).min(1.).powi(2))
        };
        let thrust =
            if boost { 4.3 } else { 2.85 } * if road { 1.38 } else { 1. } * torque * raid_mult;
        self.suspension.drive = if powered {
            d.normalize() * thrust
        } else {
            Vec2::ZERO
        };
        let braking_force = if braking {
            7.4 + (v - 6.25).max(0.) * 0.65
        } else {
            1.15 + 0.026 * v * v
        };
        if !powered {
            self.velocity = self.velocity.normalize_or_zero() * (v - braking_force * dt).max(0.);
            return;
        }
        let heading = d.normalize();
        if v < 0.15 {
            self.velocity = heading * (v + thrust * dt);
            return;
        }
        let prev = self.velocity / v;
        let angle = prev.perp_dot(heading).atan2(prev.dot(heading));
        let grip = if road { 11.8 } else { 7.8 }
            * if self.mode == PlayMode::Invasion {
                1.30
            } else {
                1.
            };
        let limit = (grip / v).min(4.6) * dt;
        let turn = angle.clamp(-limit, limit);
        let desired = top * (1. - (angle.abs() * 0.54).min(1.));
        let decel = if slow { 3.8 } else { 6.4 };
        let next = v + (desired - v).clamp(-decel * dt, thrust * dt);
        self.velocity = Vec2::from_angle(turn).rotate(prev) * next;
    }
}

fn bump_symbol(p: Vec2, d: Vec2) {
    let a = p - d;
    let b = p + d;
    draw_line(a.x, a.y, b.x, b.y, 4.5, c(INK));
    for k in [-0.68, 0., 0.68] {
        let a = p + d * (k - 0.15);
        let b = p + d * (k + 0.15);
        draw_line(a.x, a.y, b.x, b.y, 3., c(GOLD));
    }
}
fn post_symbol(p: Vec2) {
    draw_rectangle(p.x - 4.5, p.y - 4.5, 9., 9., WHITE);
    draw_rectangle(p.x - 3.5, p.y - 3.5, 7., 7., c(0x265894));
    draw_rectangle(p.x - 2., p.y - 2., 4., 1.6, WHITE);
}
pub fn draw_symbols(center: Vec2, k: f32, inside: impl Fn(Vec2) -> bool) {
    for h in HUMPS {
        if inside(h.p) {
            bump_symbol(
                center + h.p * k,
                dir(h.angle).perp() * (h.span * k * 0.5).max(4.2),
            );
        }
    }
    for p in POSTS {
        if inside(p) {
            post_symbol(center + p * k);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn west_square_portrait_has_one_fixed_bench_and_a_clear_approach() {
        let mut props = Props::default();
        let p = gang::PLACE;
        assert_eq!(
            props
                .items
                .iter()
                .filter(|i| matches!(i.kind, Kind::Bench))
                .count(),
            11
        );
        assert!(!props.strike(p + Vec2::X, p, -Vec2::X * 5., true));
        let q = bench_position(-1., 2);
        assert!(props.strike(q + Vec2::X, q, -Vec2::X * 5., true));
        let mut scene = Scene::stage();
        gang::build(&mut scene);
        assert_eq!((scene.origin, scene.yaw), (Vec3::ZERO, 0.));
        assert!(!clear(&scene.walls, p, 0.1));
        assert!(clear(&scene.walls, p + Vec2::X * 1.4, 0.4));
        assert!(
            scene
                .parts
                .iter()
                .flat_map(|m| &m.vertices)
                .all(|v| v.position.is_finite()
                    && v.normal.is_finite()
                    && v.normal.truncate().length_squared() > 0.99)
        );
    }

    #[test]
    fn hump_seat_kick_tracks_both_axles_and_settles_at_different_frame_rates() {
        let h = HUMPS[0];
        let dir = dir(h.angle);
        let measure = |speed: f32, hz: usize, car: bool, scooter: bool| {
            let mut ride = Suspension::default();
            let mut pos = h.p - dir * 2.5;
            let mut peak = 0_f32;
            let mut front = 0_f32;
            let mut rear = 0_f32;
            let dt = 1. / hz as f32;
            for _ in 0..hz * 4 {
                let next = if (pos - h.p).dot(dir) < 3. {
                    pos + dir * speed * dt
                } else {
                    pos
                };
                ride.step(pos, next, h.angle, dt, car, scooter);
                peak = peak.max(ride.bump.x);
                front = front.max(ride.bump.y);
                rear = rear.max(-ride.bump.y);
                pos = next;
            }
            assert!(ride.bump.length() < 0.0001);
            (peak, front, rear)
        };
        for (car, scooter) in [(true, false), (false, true), (false, false)] {
            let slow = measure(2., 60, car, scooter).0;
            let fast = measure(15., 144, car, scooter).0;
            for hz in [30, 60, 144] {
                let (peak, front, rear) = measure(15., hz, car, scooter);
                assert!(
                    peak > slow * 2. && peak > 0.015 && peak <= 0.065,
                    "{peak} {slow}"
                );
                assert!((peak - fast).abs() < 0.01);
                assert!(front > 0.006 && rear > 0.006, "{front} {rear}");
            }
        }
    }

    #[test]
    fn kerb_descent_has_flight_time_and_a_damped_landing() {
        let high = traversal::vehicle_ground(pt(89., 242.));
        let low = traversal::vehicle_ground(pt(85., 242.));
        assert!((high - low - 0.145).abs() < 0.002);
        for fps in [13., 60., 91., 144.] {
            for (car, scooter) in [(false, false), (false, true), (true, false)] {
                let mut ride = Suspension::default();
                let mut p = pt(89.5, 242.);
                let dt = 1. / fps;
                let mut lag = 0f32;
                let mut first_drop = None;
                let mut last_drop = None;
                let mut separation = 0f32;
                let mut overshoot = 0f32;
                for i in 0..(fps * 1.1) as i32 {
                    let q = pt((p.x - 14.25 * dt).max(85.), p.y);
                    let h = traversal::vehicle_ground(q);
                    ride.follow_grade([p, q], -Vec2::X, h, car, scooter, dt);
                    let wheels = &ride.grade.as_ref().unwrap().wheels;
                    if wheels[0].hub < high - 0.001 {
                        first_drop.get_or_insert(i);
                    }
                    if wheels[1].hub < high - 0.001 {
                        last_drop.get_or_insert(i);
                    }
                    if p.x >= 87.3 && q.x < 87.3 {
                        assert!(h + ride.road_lift > low + 0.055, "{fps} {car} {scooter}");
                    }
                    assert!(wheels[..2].iter().all(|w| w.hub >= low - 1e-5));
                    lag = lag.max(ride.seat_lift.abs());
                    separation = separation.max(wheels[1].hub - wheels[0].hub);
                    overshoot = overshoot.max(low - h - ride.road_lift);
                    p = q;
                }
                assert!(first_drop.is_some() && first_drop < last_drop);
                assert!(lag > 0.002 && separation > 0.04 && overshoot < 0.046);
                assert!(
                    ride.road_lift.abs()
                        + ride.seat_lift.abs()
                        + ride.head_pitch.abs()
                        + ride.road_pitch.unwrap().abs()
                        < 0.0001
                );
            }
        }
    }

    #[test]
    fn kerb_ascent_loads_the_fork_then_the_seat() {
        let mut ride = Suspension::default();
        let mut p = pt(86., 242.);
        let mut compressed = [false; 2];
        let mut lag = 0f32;
        for _ in 0..100 {
            let q = pt((p.x + 0.16).min(89.), p.y);
            let h = traversal::vehicle_ground(q);
            ride.follow_grade([p, q], Vec2::X, h, false, false, 1. / 60.);
            if ride.travel(true) > 0.01 {
                compressed[0] = true;
            }
            if ride.travel(false) > 0.01 {
                assert!(compressed[0]);
                compressed[1] = true;
            }
            lag = lag.min(ride.seat_lift);
            p = q;
        }
        assert_eq!(compressed, [true, true]);
        assert!(lag < -0.01);
        assert!(ride.road_lift.abs() + ride.seat_lift.abs() + ride.head_pitch.abs() < 0.0001);
    }
    #[test]
    fn fixtures_fit_the_roads_and_kiosk_doors_are_clear() {
        let scene = world();
        let w = &scene.walls;
        for (i, post) in POSTS.iter().enumerate() {
            assert!(clear(w, door(i), 0.32), "blocked door {i} {post:?}");
            assert_eq!(
                w.iter().filter(|b| b.hit(*post, 1.65)).count(),
                1,
                "overlapping kiosk {i} {post:?}"
            );
        }
        for h in HUMPS {
            assert!(clear(w, h.p, 1.1), "blocked hump {:?}", h.p);
            let n = dir(h.angle);
            for k in [-0.499, 0., 0.499] {
                let q = h.p + n.perp() * (k * h.span);
                assert!(
                    scene.roads.iter().any(|r| {
                        let d = r.b - r.a;
                        let m = r.a + d * ((q - r.a).dot(d) / d.length_squared()).clamp(0., 1.);
                        m.distance(q) < r.width * 0.5 && d.normalize().dot(n).abs() > 0.995
                    }),
                    "off road {q:?}"
                );
                assert!((ground(q) - RISE).abs() < 0.0001);
            }
            assert!(ground(h.p + n * (HALF + 0.01)) < 0.0001);
            assert_eq!(ground(h.p + n.perp() * (h.span * 0.5 + 0.01)), 0.);
            assert!((h.height(h.p + n * 0.1) - h.height(h.p - n * 0.1)).abs() < 0.0001);
        }
    }
    #[test]
    fn dachuang_has_six_distinct_crossings_in_both_directions() {
        let mut path = [pt(377., -179.), pt(381., -105.), pt(382., -30.)];
        for _ in 0..2 {
            let hits = commute::crossings(path[0], &path);
            assert_eq!(hits.len(), 6);
            let mut gaps = hits.windows(2).map(|w| w[1].1 - w[0].1).filter(|d| *d < 5.);
            for _ in 0..2 {
                assert!((gaps.next().unwrap() - 3.2).abs() < 0.01);
            }
            assert!(gaps.next().is_none());
            path.reverse();
        }
    }
    fn cycle_over(speed: f32, dt: f32) -> (f32, f32) {
        let mut sus = Suspension::default();
        let mut p = pt(-395.2, 70.);
        let mut ratio = 1.;
        let mut pitch: f32 = 0.;
        let mut rear = false;
        while p.y > 65. {
            let to = p - Vec2::Y * speed * dt;
            ratio *= sus.step(p, to, 0., dt, false, false);
            pitch = pitch.max(sus.pitch);
            rear |= pitch > 0.025 && sus.pitch < -0.02;
            assert_eq!(sus.roll, 0.);
            p = to;
        }
        assert!(rear && ratio < 1. && ratio > 0.7);
        for _ in 0..120 {
            sus.step(p, p, 0., 1. / 60., false, false);
        }
        assert!(sus.lift < 0.0001 && sus.pitch.abs() < 0.0001 && sus.pulse == 0.);
        (ratio, pitch)
    }
    #[test]
    fn warnings_require_a_crossing_in_the_path_of_travel() {
        let h = HUMPS[0];
        let n = dir(h.angle);
        let p = h.p - n * 10.;
        assert!(approaching(p, n * 9.));
        assert!(!approaching(p, -n * 9.));
        assert!(!approaching(p, n * 3.));
        assert!(!approaching(p + n.perp() * 4., n * 9.));
        assert!(!approaching(p, n.perp() * 9.));
    }

    #[test]
    fn higher_crossing_speed_increases_travel_and_rebound() {
        let h = HUMPS[0];
        let response = |speed: f32, angle: f32| {
            let n = dir(angle);
            let mut s = Suspension::default();
            let mut p = h.p - n * 1.2;
            let mut up = 0_f32;
            let mut down = 0_f32;
            let mut nod = 0_f32;
            for _ in 0..300 {
                let q = if (p - h.p).dot(n) < 3. {
                    p + n * speed / 120.
                } else {
                    p
                };
                s.step(p, q, angle, 1. / 120., false, false);
                p = q;
                up = up.max(s.rider_lift);
                down = down.max(-s.rider_lift);
                nod = nod.max(s.rider_pitch.abs());
            }
            (up, down, nod, s.thumps[1])
        };
        let slow = response(8. / 3.6, h.angle);
        let normal = response(9.5, h.angle);
        let fast = response(14.25, h.angle);
        let diagonal = response(14.25, h.angle + PI / 3.);
        assert!(slow.1 < 0.001 && slow.2 < 0.01);
        assert!(normal.0 > slow.0 * 1.35 && normal.1 > 0.005);
        assert!(fast.0 > normal.0 * 1.35 && fast.1 > 0.015);
        assert!(fast.2 > 0.045 && fast.3 > slow.3 * 5.);
        assert!(diagonal.2 < normal.2 && diagonal.3 < normal.3);
    }

    #[test]
    fn fork_and_rear_shock_compress_in_order_without_moving_the_contact_points() {
        let h = HUMPS[0];
        let mut s = Suspension::default();
        let n = dir(h.angle);
        let mut p = h.p - n * 1.5;
        let mut peaks = [(0_f32, 0); 2];
        let mut extension = [0_f32; 2];
        for frame in 0..140 {
            let to = p + n * (12. / 120.);
            s.step(p, to, h.angle, 1. / 120., false, false);
            for i in 0..2 {
                let stroke = s.travel(i == 0);
                if stroke > peaks[i].0 {
                    peaks[i] = (stroke, frame);
                }
                extension[i] = extension[i].min(stroke);
                let hub = s.lift + (if i == 0 { 0.59 } else { -0.59 }) * s.pitch.tan() + stroke;
                assert!((hub - s.wheels[i].y).abs() < 0.0001);
                assert!(hub >= s.wheels[i].contact - 0.0091);
            }
            p = to;
        }
        assert!(peaks[0].1 < peaks[1].1);
        assert!(
            peaks
                .iter()
                .all(|(peak, _)| *peak > 0.025 && *peak <= 0.045)
        );
        assert!(extension.iter().all(|e| *e < -0.008 && *e >= -0.019));
        assert!(s.travel(true).abs() + s.travel(false).abs() < 0.0001);
    }

    #[test]
    fn braking_preloads_fork_and_unloads_rear_without_a_false_impact() {
        let mut s = Suspension::default();
        for _ in 0..60 {
            s.rider_input(0., true, 9., 1. / 60.);
            s.step(Vec2::ZERO, Vec2::ZERO, 0., 1. / 60., false, false);
        }
        assert!(s.travel(true) > 0.017 && s.travel(false) < -0.005);
        assert!(s.pitch < 0. && s.thumps == [0., 0.]);
    }

    #[test]
    fn oblique_crossings_deflect_the_bars_in_opposite_directions_and_lose_less_speed() {
        let h = HUMPS[0];
        let cross = |a: f32| {
            let mut s = Suspension::default();
            let n = dir(h.angle + a);
            let mut p = h.p - n * 1.5;
            let mut bars = 0_f32;
            let mut ratio = 1.;
            for _ in 0..120 {
                let to = p + n * 0.1;
                ratio *= s.step(p, to, h.angle + a, 1. / 120., false, false);
                if s.bars().abs() > bars.abs() {
                    bars = s.bars();
                }
                p = to;
            }
            assert!(s.bars().abs() < 0.0001 && s.steer == 0.);
            (bars, ratio)
        };
        let straight = cross(0.);
        let left = cross(-0.62);
        let right = cross(0.62);
        assert!(straight.0.abs() < 0.0001);
        assert!(left.0.abs() > 0.02 && (left.0 + right.0).abs() < 0.001);
        assert!(left.1 > straight.1 && right.1 > straight.1);
    }

    #[test]
    fn consecutive_zhiyuan_crossings_each_have_two_impacts() {
        let mut s = Suspension::default();
        let mut p = pt(-395., 75.);
        let mut hits = vec![];
        while p.y > 43. {
            let q = p - Vec2::Y * 14.25 / 30.;
            s.step(p, q, 0., 1. / 30., false, false);
            for (wheel, strength) in std::mem::take(&mut s.thumps).into_iter().enumerate() {
                if strength > 0. {
                    hits.push(wheel);
                }
            }
            p = q;
        }
        assert_eq!(hits, [0, 1, 0, 1]);
        assert!(s.rider_lift.abs() < 0.001);
    }

    #[test]
    fn slow_mode_eases_into_eight_kmh_and_can_still_brake() {
        let mut g = Game {
            bike: true,
            velocity: -Vec2::Y * 9.5,
            ..Default::default()
        };
        let dt = 1. / 60.;
        for _ in 0..150 {
            let prev = g.velocity.length();
            g.ride(-Vec2::Y, Drive::Slow, false, true, dt);
            assert!((prev - g.velocity.length()).abs() < 0.07);
        }
        assert!((g.velocity.length() * 3.6 - 8.).abs() < 0.01);
        assert!((g.suspension.throttle - 0.46).abs() < 0.001);
        for _ in 0..30 {
            g.ride(-Vec2::Y, Drive::Slow, true, true, dt);
        }
        assert_eq!(g.velocity, Vec2::ZERO);
    }

    #[test]
    fn rider_feels_two_contacts_then_settles_at_different_frame_rates() {
        let h = HUMPS[0];
        let n = dir(h.angle);
        for (speed, fps) in [(2., 60.), (9.5, 60.), (14.25, 20.), (14.25, 120.)] {
            let mut sus = Suspension::default();
            let mut hits = Vec::new();
            let mut up = 0_f32;
            let mut down = 0_f32;
            let mut p = h.p - n * 2.;
            for frame in 0..(fps * 3.) as usize {
                // Stop beyond this band, before the next crossing on the same road.
                let to = if (p - h.p).dot(n) < 3. {
                    p + n * (speed / fps)
                } else {
                    p
                };
                sus.step(p, to, h.angle, 1. / fps, false, false);
                for (i, strength) in std::mem::take(&mut sus.thumps).into_iter().enumerate() {
                    if strength > 0. {
                        hits.push((i, frame, strength));
                    }
                }
                up = up.max(sus.rider_pitch);
                down = down.min(sus.rider_pitch);
                assert!(sus.rider_lift.abs() < 0.09 && sus.rider_pitch.abs() < 0.06);
                p = to;
            }
            assert_eq!(hits.len(), 2, "{speed} {fps} {hits:?}");
            assert_eq!((hits[0].0, hits[1].0), (0, 1));
            let gap = (hits[1].1 - hits[0].1) as f32;
            assert!((gap - 1.18 * fps / speed).abs() <= 1.);
            assert_eq!(hits[0].2 > 0.4, speed > 5.);
            assert!(up > 0.006 && down < -0.006, "{speed} {fps} {up} {down}");
            assert!(sus.rider_lift.abs() < 0.0001 && sus.rider_pitch.abs() < 0.0001);
        }
    }
    #[test]
    fn both_axles_respond_in_order_and_rebound_settles() {
        let slow = cycle_over(2., 1. / 60.);
        let fast = cycle_over(10., 1. / 60.);
        let low_fps = cycle_over(10., 1. / 20.);
        assert!(fast.0 < slow.0);
        assert!((low_fps.0 - fast.0).abs() < 0.009);
        assert!((low_fps.1 - fast.1).abs() < 0.015);
    }
    #[test]
    fn tyre_radius_controls_first_contact() {
        let h = HUMPS[0];
        let p = h.p + dir(h.angle) * 0.22;
        assert!(h.support(p, ebike::RADIUS, dir(h.angle)) > h.support(p, 0.165, dir(h.angle)));
        assert!(h.support(p, 0.165, dir(h.angle)) >= h.height(p));
        assert!((h.support(h.p, ebike::RADIUS, dir(h.angle)) - RISE).abs() < 0.0001);
    }
    #[test]
    fn diagonal_car_roll_and_flat_bypass() {
        let mut sus = Suspension::default();
        let h = HUMPS[0];
        let angle = 0.48;
        let n = dir(angle);
        let a = h.p - n * 1.258 + n.perp() * 0.934;
        assert!(sus.step(a - n * 0.5, a, angle, 0.05, true, false) < 1.);
        assert!(sus.roll.abs() > 0.009 && sus.pitch > 0.009);
        let far = a + Vec2::X * 20.;
        let mut bypass = Suspension::default();
        assert_eq!(
            bypass.step(far, far + n * 1.15, angle, 0.05, true, false),
            1.
        );
        assert_eq!(bypass.lift, 0.);
    }
    #[test]
    fn sightseeing_passes_fixtures_but_respects_solid_walls() {
        let from = pt(-392.6, 63.83);
        let to = pt(-392.6, 63.34);
        for car in [false, true] {
            for dt in [0.05, 0.5] {
                let v = (to - from) / dt;
                let mut g = Game {
                    mode: PlayMode::Sightseeing,
                    p: to,
                    bike: !car,
                    driving: car,
                    velocity: v,
                    ..Default::default()
                };
                g.road_step(from, dt, &[]);
                assert_eq!(g.p, to);
                assert!(g.velocity.length() > 0.);
                assert!(g.props.pieces.is_empty() && g.props.items.iter().all(|i| !i.broken));
                let mut stage = Scene::stage();
                stage.cube(START.x, 2., START.y - 4., 10., 4., 0.15, 0x666666);
                g.p = START;
                g.nearby_solids(&stage);
                g.velocity = pt(0., -23.);
                g.vehicle_step(0.32);
                assert!(g.p.y > START.y - 4. && g.p.y < START.y);
            }
        }
    }
    #[test]
    fn debris_breaks_once_settles_and_resets() {
        let mut g = Game::default();
        let from = pt(-392.6, 63.83);
        let to = pt(-392.6, 63.34);
        assert!(g.props.blocks(from, to, 0., false, true));
        assert!(!g.props.blocks(to, from, 0., false, true));
        assert!(!g.props.strike(from, to, pt(0., -1.), false));
        assert!(g.props.strike(from, to, pt(0., -10.), false));
        assert!(!g.props.strike(from, to, pt(0., -10.), false));
        assert_eq!(g.props.pieces.len(), 8);
        assert!(!g.props.blocks(from, to, 0., false, true));
        for _ in 0..180 {
            g.props.step(1. / 60.);
        }
        assert!(
            g.props
                .pieces
                .iter()
                .all(|q| q.v == Vec3::ZERO && q.p.y > 0.)
        );
        assert!(Props::default().items.iter().all(|p| !p.broken));
    }
    #[test]
    fn road_speed_respects_roundabouts_paths_and_smooth_exits() {
        let s = world();
        for p in [pt(82., 210.), pt(4., 588.), pt(254., -196.), pt(-7., 562.)] {
            assert!(campus::on_road(&s, p), "{p:?}");
        }
        for p in [
            pt(89., 210.),
            pt(-7., 588.),
            pt(254., -213.),
            pt(144., -159.),
            START,
        ] {
            assert!(!campus::on_road(&s, p), "{p:?}");
        }
        for (scooter, fast, slow) in [(false, 9.5, 6.25), (true, 11., 7.5)] {
            let mut g = Game {
                scooter,
                ..Game::default()
            };
            for (road, boost, expected) in [
                (true, false, fast),
                (true, true, fast * 1.5),
                (false, false, slow),
            ] {
                for _ in 0..240 {
                    let v = g.velocity.length();
                    g.ride(
                        -Vec2::Y,
                        if boost { Drive::Boost } else { Drive::Normal },
                        false,
                        road,
                        1. / 60.,
                    );
                    assert!((v - g.velocity.length()).abs() < 0.11);
                }
                assert!((g.velocity.length() - expected).abs() < 0.001);
            }
        }
    }
    #[test]
    fn ebike_coasts_brakes_and_turns_gradually() {
        let mut g = Game::default();
        for _ in 0..180 {
            g.ride(-Vec2::Y, Drive::Normal, false, false, 1. / 60.);
        }
        let v = g.velocity.length();
        g.ride(Vec2::ZERO, Drive::Normal, false, false, 0.05);
        assert!(g.velocity.length() < v && g.velocity.length() > 5.);
        g.ride(Vec2::X, Drive::Boost, false, false, 0.05);
        assert!(g.velocity.x > 0. && g.velocity.y < -4.);
        for _ in 0..60 {
            g.ride(-Vec2::Y, Drive::Boost, true, false, 1. / 60.);
        }
        assert_eq!(g.velocity, Vec2::ZERO);
    }
}
