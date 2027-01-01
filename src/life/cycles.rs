//! Shared bicycles and electric step-throughs. Local +Z points towards the rear wheel.
//! A bay's slot determines the frame, colour, pose and the bike removed on loan.
use super::*;

const RUBBER: u32 = 0x20272d;
const STEEL: u32 = 0xc5d0d3;
const RACK: u32 = 0x36434c;
const YELLOW: u32 = 0xffc51a;
const CYAN: u32 = 0x13bca9;
const BLUE: u32 = 0x318dd9;
mod cockpit;
mod tower;
use parking::Bike;

fn tube(s: &mut Scene, a: Vec3, b: Vec3, r: f32, n: u32) {
    s.rod(a, b, r, r, n, 6);
}
fn arc(s: &mut Scene, hub: Vec3, r: f32, start: f32, end: f32, size: f32, color: u32) {
    let point = |i| {
        let a = start + (end - start) * i as f32 / 12.;
        hub + vec3(0., a.cos(), a.sin()) * r
    };
    for i in 0..12 {
        tube(s, point(i), point(i + 1), size, color);
    }
}

fn wheel(s: &mut Scene, hub: Vec3, spin: f32, paint: u32, electric: bool) {
    let r = hub.y - 0.013;
    let w = if electric { 0.037 } else { 0.025 };
    let profile = [
        (-w, r - 0.054, paint),
        (-w, r - 0.031, RUBBER),
        (-w * 0.6, r, 0x30383d),
        (w * 0.6, r, RUBBER),
        (w, r - 0.031, RUBBER),
        (w, r - 0.054, paint),
    ];
    let ring = |sn: f32, cs: f32| profile.map(|(x, h, _)| hub + vec3(x, h * sn, h * cs));
    let mut last = ring(0., 1.);
    for (sn, cs) in geometry::circle(28).skip(1) {
        let q = ring(sn, cs);
        for j in 0..profile.len() {
            let k = (j + 1) % profile.len();
            s.face([last[j], last[k], q[k], q[j]], c(profile[j].2));
        }
        last = q;
    }
    let spokes = if electric { 6 } else { 12 };
    for j in 0..spokes {
        let a = spin + j as f32 * TAU / spokes as f32;
        let tip = hub + vec3(0., a.sin(), a.cos()) * (r - 0.044);
        let base = hub + Vec3::X * if j % 2 == 0 { 0.017 } else { -0.017 };
        s.rod(
            base,
            tip,
            if electric { 0.025 } else { 0.008 },
            if electric { 0.013 } else { 0.004 },
            paint,
            5,
        );
        if j == 0 || j == spokes / 2 {
            tube(s, tip.lerp(hub, 0.24), tip.lerp(hub, 0.44), 0.012, 0xffb035);
        }
    }
    tube(
        s,
        hub - Vec3::X * 0.06,
        hub + Vec3::X * 0.06,
        if electric { 0.079 } else { 0.035 },
        RACK,
    );
    let sign = hub.z.signum();
    arc(
        s,
        hub,
        r + 0.024,
        -1.24,
        1.24,
        0.025,
        if sign > 0. { paint } else { RACK },
    );
    for side in [-1., 1.] {
        let axle = hub + Vec3::X * side * 0.052;
        tube(
            s,
            axle,
            hub + vec3(side * 0.036, r * 0.63, sign * r * 0.8),
            0.007,
            STEEL,
        );
        tube(s, axle, axle + Vec3::X * side * 0.012, 0.018, STEEL);
    }
}

fn basket(s: &mut Scene, paint: u32, close: bool) {
    // Tapered open basket with a solid badge, rolled rim and a reflector.
    let at = |x: f32, y: f32, z: f32| {
        vec3(
            x * (0.16 + 0.04 * y),
            0.733 + y * 0.188,
            -0.724 + z * (0.123 + 0.03 * y),
        )
    };
    s.cube(0., 0.73, -0.724, 0.328, 0.018, 0.252, RACK);
    for side in [-1., 1.] {
        for y in [0.5, 1.] {
            let r = if y == 1. { 0.013 } else { 0.006 };
            tube(s, at(-1., y, side), at(1., y, side), r, RACK);
            tube(s, at(side, y, -1.), at(side, y, 1.), r, RACK);
        }
        if close {
            // Finer horizontal wires and a turned-over rim on the visible
            // basket only. The parked fleets keep their inexpensive mesh.
            for h in [0.16, 0.32, 0.65, 0.81, 0.94] {
                tube(s, at(-1., h, side), at(1., h, side), 0.0026, RACK);
                tube(s, at(side, h, -1.), at(side, h, 1.), 0.0026, RACK);
            }
            for k in [-1., 1.] {
                s.ball(at(k, 1., side), Vec3::splat(0.013), RACK);
            }
        }
        for j in -4_i32..=4 {
            let t = j as f32 * 0.25;
            tube(s, at(t, 0., side), at(t, 1., side), 0.006, RACK);
            if j.abs() < 4 {
                tube(s, at(side, 0., t), at(side, 1., t), 0.006, RACK);
            }
        }
        tube(s, at(side, 0., 0.9), vec3(0., 0.65, -0.522), 0.012, RACK);
    }
    s.cube(0., 0.83, -0.872, 0.18, 0.093, 0.022, paint);
    s.cube(0., 0.83, -0.886, 0.076, 0.038, 0.011, 0xfdf2ce);
}
pub(crate) fn pedal(phase: f32, side: f32) -> Vec3 {
    vec3(
        side * 0.117,
        0.294 + 0.133 * side * phase.cos(),
        -0.046 - 0.133 * side * phase.sin(),
    )
}

#[derive(Clone, Copy)]
struct Cycle {
    paint: u32,
    electric: bool,
    parked: bool,
    spin: f32,
    bars: f32,
}
impl Cycle {
    fn pedal(seed: usize) -> Self {
        Self {
            paint: match seed % 10 {
                0 | 1 => BLUE,
                2 => CYAN,
                _ => YELLOW,
            },
            electric: false,
            parked: true,
            spin: seed as f32 * 0.73,
            bars: 0.,
        }
    }
    fn draw(self, s: &mut Scene, at: Vec3, yaw: f32, close: bool) {
        s.origin = at;
        s.yaw = yaw;
        let Self {
            paint,
            electric,
            parked,
            spin,
            bars,
        } = self;
        let trim = if paint == BLUE { 0xeef3ef } else { paint };
        let radius = if electric { 0.257 } else { 0.339 };
        let rear = vec3(0., radius, 0.566);
        let seat = vec3(0., 0.713, 0.066);
        let crank = vec3(0., 0.294, -0.046);
        let head = vec3(0., 0.692, -0.476);
        wheel(s, rear, spin, paint, electric);
        for k in [-1., 1.] {
            let axle = rear + Vec3::X * (k * 0.053);
            tube(s, axle, seat - Vec3::Y * 0.082, 0.017, trim);
            tube(s, axle, crank, 0.019, trim);
        }
        tube(s, crank, seat, 0.041, trim);
        tube(s, seat, seat + Vec3::Y * 0.067, 0.022, STEEL);
        tube(
            s,
            seat + Vec3::Y * 0.038,
            seat + Vec3::Y * 0.06,
            0.033,
            RUBBER,
        );
        s.ball(vec3(0., 0.777, 0.078), vec3(0.125, 0.052, 0.149), RUBBER);
        s.ball(vec3(0., 0.772, -0.032), vec3(0.06, 0.041, 0.112), RUBBER);
        if electric {
            // Low battery compartment, footboard, grab rail and rear lamp.
            s.loft(
                0.,
                &[
                    (0.29, 0.118, 0.105, 0.126),
                    (0.4, 0.12, 0.133, 0.151),
                    (0.66, 0.104, 0.123, 0.135),
                    (0.71, 0.09, 0.092, 0.11),
                ],
                paint,
                12,
            );
            s.cube(0., 0.306, -0.184, 0.31, 0.052, 0.45, RACK);
            tube(s, vec3(0., 0.30, -0.32), head, 0.063, trim);
            s.cube(0., 0.643, 0.481, 0.265, 0.046, 0.41, RACK);
            for k in [-1., 1.] {
                tube(
                    s,
                    rear + Vec3::X * 0.069 * k,
                    vec3(k * 0.12, 0.64, 0.39),
                    0.013,
                    RACK,
                );
            }
        } else {
            let bend = vec3(0., 0.366, -0.22);
            tube(s, crank, bend, 0.047, trim);
            tube(s, bend, head, 0.048, trim);
            tube(
                s,
                crank + Vec3::Y * 0.153,
                head + Vec3::Y * 0.081,
                0.023,
                paint,
            );
            tube(
                s,
                crank + Vec3::X * 0.067,
                rear + Vec3::X * 0.067,
                0.053,
                paint,
            );
            tube(
                s,
                crank - Vec3::X * 0.077,
                crank + Vec3::X * 0.077,
                0.076,
                RACK,
            );
            for k in [-1., 1.] {
                let foot = pedal(spin * 0.4, k);
                tube(
                    s,
                    crank + Vec3::X * k * 0.083,
                    foot - Vec3::X * k * 0.029,
                    0.013,
                    STEEL,
                );
                s.cube(foot.x, foot.y, foot.z, 0.105, 0.024, 0.087, RUBBER);
            }
            // Rear wheel lock, integrated side panels and battery-free rear reflector.
            s.cube(0., 0.571, 0.302, 0.169, 0.123, 0.114, RUBBER);
            s.cube(0., 0.634, 0.302, 0.131, 0.015, 0.10, STEEL);
            for side in [-1., 1.] {
                let x = side * 0.047;
                s.face(
                    [
                        vec3(x, 0.524, 0.277),
                        vec3(x, 0.524, 0.17),
                        vec3(x, 0.389, 0.129),
                        vec3(x, 0.394, 0.448),
                    ],
                    c(paint),
                );
            }
        }
        s.cube(
            0.,
            radius * 1.81,
            0.566 + radius * 0.72,
            0.089,
            0.054,
            0.036,
            0xd64332,
        );
        if parked {
            tube(s, crank, vec3(-0.177, 0.012, 0.147), 0.014, RACK);
        }
        // Steering pivot is shared with the rider's hands.
        let pivot = at.xz() + dir(yaw) * ebike::REACH;
        s.yaw = yaw + bars;
        s.origin = xyz(pivot - dir(s.yaw) * ebike::REACH, at.y);
        let front = vec3(0., radius, -0.59);
        wheel(s, front, spin, paint, electric);
        let stem = vec3(0., ebike::GRIP_HEIGHT - 0.043, -ebike::REACH);
        s.rod(head, stem, 0.032, 0.032, paint, if close { 16 } else { 6 });
        tube(s, head, head + Vec3::Y * 0.14, 0.048, trim);
        for k in [-1., 1.] {
            tube(s, front + Vec3::X * k * 0.054, head, 0.019, paint);
            if close {
                continue;
            }
            let grip = stem + vec3(0.207 * k, 0.043, 0.);
            tube(s, stem, grip, 0.017, STEEL);
            tube(s, grip, grip + Vec3::X * 0.128 * k, 0.023, RUBBER);
            let brake = grip + vec3(0.109 * k, -0.016, -0.065);
            tube(s, grip, brake, 0.009, STEEL);
            let bend = vec3(k * 0.176, 0.966, -0.608);
            tube(s, grip, bend, 0.006, RACK);
            tube(s, bend, head, 0.006, RACK);
        }
        basket(s, paint, close);
        if close {
            return;
        }
        // Non-scannable graphic on the handlebar ID plate.
        s.cube(0., 1.074, -0.528, 0.129, 0.046, 0.116, RACK);
        s.cube(0., 1.099, -0.528, 0.082, 0.005, 0.082, 0xf4f1de);
        for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (0., 0.), (1., 0.)] {
            s.cube(
                x * 0.023,
                1.103,
                -0.528 + z * 0.023,
                0.016,
                0.004,
                0.016,
                RUBBER,
            );
        }
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}

pub(super) fn parked(s: &mut Scene, bike: Bike, p: Vec3, yaw: f32, d2: f32, lite: bool) {
    let seed = bike.seed();
    let full = d2 < if lite { 9. * 9. } else { 15. * 15. };
    if bike.pedal() {
        let cycle = Cycle::pedal(seed);
        if full {
            cycle.draw(s, p, yaw, false);
        } else {
            distant_pedal(s, p, yaw, cycle.paint);
        }
    } else {
        tower::Scooter {
            seed,
            parked: true,
            bars: (seed % 7) as f32 * 0.028 - 0.084,
            spin: seed as f32,
        }
        .draw(s, p, yaw, full, false);
    }
}
fn distant_pedal(s: &mut Scene, p: Vec3, yaw: f32, paint: u32) {
    s.origin = p;
    s.yaw = yaw;
    let crank = vec3(0., 0.294, -0.046);
    let head = vec3(0., 0.692, -0.476);
    let seat = vec3(0., 0.756, 0.066);
    for z in [-0.59, 0.566] {
        let hub = vec3(0., 0.339, z);
        let mut prev = hub + Vec3::Z * 0.31;
        for (sn, cs) in geometry::circle(12).skip(1) {
            let q = hub + vec3(0., sn, cs) * 0.31;
            let edge = |p: Vec3| (p - hub) * 0.09;
            s.face(
                [
                    prev - edge(prev),
                    prev + edge(prev),
                    q + edge(q),
                    q - edge(q),
                ],
                c(RUBBER),
            );
            prev = q;
        }
        tube(s, hub, if z > 0. { seat } else { head }, 0.023, paint);
    }
    tube(s, seat, crank, 0.036, paint);
    tube(s, crank, head, 0.042, paint);
    tube(s, head, vec3(0., 1.10, -0.528), 0.033, paint);
    s.cube(0., 1.10, -0.528, 0.65, 0.033, 0.035, RACK);
    s.cube(0., 0.79, 0.07, 0.22, 0.065, 0.31, RUBBER);
    s.cube(0., 0.823, -0.726, 0.35, 0.17, 0.26, RACK);
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
pub(super) fn traffic(s: &mut Scene, p: Vec2, yaw: f32, i: usize, time: f32, waiting: bool) {
    let at = xyz(p, traversal::vehicle_ground(p) + street::ground(p));
    let spin = if waiting { 0. } else { time * 15. };
    if i == RIDES.len() {
        // The courier keeps a cargo rack and a delivery box.
        Cycle {
            paint: CYAN,
            electric: true,
            parked: waiting,
            spin,
            bars: 0.,
        }
        .draw(s, at, yaw, false);
    } else {
        tower::Scooter {
            seed: i,
            parked: false,
            spin,
            bars: 0.,
        }
        .draw(s, at, yaw, true, false);
    }
}
pub(crate) fn borrowed(s: &mut Scene, g: &Game, bike: Bike, y: f32, close: bool) {
    let p = xyz(g.p, y);
    let bars = g.suspension.bars();
    let seed = bike.seed();
    if bike.pedal() {
        Cycle {
            parked: false,
            bars,
            spin: g.suspension.spin * 0.7,
            ..Cycle::pedal(seed)
        }
        .draw(s, p, g.face, close);
    } else {
        tower::Scooter {
            seed,
            parked: false,
            bars,
            spin: g.suspension.spin,
        }
        .draw(s, p, g.face, true, close);
    }
    if close {
        cockpit::draw(s, g, y, Cycle::pedal(seed).paint);
    }
}
