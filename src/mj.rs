//! One visitor per round, built when the rigged model is available.
use super::*;
use light::Seed;
use std::sync::OnceLock;

const SPEED: f32 = 3.55;
const TRAVEL: f32 = 24.;
const FLIGHT: f32 = 3.45;
const SCALE: f32 = 0.020;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn ground(p: Vec2) -> f32 {
    traversal::surface_height(p, 99.) + street::ground(p)
}

fn free(
    scene: &Scene,
    props: &street::Props,
    p: Vec2,
    fixtures: &mut Vec<traversal::Solid>,
) -> bool {
    if !clear(&scene.walls, p, 0.82) || lake::depth(p) > 0. || p.x.abs() > 554. || p.y.abs() > 749.
    {
        return false;
    }
    let y = ground(p);
    fixtures.clear();
    props.contacts_near(p, fixtures);
    !scene
        .contact_candidates(p)
        .chain(fixtures.iter().copied())
        .any(|b| b.overlaps(p, 0.85, y + 0.17, y + 2.32))
}

fn building(b: &traversal::Solid) -> bool {
    b.top > 11.
        && b.top - b.base > 1.
        && b.radius.max_element() > 3.
        && b.radius.min_element() > 0.12
}

#[derive(Clone, Copy)]
struct Swing {
    start: Vec2,
    axis: Vec2,
    anchors: [Vec3; 2],
    side: f32,
    low: f32,
    end: f32,
}

impl Swing {
    fn point(self, u: f32) -> Vec3 {
        let u = u.clamp(0., 1.);
        // Match running speed at both ends. Pull up into the first cable,
        // accelerate through the low point, then release into a landing.
        let along = SPEED * FLIGHT * u + (TRAVEL - SPEED * FLIGHT) * ease(u);
        let arch = (PI * u).sin();
        let h = 5.65 * arch + 2.38 * (3. * PI * u).sin() * arch;
        let lateral = 1.42 * self.side * (TAU * u).sin() * arch;
        xyz(
            self.start + self.axis * along + self.axis.perp() * lateral,
            self.low + (self.end - self.low) * ease(u) + h,
        )
    }

    fn plan(
        scene: &Scene,
        props: &street::Props,
        p: Vec2,
        d: Vec2,
        fixtures: &mut Vec<traversal::Solid>,
    ) -> Option<Self> {
        let mid = p + d * 12.;
        let mut ends = [None; 2];
        let mut score = [f32::INFINITY; 2];
        // Use real points on two opposing facades, including rotated wings.
        for b in scene.contact_candidates(mid).filter(building) {
            let index = usize::from((b.p - mid).dot(d.perp()) < 0.);
            let sign = 1. - index as f32 * 2.;
            let target = mid - d * 4. * sign;
            let q = b.closest_point(target);
            let dist = (q - mid).dot(d.perp()) * sign;
            if !(4.5..25.).contains(&dist) || (q - target).dot(d).abs() > 9. {
                continue;
            }
            let s = q.distance(target) + (q - target).dot(d).abs() * 0.45;
            if s < score[index] {
                score[index] = s;
                ends[index] = Some(xyz(q, (b.top - 0.35).min(22.).max(b.base + 0.2)));
            }
        }
        let mut plan = Self {
            start: p,
            axis: d,
            anchors: [ends[0]?, ends[1]?],
            side: 1.,
            low: ground(p),
            end: ground(p + d * TRAVEL),
        };
        if (plan.anchors[0] - plan.anchors[1]).xz().dot(d) > 0. {
            plan.anchors.swap(0, 1);
            plan.side = -1.;
        }
        if !free(scene, props, p + d * TRAVEL, fixtures)
            || !free(scene, props, p + d * (TRAVEL + 1.), fixtures)
        {
            return None;
        }
        for k in 0..=48 {
            let a = plan.point(k as f32 / 48.);
            if !clear(&scene.walls, a.xz(), 0.96)
                || scene
                    .contact_candidates(a.xz())
                    .any(|b| b.overlaps(a.xz(), 1., a.y + 0.19, a.y + 2.4))
            {
                return None;
            }
            if a.y < 2. && !free(scene, props, a.xz(), fixtures) {
                return None;
            }
        }
        // Don't fly straight through a tree canopy.
        if scene.trees.iter().any(|(c, r)| {
            let l = (*c - p).dot(d);
            (-1.0..TRAVEL + 1.).contains(&l) && (*c - p).dot(d.perp()).abs() < r * 0.82 + 1.6
        }) {
            return None;
        }
        Some(plan)
    }
}

pub(super) struct Runner {
    feet: Vec3,
    yaw: f32,
    target: f32,
    turn: f32,
    steer: f32,
    retry: f32,
    phase: f32,
    rng: Seed,
    flight: Option<Swing>,
    clock: f32,
    fixtures: Vec<traversal::Solid>,
    skin: std::cell::RefCell<Vec<(Vec3, Vec3)>>,
}

impl Runner {
    fn spawn(scene: &Scene, props: &street::Props, seed: u32) -> Self {
        let mut rng = Seed(seed);
        let mut fixtures = Vec::new();
        let solids = scene.solids.as_deref().unwrap_or_default();
        let towers: Vec<_> = solids.iter().filter(|b| building(b)).collect();
        let mut start = stop((seed as usize) % STOPS.len());
        let mut yaw = rng.unit() * TAU;
        let mut flight = None;
        let mut clock = FLIGHT + 1.;
        // Start at a random open run-up, with a chance to see the first
        // crossing before MJ roams further. No fixed map coordinates.
        for _ in 0..64 {
            let Some(b) = towers.get((rng.unit() * towers.len() as f32) as usize) else {
                break;
            };
            let probe = b.p + dir(rng.unit() * TAU) * 65.;
            let face = b.closest_point(probe);
            let normal = (probe - face).normalize_or_zero();
            let mid = face + normal * (7. + rng.unit() * 10.);
            let d = normal.perp() * rng.signed().signum();
            let launch = mid - d * 12.;
            if !free(scene, props, launch, &mut fixtures) {
                continue;
            }
            start = launch;
            yaw = d.x.atan2(-d.y);
            if let Some(plan) = Swing::plan(scene, props, launch, d, &mut fixtures) {
                let count = 14 + (rng.unit() * 19.) as i32;
                let n = (1..=count)
                    .take_while(|i| {
                        free(scene, props, launch - d * (*i as f32 * 0.6), &mut fixtures)
                    })
                    .count();
                if n >= 9 {
                    flight = Some(plan);
                    start = launch - d * (n as f32 * 0.6);
                    clock = -(start.distance(launch) / SPEED);
                    break;
                }
            }
        }
        if !free(scene, props, start, &mut fixtures) {
            for i in 0..128 {
                let p = stop(i % STOPS.len()) + dir(rng.unit() * TAU) * (4. + rng.unit() * 24.);
                if free(scene, props, p, &mut fixtures) {
                    start = p;
                    break;
                }
            }
        }
        Self {
            feet: xyz(start, ground(start)),
            yaw,
            target: yaw,
            turn: 0.,
            steer: 0.,
            retry: 2. + rng.unit() * 4.,
            phase: rng.unit() * TAU,
            rng,
            flight,
            clock,
            fixtures,
            skin: Default::default(),
        }
    }

    fn step(&mut self, scene: &Scene, props: &street::Props, dt: f32) {
        self.retry -= dt;
        self.steer -= dt;
        let old = self.feet;
        if let Some(path) = self.flight {
            self.clock += dt;
            if self.clock < 0. {
                let p = path.start + path.axis * (self.clock * SPEED);
                self.feet = xyz(p, ground(p));
            } else {
                let u = self.clock / FLIGHT;
                self.feet = path.point(u);
                let d = path.point(u + 0.004) - path.point(u - 0.004);
                self.yaw = d.x.atan2(-d.z);
                if u >= 1. {
                    self.flight = None;
                    self.yaw = path.axis.x.atan2(-path.axis.y);
                    self.target = self.yaw;
                    self.retry = 10. + self.rng.unit() * 16.;
                    self.steer = 0.25;
                }
            }
        } else {
            self.clock += dt;
            if self.steer <= 0. {
                self.steer = 0.45 + self.rng.unit() * 0.57;
                let jitter = self.rng.signed() * 0.42;
                for a in [0., 0.65, -0.65, 1.25, -1.25, 2., -2., PI] {
                    let angle = self.yaw + jitter + a;
                    if [1., 2., 3., 4., 5.].iter().all(|k| {
                        free(
                            scene,
                            props,
                            self.feet.xz() + dir(angle) * *k,
                            &mut self.fixtures,
                        )
                    }) {
                        self.target = angle;
                        break;
                    }
                }
            }
            let delta = self.target - self.yaw;
            let change = delta.sin().atan2(delta.cos()).clamp(-3.9 * dt, 3.9 * dt);
            self.turn += (change / dt - self.turn) * (1. - (-7. * dt).exp());
            self.yaw += change;
            let d = dir(self.yaw);
            let p = self.feet.xz() + d * (dt * SPEED * delta.cos().clamp(0., 1.));
            if free(scene, props, p, &mut self.fixtures) && (ground(p) - self.feet.y).abs() < 0.26 {
                self.feet = xyz(p, ground(p));
            } else {
                self.target = self.yaw + 2.6;
                self.steer = 0.38;
            }
            if self.retry <= 0. {
                self.retry = 1.15 + self.rng.unit();
                let takeoff = self.feet.xz() + d * 2.4;
                if (1..=4).all(|i| {
                    free(
                        scene,
                        props,
                        self.feet.xz() + d * (i as f32 * 0.6),
                        &mut self.fixtures,
                    )
                }) && let Some(path) = Swing::plan(scene, props, takeoff, d, &mut self.fixtures)
                {
                    self.flight = Some(path);
                    self.clock = -2.4 / SPEED;
                    self.turn = 0.;
                }
            }
        }
        self.phase =
            (self.phase + old.xz().distance(self.feet.xz()).min(SPEED * dt) * TAU / 1.91) % TAU;
        // Phase-lock the approaching landing foot while both feet are clear.
        if self.flight.is_some() && (FLIGHT - 1.7..FLIGHT - 0.62).contains(&self.clock) {
            let diff = (self.clock - FLIGHT) * SPEED * TAU / 1.91 - 0.68 - self.phase;
            self.phase = (self.phase
                + diff.sin().atan2(diff.cos()) * (dt / (FLIGHT - 0.62 - self.clock)).min(1.))
            .rem_euclid(TAU);
        }
    }
}

impl Game {
    pub(super) fn update_mj(&mut self, scene: &Scene, dt: f32) {
        let mj = self.mj.get_or_insert_with(|| {
            Runner::spawn(
                scene,
                &self.props,
                (macroquad::miniquad::date::now() * 1e6) as u64 as u32 ^ 0xbada55,
            )
        });
        let steps = (dt * 60.).ceil().clamp(1., 12.);
        if dt > 0. {
            for _ in 0..steps as u32 {
                mj.step(scene, &self.props, dt / steps);
            }
        }
    }
}

struct VertexRig {
    p: Vec3,
    n: Vec3,
    a: usize,
    b: usize,
    weight: f32,
}
struct Level {
    vertices: Vec<VertexRig>,
    faces: Vec<([u16; 4], u8)>,
}

fn levels() -> &'static [Level; 3] {
    static MESH: OnceLock<[Level; 3]> = OnceLock::new();
    MESH.get_or_init(|| {
        let mut data = include_bytes!("../assets/visitors/mj.mesh")
            .strip_prefix(b"MJR1")
            .expect("MJ mesh header");
        let word = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]);
        let out = std::array::from_fn(|_| {
            let nv = word(data) as usize;
            let nf = word(&data[2..]) as usize;
            data = &data[4..];
            let vertices = data[..12 * nv]
                .as_chunks::<12>()
                .0
                .iter()
                .map(|b| {
                    let val = |i| word(&b[i..]) as i16 as f32 * (SCALE / 200.);
                    let normal = |i: usize| b[i] as i8 as f32 / 127.;
                    VertexRig {
                        p: vec3(val(0), val(2), val(4)),
                        n: vec3(normal(6), normal(7), normal(8)),
                        a: b[9] as usize,
                        b: b[10] as usize,
                        weight: b[11] as f32 / 255.,
                    }
                })
                .collect();
            data = &data[nv * 12..];
            let faces = data[..9 * nf]
                .as_chunks::<9>()
                .0
                .iter()
                .map(|b| (std::array::from_fn(|k| word(&b[k * 2..])), b[8]))
                .collect();
            data = &data[nf * 9..];
            Level { vertices, faces }
        });
        assert!(data.is_empty());
        out
    })
}

#[derive(Clone, Copy)]
struct Bone {
    rot: Quat,
    offset: Vec3,
}
impl Bone {
    fn bind(rot: Quat, pivot: Vec3, pivot_new: Vec3) -> Self {
        Self {
            rot,
            offset: pivot_new - rot * pivot,
        }
    }
    fn apply(self, p: Vec3) -> Vec3 {
        self.rot * p + self.offset
    }
}

struct Pose {
    bones: [Bone; 12],
    silk: [Option<(Vec3, Vec3, f32)>; 2],
    rock: f32,
}

fn pulse(t: f32, center: f32, width: f32) -> f32 {
    let f = ((t - center) / width).clamp(-1., 1.);
    (1. - f * f).powi(2)
}

impl Runner {
    fn pose(&self) -> Pose {
        let phase = self.phase;
        let time = self.clock;
        let u = (time / FLIGHT).clamp(0., 1.);
        let air = if self.flight.is_some() {
            ease((time + 0.075) / 0.36) * ease((FLIGHT - time) / 0.38)
        } else {
            0.
        };
        let prep = if self.flight.is_some() {
            pulse(time, -0.16, 0.16)
        } else {
            0.
        };
        let land = pulse(time, FLIGHT + 0.095, 0.18);
        let bend = 0.092 * prep + 0.118 * land;
        let tilt = self.turn.clamp(-3., 3.) * 0.064;
        let sway = self
            .flight
            .map_or(0., |path| path.side * (TAU * u).sin() * air);
        let root = vec3(
            phase.cos() * 0.023 * (1. - air),
            0.635 - 0.054 * (phase * 2.).cos() * (1. - air) - bend,
            0.,
        );
        let spine = Quat::from_rotation_z(-tilt - 0.23 * sway - 0.033 * phase.cos())
            * Quat::from_rotation_y(0.12 * phase.sin() * (1. - air) - 0.25 * sway)
            * Quat::from_rotation_x(-0.102 - bend * 1.05 + air * (0.13 + 0.27 * (TAU * u).cos()));
        let body = Bone::bind(spine, Vec3::Y * 0.66, root);
        let mut bones = [body; 12];
        let neck = vec3(0.022, 1.71, -0.04);
        let look = Quat::from_rotation_y(-tilt * 1.6 - 0.3 * sway)
            * Quat::from_rotation_x(0.032 * (2. * phase - 0.55).sin() + 0.18 * air - 0.4 * bend);
        bones[1] = Bone::bind(look, neck, body.apply(neck));
        let mut silk = [None; 2];
        for (i, side) in [1., -1.].into_iter().enumerate() {
            let cycle = (phase + i as f32 * PI + PI).rem_euclid(TAU) - PI;
            // Constant speed backward through stance keeps the sole planted.
            // The recovery foot folds up, swings through, then lands heel first.
            let contact = 0.83;
            let t = ((cycle.abs() - contact) / (PI - contact)).clamp(0., 1.);
            let stride = if t > 0. {
                cycle.signum() * (contact * 1.91 / TAU * (1. - ease(t)) + 0.68 * t * (1. - t))
            } else {
                cycle * 1.91 / TAU
            };
            let recovery = (PI * t).sin().powi(2);
            let lift = 0.172 * ease(t) + recovery * if cycle > 0. { 0.202 } else { 0.042 };
            let hip = root + vec3(side * 0.206, 0., 0.);
            let ankle = vec3(side * 0.206, 0.121 + lift, stride);
            let leg = ankle - hip;
            let angle = (-leg.z).atan2(-leg.y);
            let knee = 2. * (leg.length() / 0.54).clamp(0., 1.).acos();
            let hang = side * (TAU * u + 0.55).sin();
            let thigh = (angle + 0.5 * knee) * (1. - air) + air * (0.71 + hang * 0.68);
            let shin = thigh - (knee * (1. - air) + air * (1.32 + hang * 0.43));
            let foot = (-0.45 * ease(t) + recovery * if cycle > 0. { -0.89 } else { 0.33 })
                * (1. - air)
                + air * (shin - 0.39);
            let j = 2 + 3 * i;
            let joint = |y| vec3(side * 0.206, y, 0.);
            bones[j] = Bone::bind(Quat::from_rotation_x(thigh), joint(0.66), hip);
            bones[j + 1] = Bone::bind(
                Quat::from_rotation_x(shin),
                joint(0.39),
                bones[j].apply(joint(0.39)),
            );
            bones[j + 2] = Bone::bind(
                Quat::from_rotation_x(foot),
                joint(0.12),
                bones[j + 1].apply(joint(0.12)),
            );
            // Opposite leg and arm. Lead with the wrist, then let the shoulder
            // carry the weight as the free hand reaches for the next line.
            let shoulder = body.apply(vec3(side * 0.422, 1.515, 0.054));
            let pump = side * (phase - 0.16).sin();
            let mut upper = Quat::from_rotation_z(side * (0.62 + 0.44 * air))
                * Quat::from_rotation_x(-0.36 + 0.73 * pump * (1. - air) - 0.46 * air);
            let mut lower = Quat::from_rotation_z(side * 0.22)
                * Quat::from_rotation_x(0.96 + 0.72 * pump * (1. - air) - 0.6 * air);
            let mut line = None;
            if let Some(path) = self.flight {
                let first = side == path.side;
                let (on, off) = if first {
                    (-0.14, FLIGHT * 0.54)
                } else {
                    (FLIGHT * 0.41, FLIGHT - 0.48)
                };
                let reach = ease((time - on + 0.36) / 0.36) * ease((off + 0.38 - time) / 0.38);
                let anchor = Quat::from_rotation_y(self.yaw)
                    * (path.anchors[usize::from(!first)] - self.feet);
                let d = (anchor - shoulder).normalize_or_zero();
                let out = vec3(side * 0.36, 0., 0.10);
                upper = upper.slerp(
                    Quat::from_rotation_arc(-Vec3::Y, (d + out).normalize()),
                    reach,
                );
                lower = lower.slerp(
                    Quat::from_rotation_arc(-Vec3::Y, (d - out * 0.62).normalize()),
                    reach,
                );
                let span = ((time - on) / 0.125)
                    .min((off - time) / 0.095)
                    .clamp(0., 1.);
                if span > 0. {
                    line = Some((anchor, span));
                }
            }
            let k = 8 + 2 * i;
            bones[k] = Bone {
                rot: upper,
                offset: shoulder,
            };
            let elbow = bones[k].apply(-Vec3::Y * 0.32);
            bones[k + 1] = Bone {
                rot: lower,
                offset: elbow,
            };
            silk[i] = line.map(|(end, span)| (bones[k + 1].apply(-Vec3::Y * 0.272), end, span));
        }
        Pose {
            bones,
            silk,
            rock: 0.075 * (phase * 2. - 0.84).sin() + 0.18 * sway + 0.45 * tilt,
        }
    }
}

const RED: u32 = 0xe81c33;
const BLUE: u32 = 0x1749ab;

fn banana(s: &mut Scene, head: Bone, rock: f32) {
    let rot = head.rot * Quat::from_rotation_y(0.24) * Quat::from_rotation_z(rock);
    let base = head.apply(vec3(0.024, 2.048, -0.07));
    let point = |x: f32| base + rot * vec3(0.314 * x, 0.148 * x * x + 0.027 * x * x * x, 0.);
    // Elliptical curved peel with a lighter inner ridge and a woody stem.
    let ring = |i: i32, k: i32| {
        let x = i as f32 / 6.;
        let r = 0.067 * (1. - 0.72 * x.powi(4));
        let a = TAU * k as f32 / 9.;
        point(x)
            + rot * vec3(-(0.94 * x + 0.26 * x * x), 1., 0.).normalize() * r * a.cos()
            + rot * Vec3::Z * (a.sin() * r * 0.86)
    };
    for i in -6..6 {
        for k in 0..9 {
            let color = match k {
                0 | 8 => 0xfff49a,
                1 | 7 => 0xffdf26,
                2 | 6 => 0xffc008,
                3 | 5 => 0xf5a50c,
                _ => 0xcc7913,
            };
            s.quad(
                [
                    ring(i, k),
                    ring(i, k + 1),
                    ring(i + 1, k + 1),
                    ring(i + 1, k),
                ],
                c(color),
                10.,
            );
        }
    }
    let tip = point(1.) + rot * vec3(0.043, 0.085, 0.);
    s.rod(point(1.), tip, 0.026, 0.02, 0xa4ac28, 8);
    s.ball(tip, Vec3::splat(0.023), 0x513015);
    s.ball(point(-1.), Vec3::splat(0.024), 0x643918);
}

// Round the shoulder into the elbow. Alternating dark meridians and
// narrow hoops carry the print's web pattern onto the moving sleeve.
fn sleeve(s: &mut Scene, arm: Bone, fore: Bone, detail: bool) {
    let profile: [(f32, f32); 13] = [
        (-0.137, 0.001),
        (-0.10, 0.091),
        (-0.054, 0.139),
        (-0.049, 0.141),
        (0., 0.156),
        (0.034, 0.155),
        (0.04, 0.155),
        (0.112, 0.14),
        (0.118, 0.139),
        (0.177, 0.129),
        (0.222, 0.12),
        (0.29, 0.095),
        (0.325, 0.09),
    ];
    let unit = |u: f32| vec3((TAU * u).cos(), 0., (TAU * u).sin());
    let ring = |u: f32, i: usize| {
        let (h, r) = profile[i];
        let slope = if i == 0 {
            -1.56
        } else if i + 1 == profile.len() {
            0.13
        } else {
            let (a, b) = profile[i - 1];
            let (c, d) = profile[i + 1];
            (b - d).atan2(c - a)
        };
        let axis = unit(u);
        (
            arm.apply(axis * r - Vec3::Y * h),
            arm.rot * (axis * slope.cos() - Vec3::Y * slope.sin()),
        )
    };
    let dark = 0x341428;
    let n = if detail { 24 } else { 12 };
    for j in 0..n {
        let angle = |k: i32| {
            if detail {
                (k / 3) as f32 / 8. + [0., 0.007, 0.066][(k % 3) as usize]
            } else {
                k as f32 / n as f32
            }
        };
        let (a, b) = (angle(j), angle(j + 1));
        for i in 0..profile.len() - 1 {
            let color = if i >= 9 {
                BLUE
            } else if detail && (j % 3 == 0 || matches!(i, 2 | 5 | 7)) {
                dark
            } else {
                RED
            };
            let q = [ring(a, i), ring(b, i), ring(b, i + 1), ring(a, i + 1)];
            s.emit_quad(q.map(|p| p.0), c(color), 10., q.map(|p| p.1));
        }
    }
    s.ball(fore.offset, Vec3::splat(0.10), BLUE);
    s.rod(
        fore.offset,
        fore.apply(-Vec3::Y * 0.119),
        0.095,
        0.069,
        RED,
        12,
    );
    s.rod(
        fore.apply(-Vec3::Y * 0.081),
        fore.apply(-Vec3::Y * 0.087),
        0.079,
        0.078,
        dark,
        12,
    );
}

impl Runner {
    pub(super) fn draw(&self, s: &mut Scene, cam: &Camera3D) {
        let dist = self.feet.distance_squared(cam.position);
        if dist > 90. * 90. || !s.needs_walker(self.feet) {
            return;
        }
        let level = if dist < 9. * 9. {
            0
        } else if dist < 27. * 27. {
            1
        } else {
            2
        };
        let mesh = &levels()[level];
        let pose = self.pose();
        let old = (s.origin, s.yaw);
        s.origin = self.feet;
        s.yaw = self.yaw;
        // Skin once per unique vertex, not for each corner of every face.
        let palette = [RED, BLUE, 0x151425, 0xf9ffff].map(c);
        let mut transformed = self.skin.borrow_mut();
        transformed.clear();
        transformed.extend(mesh.vertices.iter().map(|v| {
            let a = pose.bones[v.a];
            let b = pose.bones[v.b];
            let p = a.apply(v.p);
            let n = a.rot * v.n;
            if v.a == v.b {
                (p, n)
            } else {
                (
                    p.lerp(b.apply(v.p), v.weight),
                    n.lerp(b.rot * v.n, v.weight).normalize_or_zero(),
                )
            }
        }));
        for &(face, paint) in &mesh.faces {
            let corners = face.map(|i| transformed[i as usize]);
            s.emit_quad(
                corners.map(|v| v.0),
                palette[paint as usize],
                10.,
                corners.map(|v| v.1),
            );
        }
        for i in [8, 10] {
            let arm = pose.bones[i];
            sleeve(s, arm, pose.bones[i + 1], level == 0);
        }
        banana(s, pose.bones[1], pose.rock);
        for (a, b, span) in pose.silk.into_iter().flatten() {
            let end = a.lerp(b, span);
            let mut last = a;
            for k in 1..=9 {
                let t = k as f32 / 9.;
                let p = a.lerp(end, t) - Vec3::Y * (0.13 + 0.54 * (1. - span)) * (PI * t).sin();
                let width = (0.013 + 0.00044 * dist.sqrt()).min(0.038);
                s.rod(last, p, width, width, 0xe6f6ff, 5);
                last = p;
            }
            if span == 1. {
                s.ball(b, Vec3::splat(0.099), 0xffffff);
            }
        }
        (s.origin, s.yaw) = old;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rig_and_grounded_stride() {
        let mut count = usize::MAX;
        for mesh in levels() {
            assert!(mesh.faces.len() < count);
            count = mesh.faces.len();
            for &(face, k) in &mesh.faces {
                assert!(k < 4);
                for j in face {
                    let v = &mesh.vertices[j as usize];
                    assert!(v.a < 12 && v.b < 12 && v.p.is_finite() && v.n.is_finite());
                }
            }
        }
        let g = Game::default();
        let mut mj = Runner::spawn(&Scene::stage(), &g.props, 7);
        // A planted ankle advances through model space at exactly the
        // inverse speed of the actor. The other foot passes above ground.
        for i in -6..=6 {
            mj.phase = i as f32 * 0.1;
            let pose = mj.pose();
            let toe = pose.bones[4].apply(vec3(0.206, 0., 0.));
            assert!(toe.y.abs() < 0.006 && (toe.z - mj.phase * 1.91 / TAU).abs() < 0.001);
            assert!(pose.bones[7].apply(vec3(-0.206, 0., 0.)).y > 0.08);
        }
        let mut last = None;
        for i in 0..=120 {
            mj.phase = i as f32 * TAU / 120.;
            let pose = mj.pose();
            let p = pose.bones[4].apply(vec3(0.206, 0., -0.155));
            if let Some(before) = last {
                assert!(p.distance(before) < 0.042);
            }
            assert!(p.y > -0.012);
            last = Some(p);
        }
    }

    #[test]
    fn transfer_is_continuous_and_anchored_to_the_wrists() {
        let g = Game::default();
        let mut m = Runner::spawn(&Scene::stage(), &g.props, 1);
        let path = Swing {
            start: Vec2::ZERO,
            axis: dir(0.),
            side: 1.,
            anchors: [vec3(11., 17., -8.), vec3(-13., 14., -16.)],
            low: 0.,
            end: 0.12,
        };
        m.flight = Some(path);
        m.feet = path.point(0.);
        m.yaw = 0.;
        m.clock = 0.;
        let mut last = m.feet;
        let mut crossed = false;
        for k in 1..=240 {
            let t = k as f32 / 240.;
            m.clock = t * FLIGHT;
            m.feet = path.point(t);
            assert!(m.feet.distance(last) < 0.23 && m.feet.y >= 0.);
            last = m.feet;
            let pose = m.pose();
            assert!(
                pose.bones
                    .iter()
                    .all(|b| b.rot.is_finite() && b.offset.is_finite())
            );
            crossed |= pose.silk.iter().all(Option::is_some);
            for (i, line) in pose.silk.iter().enumerate() {
                if let Some((a, b, k)) = *line {
                    assert!(a.distance(pose.bones[9 + 2 * i].offset) < 0.28);
                    assert!((m.feet + b).distance(path.anchors[i]) < 0.001 && k > 0. && k <= 1.);
                }
            }
        }
        assert!(crossed && m.pose().silk.iter().all(Option::is_none));
        assert!(m.feet.distance(vec3(0., 0.12, -TRAVEL)) < 0.001);
    }

    #[test]
    fn one_roaming_mj_per_round_and_clear_landings() {
        let s = world();
        let mut g = Game::default();
        let mut started = 0;
        let mut landed = 0;
        let mut repeat = 0;
        let mut seen = std::collections::HashSet::new();
        for seed in 0..32 {
            let mut m = Runner::spawn(&s, &g.props, seed);
            started += usize::from(m.flight.is_some());
            seen.insert((m.feet.x as i32, m.feet.z as i32));
            assert!(free(&s, &g.props, m.feet.xz(), &mut m.fixtures));
            if seed < 10 {
                let mut distance = 0.;
                let mut flights = 0;
                for _ in 0..1500 {
                    let before = m.feet;
                    let air = m.flight.is_some();
                    m.step(&s, &g.props, 1. / 25.);
                    assert!(m.feet.is_finite() && before.distance(m.feet) < 0.86);
                    distance += before.distance(m.feet);
                    if air && m.flight.is_none() {
                        assert!(free(&s, &g.props, m.feet.xz(), &mut m.fixtures));
                        flights += 1;
                    }
                }
                println!("Run {seed}: {flights} crossings, {distance:.0} m");
                assert!(distance > 100.);
                landed += usize::from(flights > 0);
                repeat += usize::from(flights > 1);
            }
            g.mj = Some(m);
            let here = g.mj.as_ref().unwrap().feet;
            g.update_mj(&s, 1. / 60.);
            assert!(g.mj.as_ref().unwrap().feet.distance(here) < 0.3);
        }
        println!(
            "started={started} landed={landed} repeated={repeat} unique={}",
            seen.len()
        );
        assert!(started >= 10 && landed >= 4 && seen.len() >= 24);
        g.reset_round(false);
        assert!(g.mj.is_none());
    }
}
