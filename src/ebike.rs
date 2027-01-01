//! Step-through campus e-bike. Model coordinates are metres, forward is -Z.
use super::*;
mod bars;
pub(crate) use bars::Bars;

pub const RADIUS: f32 = 0.224;
pub const REACH: f32 = 0.528;
pub const GRIP_HEIGHT: f32 = 1.104;

#[derive(Clone, Copy, Default)]
pub struct Rider {
    pub bars: f32,
    pub controls: Bars,
    pub pedals: Option<f32>,
    lift: f32,
    tilt: f32,
    roll: f32,
    support: f32,
    sole_height: f32,
}

impl Rider {
    pub fn new(s: &street::Suspension) -> Self {
        Self {
            bars: s.bars(),
            controls: Bars::Personal,
            pedals: None,
            lift: (s.rider_lift - s.lift + s.seat_lift).clamp(-0.026, 0.045),
            roll: 0.,
            support: 0.,
            sole_height: 0.,
            tilt: s.rider_pitch - s.pitch - 0.08 * s.brake + s.head_pitch
                - s.road_pitch.unwrap_or_default(),
        }
    }

    pub fn for_game(g: &Game) -> Self {
        let support = g.motion.crash.support(g.velocity.length());
        let s = &g.suspension;
        // Compensate the local pose for suspension lift and bank. The body
        // origin is 45 mm below the frame and the sole 144 mm below the ankle.
        let sole_height = if support != 0. {
            let reach = support.signum() * 0.32;
            let foot = g.p + dir(g.face).perp() * reach;
            0.189
                + (traversal::vehicle_ground(foot) - g.h + street::ground(foot)
                    - s.lift
                    - s.road_lift
                    - reach * (s.roll - s.lean).sin())
                .clamp(-0.05, 0.08)
        } else {
            0.
        };
        Self {
            support,
            sole_height,
            controls: Bars::for_game(g),
            pedals: g
                .borrowed
                .is_some_and(life::parking::Bike::pedal)
                .then_some(g.suspension.spin * 0.28),
            ..Self::new(&g.suspension)
        }
        .bracing(g.motion.crash.lean(g.face))
    }
    pub(crate) fn brace_foot(self, ankle: Vec3, side: f32) -> Vec3 {
        let t = (side * self.support).max(0.);
        if t == 0. {
            return ankle;
        }
        // Sweep out past the crank/footboard before lowering the shoe.
        let to = vec3(side * 0.32, self.sole_height, -0.025);
        let swing = traversal::ease(t * 1.65);
        let lower = traversal::ease((t - 0.28) / 0.72);
        let mut foot = ankle.lerp(to, swing);
        foot.y = ankle.y + (to.y - ankle.y) * lower + 0.045 * (PI * t).sin();
        foot
    }
    // Shoulder and chest share the same rotation. The hands stay on the
    // grips while the arms absorb the change in reach.
    pub fn bracing(mut self, lean: Vec2) -> Self {
        self.tilt -= lean.x * 0.24;
        self.roll -= lean.y * 0.31;
        self
    }
    pub fn body_point(self, point: Vec3) -> Vec3 {
        let pivot = Vec3::Y * 0.878;
        pivot
            + Quat::from_rotation_z(self.roll) * Quat::from_rotation_x(self.tilt) * (point - pivot)
            + Vec3::Y * self.lift
    }

    pub fn torso(self, s: &mut Scene, mark: street::Mark, yaw: f32) {
        let pivot = s.origin + Vec3::Y * 0.878;
        let rotation = Quat::from_axis_angle(xyz(-dir(yaw), 0.), self.roll)
            * Quat::from_axis_angle(xyz(dir(yaw).perp(), 0.), self.tilt);
        street::pose(s, mark, pivot, rotation, Vec3::Y * self.lift);
    }
}
const PAINT: u32 = 0x88c9c0;
const IVORY: u32 = 0xf2efdf;
const BLACK: u32 = 0x1d252b;
const TRIM: u32 = 0x455157;
const METAL: u32 = 0xb7c6c9;
const LED: u32 = 0x79fff0;
const SHELL: f32 = 31.;
const LIGHT: f32 = 32.;
const MIRROR: f32 = 33.;

// Stacked rounded rectangles. The same construction makes the apron,
// saddle, headlight surround and the recessed, tilted instrument glass.
#[derive(Clone, Copy)]
pub(crate) struct Panel {
    center: Vec3,
    right: Vec3,
    up: Vec3,
}
impl Panel {
    pub(crate) fn new(center: Vec3, up: Vec3) -> Self {
        Self {
            center,
            right: Vec3::X,
            up: up.normalize(),
        }
    }
    fn point(self, q: Vec2, depth: f32) -> Vec3 {
        self.center + self.right * q.x + self.up * q.y + self.right.cross(self.up) * depth
    }
    fn outline(size: Vec2, r: f32, i: usize) -> Vec2 {
        let corner = (i % 24) / 6;
        let a = (corner as f32 + (i % 6) as f32 / 5.) * PI * 0.5;
        let sign = [pt(1., 1.), pt(-1., 1.), pt(-1., -1.), pt(1., -1.)][corner];
        (size * 0.5 - Vec2::splat(r)) * sign + Vec2::from_angle(a) * r
    }
    // Interpolate normals across the curved shoulder of a large painted
    // fairing. Leave gaskets, display surrounds and inset plates sharp.
    pub(crate) fn fairing(self, s: &mut Scene, rings: &[(f32, f32, f32, f32, u32)]) {
        let up = self.right.cross(self.up);
        let mut prev = [(Vec3::ZERO, Vec3::Y); 24];
        let at = |j: usize, i| {
            let (z, w, h, r, _) = rings[j];
            self.point(Self::outline(pt(w, h), r, i), z)
        };
        for (j, &(z, _, _, _, tint)) in rings.iter().enumerate() {
            let ring = std::array::from_fn::<_, 24, _>(|i| {
                let angle = ((i / 6) as f32 + (i % 6) as f32 / 5.) * PI * 0.5;
                let radial = self.right * angle.cos() + self.up * angle.sin();
                let t = at((j + 1).min(rings.len() - 1), i) - at(j.saturating_sub(1), i);
                let n = if j + 1 == rings.len() {
                    up
                } else {
                    (radial * t.dot(up) - up * t.dot(radial)).normalize_or_zero()
                };
                (at(j, i), n)
            });
            for i in 0..24 {
                let next = (i + 1) % 24;
                if j > 0 {
                    let q = [prev[i], prev[next], ring[next], ring[i]];
                    s.emit_quad(q.map(|v| v.0), c(tint), SHELL, q.map(|v| v.1));
                }
                if j + 1 == rings.len() {
                    let mid = self.point(Vec2::ZERO, z);
                    s.emit_quad([mid, ring[i].0, ring[next].0, mid], c(tint), SHELL, [up; 4]);
                }
            }
            prev = ring;
        }
    }

    // Depth, width, height, corner radius and colour of each moulding.
    pub(crate) fn shell(self, s: &mut Scene, rings: &[(f32, f32, f32, f32, u32)]) {
        for (j, &(z, w, h, r, tint)) in rings.iter().enumerate() {
            let at = |i| self.point(Self::outline(pt(w, h), r, i), z);
            for i in 0..24 {
                if j > 0 {
                    let (d, a, b, k, _) = rings[j - 1];
                    let prev = |i| self.point(Self::outline(pt(a, b), k, i), d);
                    s.quad([prev(i), prev(i + 1), at(i + 1), at(i)], c(tint), SHELL);
                }
                if j == 0 || j + 1 == rings.len() {
                    let mid = self.point(Vec2::ZERO, z);
                    s.quad([mid, at(i), at(i + 1), mid], c(tint), SHELL);
                }
            }
        }
    }
    pub(crate) fn led(self, s: &mut Scene, a: Vec2, b: Vec2, width: f32, color: u32) {
        let d = (b - a).normalize().perp() * (width * 0.5);
        s.quad(
            [a - d, b - d, b + d, a + d].map(|p| self.point(p, 0.)),
            c(color),
            LIGHT,
        );
    }
}

fn wheel(s: &mut Scene, front: bool, suspension: &street::Suspension) {
    let spin = suspension.spin;
    let hub = vec3(
        0.,
        RADIUS + 0.022 + suspension.travel(front),
        if front { -0.59 } else { 0.59 },
    );
    let radial = |a: f32| vec3(0., a.sin(), a.cos());
    let profile = [
        (-0.027, 0.132, METAL),
        (-0.035, 0.145, METAL),
        (-0.05, 0.178, 0x26292b),
        (-0.043, 0.208, 0x202429),
        (-0.024, RADIUS, 0x303235),
        (0.024, RADIUS, 0x222529),
        (0.043, 0.208, 0x303235),
        (0.05, 0.178, 0x202429),
        (0.035, 0.145, 0x26292b),
        (0.027, 0.132, METAL),
    ];
    for i in 0..32 {
        let a = spin + TAU * i as f32 / 32.;
        let (u, v) = (radial(a), radial(a + TAU / 32.));
        let rim = |p: (f32, f32, u32), dir| hub + Vec3::X * p.0 + dir * p.1;
        for pair in profile.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            s.face([rim(p, u), rim(p, v), rim(q, v), rim(q, u)], c(q.2));
        }
        if i % 4 == 0 {
            s.rod(
                hub + u * 0.035,
                hub + radial(a + 0.21) * 0.139,
                0.016,
                0.009,
                TRIM,
                6,
            );
        }
    }
    let motor = if front { 0.059 } else { 0.119 };
    s.rod(
        hub - Vec3::X * 0.04,
        hub + Vec3::X * 0.04,
        motor,
        motor,
        TRIM,
        20,
    );
    for side in [-1., 1.] {
        let x = Vec3::X * side;
        let disk = hub + x * 0.041;
        for i in 0..20 {
            let v = |j| disk + radial(TAU * j as f32 / 20.) * motor;
            s.face(
                [disk, v(i), v(i + 1), disk],
                c(if front { METAL } else { BLACK }),
            );
        }
        s.rod(disk, hub + x * 0.081, 0.024, 0.017, METAL, 8);
        let top = if front {
            vec3(side * 0.067, 0.676, -0.501)
        } else {
            vec3(side * 0.118, 0.61, 0.46)
        };
        let base = hub + x * 0.067;
        s.rod(base, top, 0.022, 0.016, METAL, 9);
        s.rod(base, base.lerp(top, 0.55), 0.031, 0.028, BLACK, 10);
        if !front {
            s.rod(base, vec3(side * 0.09, 0.23, 0.04), 0.036, 0.046, TRIM, 9);
            for i in 0..7 {
                let p = base.lerp(top, 0.52 + i as f32 * 0.052);
                s.rod(p, p + Vec3::Y * 0.01, 0.032, 0.032, BLACK, 8);
            }
        }
    }
    // Mudguard follows the tyre, with a rolled lip on each side.
    let guard = |i: i32, x: f32| {
        hub + radial(0.12 + i as f32 * 0.138) * (0.261 - x.abs() * 0.28) + Vec3::X * x
    };
    for i in 0..21 {
        for side in [-1., 1.] {
            let x = 0.069 * side;
            s.quad(
                [guard(i, 0.), guard(i, x), guard(i + 1, x), guard(i + 1, 0.)],
                c(if front { PAINT } else { BLACK }),
                SHELL,
            );
        }
    }
}

fn body(s: &mut Scene, g: &Game) {
    let floor = |y, z| Panel::new(vec3(0., y, z), -Vec3::Z);
    // Low under-floor battery, rubber mat and ribbed footrests.
    floor(0., -0.14).shell(
        s,
        &[
            (0.13, 0.29, 0.62, 0.09, BLACK),
            (0.16, 0.383, 0.69, 0.098, PAINT),
            (0.234, 0.389, 0.69, 0.09, PAINT),
            (0.246, 0.366, 0.68, 0.08, TRIM),
        ],
    );
    for i in -5..=5 {
        s.cube(i as f32 * 0.029, 0.249, -0.17, 0.009, 0.006, 0.397, BLACK);
    }
    // Rear body and two-up vinyl saddle.
    floor(0., 0.32).shell(
        s,
        &[
            (0.25, 0.199, 0.56, 0.09, BLACK),
            (0.47, 0.31, 0.68, 0.13, TRIM),
            (0.518, 0.352, 0.725, 0.128, PAINT),
            (0.64, 0.39, 0.782, 0.155, PAINT),
            (0.676, 0.37, 0.762, 0.146, IVORY),
            (0.69, 0.348, 0.71, 0.135, BLACK),
        ],
    );
    floor(0., 0.275).shell(
        s,
        &[
            (0.682, 0.325, 0.758, 0.145, BLACK),
            (0.739, 0.354, 0.793, 0.159, 0x392e29),
            (0.745, 0.354, 0.794, 0.159, 0xc9a079),
            (0.78, 0.339, 0.783, 0.165, 0x68493a),
            (0.808, 0.282, 0.724, 0.14, 0x755444),
        ],
    );
    for k in [-1., 1.] {
        s.rod(
            vec3(k * 0.157, 0.61, 0.47),
            vec3(k * 0.102, 0.902, 0.684),
            0.014,
            0.012,
            METAL,
            8,
        );
        s.rod(
            vec3(k * 0.187, 0.651, 0.305),
            vec3(k * 0.176, 0.708, 0.655),
            0.013,
            0.015,
            METAL,
            8,
        );
        s.cube(k * 0.132, 0.562, 0.674, 0.05, 0.045, 0.042, 0xffae34);
    }
    Panel::new(vec3(0., 0.904, 0.664), Vec3::Y).shell(
        s,
        &[
            (-0.038, 0.29, 0.132, 0.048, 0x654638),
            (0.001, 0.32, 0.162, 0.064, BLACK),
            (0.033, 0.287, 0.133, 0.051, PAINT),
        ],
    );
    let tail = Panel::new(vec3(0., 0.594, 0.711), Vec3::Y);
    tail.shell(
        s,
        &[
            (-0.026, 0.222, 0.088, 0.038, BLACK),
            (0.012, 0.201, 0.066, 0.03, 0xa62025),
        ],
    );
    let tail = Panel {
        center: tail.center + Vec3::Z * 0.014,
        ..tail
    };
    tail.led(
        s,
        pt(-0.084, 0.),
        pt(0.084, 0.),
        0.029,
        if g.suspension.lever > 0.1 {
            0xff5835
        } else {
            0xd52726
        },
    );
    s.rod(
        vec3(0., 0.532, 0.663),
        vec3(0., 0.415, 0.815),
        0.035,
        0.029,
        BLACK,
        8,
    );
    s.cube(0., 0.414, 0.827, 0.198, 0.112, 0.015, 0x218860);
    for (i, value) in [5, 6, 8, 8, 9].into_iter().enumerate() {
        let plate = Panel {
            center: vec3((i as f32 - 2.) * 0.036, 0.414, 0.837),
            right: Vec3::X * 0.67,
            up: Vec3::Y * 0.9,
        };
        digit(s, plate, 0., value);
    }
    // Leg shield, steering neck, and a small utility hook on the inside.
    let shield = Panel::new(vec3(0., 0.592, -0.446), vec3(0., 1., -0.168));
    shield.shell(
        s,
        &[
            (-0.129, 0.265, 0.475, 0.122, IVORY),
            (-0.083, 0.348, 0.677, 0.149, PAINT),
            (-0.017, 0.397, 0.724, 0.156, PAINT),
            (0.003, 0.384, 0.709, 0.149, IVORY),
            (0.026, 0.351, 0.68, 0.146, TRIM),
            (0.051, 0.197, 0.577, 0.074, BLACK),
        ],
    );
    s.rod(
        vec3(0., 0.82, -0.52),
        vec3(0., GRIP_HEIGHT, -REACH),
        0.074,
        0.052,
        TRIM,
        12,
    );
    s.cube(0., 0.715, -0.401, 0.04, 0.069, 0.047, 0x262930);
    s.cube(0., 0.687, -0.365, 0.038, 0.04, 0.054, 0x3b4045);
    // Front utility basket and mounting bracket.
    s.cube(0., 0.683, -0.661, 0.092, 0.054, 0.26, BLACK);
    s.cube(0., 0.723, -0.762, 0.336, 0.018, 0.247, BLACK);
    for k in [-1., 1.] {
        s.cube(0., 0.911, -0.762 + k * 0.135, 0.369, 0.013, 0.012, BLACK);
        s.cube(k * 0.18, 0.911, -0.762, 0.012, 0.013, 0.273, BLACK);
        for i in -5..=5 {
            let p = vec3(i as f32 * 0.032, 0.72, -0.762 + k * 0.118);
            s.rod(p, p + vec3(0., 0.19, k * 0.017), 0.003, 0.003, BLACK, 5);
        }
        for i in -4..=4 {
            let p = vec3(k * 0.164, 0.72, -0.762 + i as f32 * 0.029);
            s.rod(p, p + vec3(k * 0.016, 0.19, 0.), 0.003, 0.003, BLACK, 5);
        }
    }
}

// Seven-segment numerals set into the actual moving LCD face.
const SEGMENTS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
fn speed_kmh(v: Vec2) -> usize {
    (3.6 * v.length()).round().clamp(0., 99.) as usize
}
fn digit(s: &mut Scene, lcd: Panel, x: f32, value: usize) {
    let point = |a: f32, b: f32| pt(x + a * 0.016 + b * 0.003, b * 0.031 - 0.004);
    let segments = [
        ((-1., 1.), (1., 1.)),
        ((1., 1.), (1., 0.)),
        ((1., 0.), (1., -1.)),
        ((-1., -1.), (1., -1.)),
        ((-1., -1.), (-1., 0.)),
        ((-1., 0.), (-1., 1.)),
        ((-1., 0.), (1., 0.)),
    ];
    for (i, ((x1, y1), (x2, y2))) in segments.into_iter().enumerate() {
        let a = point(x1, y1);
        let b = point(x2, y2);
        let d = (b - a).normalize();
        let u = d * 0.0042;
        let v = u.perp();
        let tint = if SEGMENTS[value] & (1 << i) != 0 {
            0xebffff
        } else {
            0x172832
        };
        let end = a + u * 0.26;
        let tip = b - u * 0.26;
        let quad = |q: [Vec2; 4]| q.map(|p| lcd.point(p, 0.));
        s.quad(quad([end, end + u + v, tip - u + v, tip]), c(tint), LIGHT);
        s.quad(quad([end, end + u - v, tip - u - v, tip]), c(tint), LIGHT);
    }
}

fn cluster(s: &mut Scene, g: &Game) {
    let glass = Panel::new(vec3(0., 0.035, 0.024), vec3(0., 0.62, -0.785));
    glass.shell(
        s,
        &[
            (-0.131, 0.207, 0.107, 0.05, PAINT),
            (-0.079, 0.319, 0.185, 0.081, PAINT),
            (-0.035, 0.341, 0.189, 0.091, 0x9bddcf),
            (-0.015, 0.316, 0.174, 0.079, IVORY),
            (-0.010, 0.286, 0.149, 0.064, 0x46545a),
            (-0.007, 0.278, 0.141, 0.062, 0xbad1ce),
            (-0.005, 0.268, 0.131, 0.059, 0x101820),
        ],
    );
    let lcd = glass;
    let v = speed_kmh(g.velocity);
    digit(s, lcd, -0.026, v / 10);
    digit(s, lcd, 0.025, v % 10);

    // Speed arc with a dark unlit track, calibrated to 54 km/h.
    for i in 0..27 {
        let a = (i as f32 - 13.) / 13.;
        let p = pt(a * 0.099, 0.042 - 0.016 * a * a * a * a);
        let on = if i >= 23 { 0xffb451 } else { LED };
        lcd.led(
            s,
            p,
            p + pt(a * 0.0035, 0.008),
            0.0053,
            if i * 2 < v { on } else { 0x324554 },
        );
    }

    // km/h is built with strokes so it stays legible independently of the HUD.
    let unit = |a: f32, b: f32| pt(0.058 + a * 0.0025, -0.022 + b * 0.0025);
    for (a, b, x, y) in [
        (0., 0., 0., 6.),
        (0., 1.8, 3., 4.),
        (1., 2.6, 3., 0.),
        (4.5, 0., 4.5, 4.),
        (4.5, 4., 9.5, 4.),
        (7., 4., 7., 0.),
        (9.5, 4., 9.5, 0.),
        (11., -0.6, 13.5, 6.7),
        (15., 0., 15., 6.),
        (15., 4., 18., 4.),
        (18., 4., 18., 0.),
    ] {
        lcd.led(s, unit(a, b), unit(x, y), 0.0023, 0xe4faff);
    }
    // Low-beam telltale and the brake warning.
    for j in -1..=1 {
        let p = pt(-0.105, 0.006 + j as f32 * 0.005);
        lcd.led(s, p, p + pt(0.011, 0.002), 0.0025, LED);
    }
    lcd.led(s, pt(-0.089, -0.001), pt(-0.089, 0.016), 0.0028, LED);
    for i in 0..10 {
        let f = |k| {
            pt(-0.089, 0.0075) + Vec2::from_angle(PI * (k as f32 / 10. - 0.5)) * pt(0.015, 0.008)
        };
        lcd.led(s, f(i), f(i + 1), 0.0027, LED);
    }
    let warning = if g.suspension.lever > 0.1 {
        0xff5a39
    } else {
        0x34414a
    };
    let lamp = pt(-0.087, -0.021);
    for i in 0..16 {
        let f = |k| lamp + Vec2::from_angle(TAU * k as f32 / 16.) * 0.011;
        lcd.led(s, f(i), f(i + 1), 0.0025, warning);
    }
    lcd.led(
        s,
        lamp + pt(0., 0.006),
        lamp - pt(0., 0.001),
        0.003,
        warning,
    );
    lcd.led(
        s,
        lamp - pt(0., 0.003),
        lamp - pt(0., 0.006),
        0.003,
        warning,
    );
    let power = g.suspension.throttle;
    for i in 0..12 {
        let p = pt(-0.040 + i as f32 * 0.007, -0.050);
        lcd.led(
            s,
            p,
            p + pt(0.005, 0.),
            0.003,
            if (i as f32 + 0.5) < 12. * power {
                LED
            } else {
                0x354b55
            },
        );
    }
}

fn mirror(s: &mut Scene, k: f32, close: bool) {
    let pivot = vec3(k * 0.197, 0.018, -0.032);
    let joint = vec3(k * 0.223, 0.117, -0.053);
    let center = vec3(k * 0.386, 0.203, -0.068);
    s.rod(pivot, joint, 0.009, 0.007, BLACK, 10);
    s.rod(pivot, pivot.lerp(joint, 0.43), 0.016, 0.011, TRIM, 10);
    s.rod(
        joint,
        center + vec3(-k * 0.034, -0.032, -0.034),
        0.007,
        0.008,
        BLACK,
        10,
    );
    s.ball(joint, Vec3::splat(0.008), BLACK);
    let rot = Quat::from_rotation_y(-k * 0.34)
        * Quat::from_rotation_x(-0.14)
        * Quat::from_rotation_z(k * 0.11);
    let frame = Panel {
        center,
        right: rot * Vec3::X,
        up: rot * Vec3::Y,
    };
    frame.shell(
        s,
        &[
            (-0.037, 0.102, 0.069, 0.032, PAINT),
            (-0.02, 0.162, 0.111, 0.049, PAINT),
            (-0.013, 0.171, 0.116, 0.054, BLACK),
            (-0.004, 0.166, 0.111, 0.052, BLACK),
            (-0.002, 0.154, 0.098, 0.045, TRIM),
        ],
    );
    if close {
        for i in 0..24 {
            let p = |n| Panel::outline(pt(0.15, 0.094), 0.044, n);
            let coords = [Vec2::ZERO, p(i), p(i + 1), Vec2::ZERO];
            s.quad(coords.map(|q| frame.point(q, 0.)), WHITE, MIRROR);
            let m = s.parts.last_mut().unwrap();
            for (v, q) in m.vertices.iter_mut().rev().zip(coords.into_iter().rev()) {
                // Mirror horizontally and sample different parts of one panorama.
                v.uv = pt(0.5 - k * 0.204 - q.x * 2.52, 0.5 + q.y * 6.9);
            }
        }
    }
}

fn controls(s: &mut Scene, k: f32, brake: f32) {
    let x = Vec3::X * k;
    s.rod(x * 0.096, x * 0.211, 0.026, 0.017, TRIM, 14);
    s.rod(x * 0.173, x * 0.228, 0.047, 0.044, BLACK, 16);
    s.rod(x * 0.224, x * 0.232, 0.038, 0.038, METAL, 16);
    s.rod(x * 0.232, x * 0.363, 0.022, 0.025, BLACK, 16);
    for j in 0..12 {
        let a = x * (0.234 + j as f32 * 0.011);
        s.rod(a, a + x * 0.004, 0.025, 0.025, 0x363f44, 12);
    }
    s.ball(x * 0.365, vec3(0.012, 0.026, 0.026), BLACK);
    // Thumb switches, high beam and motor cut-out.
    for j in [-1., 1.] {
        let tint = match (k > 0., j > 0.) {
            (true, true) => 0xe74b39,
            (false, false) => 0xf0ae35,
            _ => 0x596469,
        };
        s.cube(0.20 * k, 0.017 * j, 0.042, 0.036, 0.018, 0.012, tint);
        s.cube(0.20 * k, 0.017 * j, 0.049, 0.012, 0.003, 0.002, IVORY);
    }
    let [base, mid, tip] = Bars::Personal.lever(k, brake);
    s.rod(x * 0.196, base, 0.021, 0.014, BLACK, 10);
    s.rod(base, mid, 0.012, 0.008, METAL, 9);
    s.rod(mid, tip, 0.009, 0.006, METAL, 9);
    s.ball(tip, Vec3::splat(0.011), METAL);
}

pub fn draw(s: &mut Scene, g: &Game, close: bool) {
    let y = if !close && g.vehicle_action_active() {
        g.h
    } else {
        0.
    };
    if let Some(bike) = g.borrowed {
        life::cycles::borrowed(s, g, bike, y, close);
        return;
    }
    s.origin = xyz(g.p, y);
    s.yaw = g.face;
    body(s, g);
    wheel(s, false, &g.suspension);
    let steer = g.suspension.bars();
    let pivot = g.p + dir(g.face) * REACH;
    s.yaw += steer;
    s.origin = xyz(pivot - dir(s.yaw) * REACH, y);
    wheel(s, true, &g.suspension);
    Bars::Personal.attach(s, g, y);
    for k in [-1., 1.] {
        controls(s, k, g.suspension.lever);
        mirror(s, k, close);
    }
    cluster(s, g);
    // Rounded LED headlamp on the front of the steering cowl.
    let lamp = Panel::new(vec3(0., -0.069, -0.108), -Vec3::Y);
    lamp.shell(
        s,
        &[
            (-0.074, 0.244, 0.145, 0.07, PAINT),
            (-0.014, 0.221, 0.121, 0.057, IVORY),
            (-0.009, 0.183, 0.098, 0.046, BLACK),
            (-0.004, 0.159, 0.068, 0.032, METAL),
        ],
    );
    lamp.led(s, pt(-0.062, 0.), pt(0.062, 0.), 0.034, 0xfffae2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bracing_places_one_sole_on_ground_and_leaves_the_other_on_the_pedal() {
        for side in [-1., 1.] {
            let rider = Rider {
                support: side,
                sole_height: 0.189,
                ..Default::default()
            };
            for phase in [0., 1., PI] {
                let foot = life::cycles::pedal(phase, side) + vec3(0., 0.121, 0.056);
                let down = rider.brace_foot(foot, side);
                assert!((down.y - 0.045 - 0.144).abs() < 1e-5);
                assert!(down.x * side > 0.30);
                assert_eq!(rider.brace_foot(foot, -side), foot);
                assert!(down.distance(vec3(0.094 * side, 0.878, 0.)) < 0.822);
            }
        }
    }

    #[test]
    fn dashboard_uses_actual_speed_in_any_direction() {
        assert_eq!(speed_kmh(Vec2::ZERO), 0);
        assert_eq!(speed_kmh(pt(-3., 4.)), 18);
        assert_eq!(speed_kmh(pt(0., -9.5)), 34);
        assert_eq!(speed_kmh(pt(14.25, 0.)), 51);
        assert_eq!(speed_kmh(pt(40., 0.)), 99);
    }

    #[test]
    fn only_cockpit_mirrors_sample_the_rear_camera() {
        let g = Game {
            bike: true,
            ..Default::default()
        };
        for close in [false, true] {
            let mut s = Scene::default();
            draw(&mut s, &g, close);
            let mut halves = [false; 2];
            for v in s.parts.iter().flat_map(|m| &m.vertices) {
                assert!(v.position.is_finite() && v.normal.is_finite());
                if v.normal.w == MIRROR {
                    assert!((0. ..=1.).contains(&v.uv.x) && (0. ..=1.).contains(&v.uv.y));
                    halves[usize::from(v.uv.x > 0.5)] = true;
                }
            }
            assert_eq!(halves, [close; 2]);
        }
    }
}
