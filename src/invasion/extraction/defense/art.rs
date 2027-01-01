//! Render-only defenses. The route simulation owns contacts and effects.
//! Local +Z is the active side of a fixture, +X runs along its frontage.
use super::*;

const DARK: u32 = 0x122438;
const STEEL: u32 = 0x38546a;
const CREAM: u32 = 0xfff0ce;
const SUN: u32 = 0xffbf23;
const MINT: u32 = 0x4ffcd1;
const BLUE: u32 = 0x4ccfff;
const PINK: u32 = 0xff6498;
const PAINT: f32 = 31.;
const LED: f32 = 32.;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

// Rigid machines stay vertical. On a ramp or a step the footing takes up the
// difference between the low and high corners; don't stretch onto a lower deck.
pub(super) fn footing(kind: usize, p: Vec2, yaw: f32, h: f32) -> Option<(Vec3, f32)> {
    if kind == 0 || !(0.01..library::DECK).contains(&h) {
        return None;
    }
    let half = match kind {
        2 | 8 | 10 => pt(3.1, 0.75),
        9 => pt(1.7, 1.6),
        _ => pt(1.65, 0.89),
    };
    let (sin, cos) = yaw.sin_cos();
    let x = pt(cos, -sin) * half.x;
    let z = pt(sin, cos) * half.y;
    let mut lo = h;
    let mut hi = h;
    for offset in [x + z, x - z, -x + z, -x - z] {
        let y = floor(p + offset);
        if (y - h).abs() < 0.85 {
            hi = hi.max(y);
            lo = lo.min(y);
        }
    }
    (hi - lo > 0.02).then_some((xyz(half * 2., hi - lo + 0.09), hi))
}

fn plate(s: &mut Scene, p: Vec3, u: Vec3, v: Vec3, tint: u32, mat: f32) {
    s.quad([p - u - v, p + u - v, p + u + v, p - u + v], c(tint), mat);
}

fn lamp(s: &mut Scene, p: Vec3, u: Vec3, v: Vec3, tint: u32) {
    plate(s, p, u, v, tint, LED);
}

// Scene::cube and Scene::rod can register permanent wall contacts.
// Emit only the visible shells, even if the supplied scene collects solids.
fn part(s: &mut Scene, p: Vec3, size: Vec3, tint: u32) {
    let a = X * size.x * 0.5;
    let b = Y * size.y * 0.5;
    let d = Z * size.z * 0.5;
    for sign in [-1., 1.] {
        plate(s, p + a * sign, b * sign, d, tint, PAINT);
        plate(s, p + b * sign, d * sign, a, tint, PAINT);
        plate(s, p + d * sign, a * sign, b, tint, PAINT);
    }
}

// Polygonal rims in the XY plane. Two-sided for the rear of the fan wall.
fn rim(s: &mut Scene, p: Vec3, r: f32, w: f32, tint: u32) {
    let mut a = X;
    for (sin, cos) in crate::geometry::circle(12).skip(1) {
        let b = vec3(cos, sin, 0.);
        s.quad(
            [p + a * r, p + b * r, p + b * (r - w), p + a * (r - w)],
            c(tint),
            LED,
        );
        a = b;
    }
}

fn bars(s: &mut Scene, p: Vec3, level: u8, tint: u32) {
    let slots = level.clamp(3, 6);
    let step = 0.60 / slots as f32;
    for i in 0..slots {
        lamp(
            s,
            p + X * ((i as f32 + 0.5) * step - 0.30),
            X * (step * 0.40),
            Y * 0.04,
            if i >= level {
                STEEL
            } else if i >= 3 {
                SUN
            } else {
                tint
            },
        );
    }
}

fn bump(s: &mut Scene, level: u8, flash: f32) {
    // Sample across the band so the black/yellow blocks follow the side steps.
    let (sin, cos) = s.yaw.sin_cos();
    let base = s.origin.xz();
    let h = 0.10 + 0.03 * level as f32 + 0.17 * flash;
    // Project each corner independently. A rotated band may span the seam
    // between two support surfaces, where midpoint heights are not linear.
    let center_y = floor(base);
    let drape = |v: Vec3| {
        let xz = base + pt(cos * v.x - sin * v.z, sin * v.x + cos * v.z);
        v + Y * (floor(xz) - center_y)
    };
    let panel = |s: &mut Scene, p: Vec3, u: Vec3, v: Vec3, color, mat| {
        s.quad(
            [p - u - v, p + u - v, p + u + v, p - u + v].map(drape),
            c(color),
            mat,
        );
    };
    for i in 0..16 {
        let x = (i as f32 - 7.5) * 0.625;
        let p = vec3(x, -0.015, 0.);
        let u = X * 0.3125;
        let tint = if i % 2 == 0 { SUN } else { 0x141c24 };
        let top = p + Y * h;
        panel(s, top, Z * 0.21, u, tint, PAINT);
        for sign in [-1., 1.] {
            let edge = p + Z * (sign * 0.47) - Y * 0.045;
            let crown = top + Z * (sign * 0.21);
            panel(
                s,
                (edge + crown) * 0.5,
                u * sign,
                (crown - edge) * 0.5,
                tint,
                PAINT,
            );
            if i % 2 == 1 {
                panel(
                    s,
                    edge.lerp(crown, 0.54) + Y * 0.007,
                    u * 0.46,
                    (crown - edge) * 0.15,
                    if flash > 0. { MINT } else { CREAM },
                    LED,
                );
            }
            if (i == 0 && sign < 0.) || (i == 15 && sign > 0.) {
                let end = top + u * sign;
                s.quad(
                    [
                        end - Z * 0.21,
                        end + Z * 0.21,
                        end + Z * 0.47 - Y * (h + 0.045),
                        end - Z * 0.47 - Y * (h + 0.045),
                    ]
                    .map(drape),
                    c(DARK),
                    PAINT,
                );
            }
        }
        panel(
            s,
            top + Y * 0.009,
            u * 0.14,
            Z * 0.08,
            if i % 2 == 0 { STEEL } else { SUN },
            LED,
        );
        if flash > 0. && i % 3 == 1 {
            let q = drape(top) + Y * (0.2 + 1.3 * (1. - flash));
            for side in [-1., 1.] {
                lamp(
                    s,
                    q + X * (side * 0.09),
                    vec3(0.09, -side * 0.08, 0.),
                    Y * (0.043 * flash),
                    SUN,
                );
            }
        }
    }
}

fn books(s: &mut Scene, level: u8, flash: f32) {
    // The side magazines are a stock of visible textbooks. Each upgrade
    // adds one more volume; the ejector travels with the shot.
    for side in [-1., 1.] {
        let p = X * (side * 0.93);
        part(s, p + Y * 0.26, vec3(0.58, 0.57, 0.66), STEEL);
        for i in 0..=level.min(6) {
            let q = p + vec3(
                0.016 * (i % 2) as f32,
                0.62 + 0.135 * i as f32 + 0.09 * flash,
                0.,
            );
            let tint = [0xb93a32, 0x168779, 0x2751a6, 0xff9e23][i as usize % 4];
            part(s, q, vec3(0.54, 0.126, 0.68), tint);
            for z in [-0.342, 0.342] {
                lamp(s, q + Z * z, X * 0.23, Y * 0.036, CREAM);
            }
        }
    }
}

fn tunnel(s: &mut Scene, level: u8, flash: f32, t: f32) {
    part(s, Y * 0.15, vec3(6., 0.36, 1.42), DARK);
    part(s, Y * 1.35, vec3(5.9, 2.05, 0.67), STEEL);
    part(s, Y * 2.45, vec3(6., 0.16, 0.86), 0x1391b8);
    let power = if flash > 0. { MINT } else { BLUE };
    for j in -1..=1 {
        let p = vec3(j as f32 * 1.92, 1.35, 0.);
        let mut rot = t * 2.7 + j as f32;
        if flash > 0. {
            rot += (1. - flash) * TAU * 2.;
        }
        for side in [-1., 1.] {
            let center = p + Z * (0.35 * side);
            plate(s, center, X * 0.92, Y * 0.92, DARK, PAINT);
            rim(s, center + Z * (0.01 * side), 0.89, 0.065, power);
            let (sin, cos) = rot.sin_cos();
            let mut v = vec3(cos, sin, 0.);
            let f = center + Z * (0.025 * side);
            for _ in 0..4 {
                let w = Z.cross(v);
                s.quad(
                    [
                        f + v * 0.10 - w * 0.09,
                        f + v * 0.72 - w * 0.30,
                        f + v * 0.77 + w * 0.08,
                        f + v * 0.10 + w * 0.13,
                    ],
                    c(0x9ecee0),
                    PAINT,
                );
                v = w;
            }
            lamp(s, f + Z * (0.012 * side), X * 0.115, Y * 0.115, power);
        }
        if flash > 0. {
            for i in 0..5 {
                let u = (1. - flash + i as f32 * 0.2).fract();
                let (sin, cos) = (i as f32 * 2.4 + 3. * u).sin_cos();
                let q = p + vec3(sin * 0.62, cos * 0.62, 1.3 + u * 6.);
                lamp(s, q, Z * 0.77, vec3(sin, cos, 0.) * (flash * 0.053), power);
            }
        }
    }
    for side in [-1., 1.] {
        bars(s, vec3(0., 0.16, 0.72 * side), level, power);
        for x in [-1.92, 0., 1.92] {
            let p = vec3(x, 2.54, 0.);
            lamp(
                s,
                p + X * side * 0.2,
                vec3(0.19, 0., -side * 0.22),
                Z * 0.063,
                CREAM,
            );
        }
    }
}

fn dance(s: &mut Scene, level: u8, flash: f32, t: f32) {
    for side in [-1., 1.] {
        let p = X * (side * 1.04);
        let beat = (t * 11. + side).sin() * 0.5 + 0.5;
        let light = if side > 0. { PINK } else { BLUE };
        part(s, p + Y * 0.82, vec3(0.86, 1.72, 0.66), DARK);
        part(s, p + Y * 1.70, vec3(0.88, 0.075, 0.7), light);
        for z in [-1., 1.] {
            let front = p + Z * (z * 0.345);
            for (h, r) in [(0.52, 0.33), (1.26, 0.25)] {
                let q = front + Y * h;
                rim(s, q, r + flash * beat * 0.047, 0.044, light);
                rim(s, q + Z * (z * 0.014), r * 0.44, 0.086, STEEL);
            }
            bars(s, front + Y * 0.96, level, light);
        }
        if flash > 0. {
            let q = p + vec3(0.23 * side, 1.96 + 0.9 * (1. - flash) + 0.17 * beat, 0.);
            lamp(s, q, X * 0.115, Y * 0.085, light);
            lamp(s, q + vec3(0.09, 0.23, 0.), X * 0.025, Y * 0.23, light);
            lamp(
                s,
                q + vec3(0.18, 0.45, 0.),
                vec3(0.11, -0.037, 0.),
                Y * 0.033,
                light,
            );
        }
    }
}

fn shrub(s: &mut Scene, level: u8, flash: f32, t: f32) {
    part(s, Y * 0.23, vec3(3.05, 0.54, 1.14), 0xa6533b);
    part(s, Y * 0.49, vec3(3.20, 0.15, 1.28), 0xe7b088);
    for i in -2_i32..=2 {
        let a = i as f32;
        let h = 0.77 + 0.12 * (i % 2).abs() as f32;
        let p = vec3(a * 0.60 + 0.055 * (t * 2. + a).sin(), h, 0.);
        s.ball(
            p,
            vec3(0.53, 0.49, 0.60),
            if i % 2 == 0 { 0x287450 } else { 0x65aa4d },
        );
        for j in 0..5 {
            let (sin, cos) = (j as f32 * 2.4 + a).sin_cos();
            let dx = vec3(cos, 0., sin);
            let q = p + dx * 0.37 + Y * 0.33;
            let leaf = Y * 0.17 + dx * 0.19;
            let across = Y.cross(dx) * 0.12;
            plate(
                s,
                q,
                leaf + across,
                leaf - across,
                if j % 2 == 0 { 0xcc4436 } else { 0xec744d },
                PAINT,
            );
            if j < level as i32 + 1 {
                let flower = q + Y * 0.12;
                lamp(s, flower, across, leaf * 0.34, 0xfff8ce);
                lamp(s, flower, across * 0.45, leaf * 0.57, 0xfff8ce);
            }
            if flash > 0. {
                let u = (1. - flash + j as f32 * 0.2).fract();
                let puff = q + dx * u * 1.45 + Y * (u + 0.41);
                lamp(s, puff, X * 0.043, Y * 0.061, 0xe3ff81);
            }
        }
    }
}

fn rack(s: &mut Scene, level: u8, flash: f32) {
    for i in [-1., 0., 1.] {
        let side = if i == 0. { -1. } else { 1. };
        let p = vec3(i * 0.46, 0.32 + (i + 1.) * 0.05, i * 0.48);
        let lean = 0.19 * i + flash * 0.32;
        let x = X * side;
        let y = vec3(lean.sin(), lean.cos(), 0.);
        let frame = if i == 0. { 0xff8a13 } else { SUN };
        let rear = p - x * 0.61;
        let front = p + x * 0.61;
        let saddle = p - x * 0.21 + y * 0.61;
        let pedals = p - x * 0.09 - y * 0.09;
        let stem = p + x * 0.45 + y * 0.58;
        for wheel in [rear, front] {
            rim(s, wheel, 0.356, 0.065, DARK);
            rim(s, wheel, 0.292, 0.027, frame);
            for d in [x, y, x + y, x - y] {
                lamp(s, wheel, d.normalize() * 0.29, Z.cross(d) * 0.009, STEEL);
            }
        }
        for (a, b) in [
            (rear, pedals),
            (rear, saddle),
            (saddle, pedals),
            (pedals, stem),
            (front, stem),
        ] {
            let d = (a - b) * 0.5;
            let q = (a + b) * 0.5;
            plate(s, q, d, Z.cross(d).normalize() * 0.053, frame, PAINT);
            plate(s, q, d, Z * 0.055, frame, PAINT);
        }
        part(s, saddle, vec3(0.35, 0.09, 0.19), DARK);
        part(s, stem, vec3(0.07, 0.057, 0.64), DARK);
        part(s, stem + x * 0.23 - y * 0.19, vec3(0.34, 0.24, 0.42), frame);
    }
    for side in [-1., 1.] {
        part(s, vec3(0., 0.06, side * 0.85), vec3(3.52, 0.2, 0.15), DARK);
        bars(s, vec3(0., 0.07, side * 0.94), level, SUN);
    }
}

fn canteen(s: &mut Scene, level: u8, flash: f32, t: f32) {
    const BERRY: u32 = 0xf13345;
    part(s, Y * 0.44, vec3(2.55, 0.96, 1.03), 0x187265);
    part(s, Y * 0.95, vec3(2.73, 0.12, 1.18), CREAM);
    for side in [-1., 1.] {
        part(
            s,
            vec3(side * 1.14, 1.53, 0.),
            vec3(0.095, 1.26, 0.095),
            STEEL,
        );
        bars(s, vec3(0., 0.43, side * 0.525), level, CREAM);
    }
    // Striped awning and a strawberry with green leaves on the ridge.
    for i in -4..=4 {
        let tint = if i % 2 == 0 { BERRY } else { CREAM };
        for side in [-1., 1.] {
            let p = vec3(i as f32 * 0.33, 2.16, 0.);
            let end = p + vec3(0., -0.21, 0.81 * side);
            plate(s, (p + end) * 0.5, X * 0.165, (p - end) * 0.5, tint, PAINT);
            plate(s, end - Y * 0.09, X * 0.165, Y * 0.09, tint, PAINT);
        }
    }
    let berry = Y * (2.48 + flash * 0.08 * (t * 16.).sin());
    s.ball(berry, vec3(0.36, 0.37, 0.35), BERRY);
    for side in [-1., 1.] {
        let v = vec3(side * 0.28, 0.10, 0.);
        plate(
            s,
            berry + Y * 0.33 + v * 0.5,
            v * 0.62,
            Z * 0.22,
            0x52c557,
            PAINT,
        );
        for x in [-0.13, 0.13] {
            lamp(
                s,
                berry + vec3(x, 0.02, 0.326 * side),
                X * 0.028,
                Y * 0.047,
                CREAM,
            );
        }
    }
    for i in -1..=1 {
        let p = vec3(i as f32 * 0.64, 1.06, 0.);
        part(s, p, vec3(0.56, 0.095, 0.71), STEEL);
        for j in -1..=1 {
            part(
                s,
                p + vec3(0.14 * j as f32, 0.1, 0.),
                vec3(0.12, 0.09, 0.54),
                if (j + i) % 2 == 0 { BERRY } else { 0xa2d649 },
            );
        }
    }
}

fn plus(s: &mut Scene, p: Vec3, v: Vec3, r: f32, tint: u32) {
    lamp(s, p, X * r, v * (r * 0.33), tint);
    lamp(s, p, X * (r * 0.33), v * r, tint);
}

fn clinic(s: &mut Scene, level: u8, flash: f32, t: f32) {
    part(s, Y * 0.14, vec3(2.57, 0.37, 1.45), DARK);
    part(s, Y * 0.80, vec3(2.35, 1., 1.24), 0xf3faf1);
    part(s, Y * 1.32, vec3(2.43, 0.19, 1.32), 0x159987);
    plus(s, Y * 1.43, Z, 0.48, CREAM);
    for side in [-1., 1.] {
        let p = vec3(side * 0.9, 1.45, 0.);
        part(s, p, vec3(0.20, 0.10, 1.36), STEEL);
        part(s, p + Y * 0.13, vec3(0.17, 0.17, 0.36), MINT);
        plus(s, vec3(0., 0.78, side * 0.633), Y, 0.373, 0xdf293b);
        bars(s, vec3(0., 0.14, side * 0.738), level, MINT);
        for x in [-0.90, 0.90] {
            part(
                s,
                vec3(x, 0.80, side * 0.623),
                vec3(0.20, 1.08, 0.10),
                STEEL,
            );
        }
    }
    for i in -1..=1 {
        let a = i as f32;
        let h = (t * 0.64 + 0.33 * a).rem_euclid(1.);
        plus(
            s,
            vec3(a * 0.59, 1.65 + h, 0.),
            Y,
            (0.12 + 0.15 * flash) * (PI * h).sin(),
            MINT,
        );
    }
}

fn gate(s: &mut Scene, level: u8, flash: f32, t: f32) {
    for side in [-1., 1.] {
        let p = X * (2.42 * side);
        part(s, p + Y * 0.20, vec3(0.95, 0.47, 1.45), STEEL);
        part(s, p + Y * 1.66, vec3(0.71, 2.62, 1.11), 0xb85e41);
        part(s, p + Y * 2.96, vec3(0.86, 0.17, 1.28), CREAM);
        for face in [-1., 1.] {
            lamp(
                s,
                p + vec3(0., 1.63, 0.57 * face),
                X * 0.056,
                Y * 1.02,
                CREAM,
            );
            bars(s, p + vec3(0., 0.2, 0.74 * face), level, SUN);
        }
    }
    part(s, Y * 3.08, vec3(5.84, 0.21, 1.13), 0xd49254);
    part(s, Y * 3.23, vec3(6., 0.15, 1.34), DARK);
    part(s, Y * 3.41, vec3(1.5, 1.1, 1.53), 0x224372);
    // A literal question mark instead of any particular gate's name.
    for (right, up, offset) in [(X, Y, Z * 0.78), (-X, Y, -Z * 0.78), (X, -Z, Y * 0.56)] {
        let p = Y * 3.41 + offset;
        let mark =
            |s: &mut Scene, x, y, w, h| lamp(s, p + right * x + up * y, right * w, up * h, CREAM);
        mark(s, 0., 0.30, 0.23, 0.064);
        mark(s, -0.17, 0.2, 0.06, 0.087);
        mark(s, 0.17, 0.14, 0.06, 0.12);
        mark(s, 0.08, 0., 0.14, 0.06);
        mark(s, 0., -0.10, 0.06, 0.07);
        mark(s, 0., -0.30, 0.065, 0.065);
    }
    if flash > 0. {
        for i in 0..3 {
            let u = (t * 1.8 + i as f32 / 3.).fract();
            let q = vec3(0., 1.40, u * 2.);
            for sign in [-1., 1.] {
                lamp(
                    s,
                    q + X * (sign * 1.94 * u),
                    Y * (1.36 * u),
                    X * (0.05 * flash),
                    BLUE,
                );
                lamp(
                    s,
                    q + Y * (sign * 1.36 * u),
                    X * (1.94 * u),
                    Y * (0.05 * flash),
                    BLUE,
                );
            }
        }
    }
}

fn shuttle(s: &mut Scene, level: u8, flash: f32) {
    let green = 0x23b982;
    let p = vec3(-0.20, 0.38, flash * 0.56);
    for side in [-1., 1.] {
        for z in [-0.93, 0.93] {
            let wheel = p + vec3(side * 0.77, -0.09, z);
            part(s, wheel, vec3(0.23, 0.62, 0.59), DARK);
            lamp(s, wheel + X * (side * 0.122), Y * 0.15, Z * 0.15, STEEL);
        }
        part(
            s,
            p + vec3(0., 0.38, 1.34 * side),
            vec3(1.58, 0.47, 0.12),
            green,
        );
        for x in [-0.54, 0.54] {
            lamp(
                s,
                p + vec3(x, 0.4, 1.41 * side),
                X * 0.173,
                Y * 0.068,
                if side > 0. { CREAM } else { PINK },
            );
        }
        for z in [-1.17, 0., 1.17] {
            part(
                s,
                p + vec3(side * 0.71, 1.02, z),
                vec3(0.076, 1.17, 0.08),
                CREAM,
            );
        }
    }
    part(s, p + Y * 0.36, vec3(1.59, 0.57, 2.61), CREAM);
    part(s, p + Y * 1.13, vec3(1.38, 0.96, 2.36), 0x295970);
    part(s, p + Y * 1.64, vec3(1.73, 0.145, 2.82), green);
    part(s, p + Y * 1.74, vec3(1.4, 0.10, 2.45), CREAM);
    bars(s, p + vec3(0., 0.4, 1.43), level, SUN);
    let stop = X * 1.17;
    part(s, stop + Y * 1.17, vec3(0.11, 2.49, 0.11), STEEL);
    part(s, stop + Y * 2.13, vec3(0.97, 0.91, 0.17), green);
    for z in [-0.10, 0.10] {
        let q = stop + vec3(0., 2.13, z);
        lamp(s, q, X * 0.31, Y * 0.25, CREAM);
        lamp(s, q + Z * z * 0.12 + Y * 0.052, X * 0.25, Y * 0.10, DARK);
        for x in [-0.19, 0.19] {
            lamp(s, q + vec3(x, -0.27, 0.), X * 0.058, Y * 0.065, CREAM);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    s: &mut Scene,
    kind: usize,
    p: Vec2,
    level: u8,
    yaw: f32,
    flash: f32,
    t: f32,
    target: Option<Vec2>,
) {
    let h = floor(p);
    let base = footing(kind, p, yaw, h);
    let foot = xyz(p, base.map_or(h, |(_, top)| top));
    let flash = flash.clamp(0., 1.);
    let saved = (s.origin, s.yaw);
    // A shot can travel into frame after its launcher has gone offscreen.
    if kind == 1
        && flash > 0.
        && let Some(q) = target
    {
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        fixtures::flying_book(s, foot + Y * 1.673, q, 1. - flash);
    }
    // Keep both ends of wide structures and all unfolding effects.
    if flash > 0.
        || s.needs_walker(foot)
        || (kind == 0 && {
            let offset = vec3(yaw.cos(), 0., -yaw.sin()) * 3.;
            s.needs_walker(foot + offset) || s.needs_walker(foot - offset)
        })
    {
        s.yaw = -yaw;
        if let Some((size, _)) = base {
            s.origin = foot;
            part(s, Y * (0.04 - 0.5 * size.y), size, STEEL);
        }
        if matches!(kind, 1 | 3 | 10) {
            // The original machine, horn and turnstile are world-space
            // assets. Draw about the local origin and cancel its deck offset.
            s.origin = foot - Y * floor(Vec2::ZERO);
            fixtures::tower(
                s,
                match kind {
                    1 => 1,
                    3 => 2,
                    _ => 0,
                },
                Vec2::ZERO,
                level,
                flash,
                t,
                None,
            );
        }
        s.origin = foot + Y * 0.053;
        match kind {
            0 => bump(s, level, flash),
            1 => books(s, level, flash),
            2 => tunnel(s, level, flash, t),
            3 => dance(s, level, flash, t),
            4 => shrub(s, level, flash, t),
            5 => rack(s, level, flash),
            6 => canteen(s, level, flash, t),
            7 => clinic(s, level, flash, t),
            8 => gate(s, level, flash, t),
            9 => shuttle(s, level, flash),
            _ => (),
        }
    }
    (s.origin, s.yaw) = saved;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction_art_is_bounded_and_keeps_scene_contacts_and_transform() {
        let mut scene = Scene::default();
        let transform = (vec3(14., 2., -9.), 0.51);
        let p = library::CENTER;
        for kind in 0..=10 {
            scene.reset_render(0.);
            scene.solids = Some(Vec::new());
            (scene.origin, scene.yaw) = transform;
            draw(
                &mut scene,
                kind,
                p,
                3,
                PI * 0.5,
                0.6,
                1.,
                Some(p + Vec2::X * 4.),
            );
            assert_eq!((scene.origin, scene.yaw), transform);
            assert!(scene.walls.is_empty() && scene.solids.as_ref().unwrap().is_empty());
            let mut count = 0;
            for v in scene.parts.iter().flat_map(|mesh| &mesh.vertices) {
                let d = v.position - xyz(p, library::DECK);
                assert!(
                    d.is_finite() && d.y >= -0.1 && d.y <= 5. && d.xz().length() < 10.,
                    "kind {kind} at {d:?}"
                );
                count += 1;
            }
            assert!((24..1600).contains(&count), "kind {kind}, {count} vertices");
        }
    }

    #[test]
    fn bump_follows_the_side_stairs_and_rotates_across_the_lane() {
        let p = library::CENTER
            + pt(
                library::NORTH_STAIR_X,
                -(library::STAIR_END + library::APRON) * 0.5,
            );
        for yaw in [0., PI / 2.] {
            let mut scene = Scene::render_only();
            draw(&mut scene, 0, p, 1, yaw, 0., 0., None);
            let across = pt(yaw.cos(), -yaw.sin());
            let mut extent = 0_f32;
            for v in &scene.parts[0].vertices {
                let d = v.position.xz() - p;
                let h = v.position.y - floor(v.position.xz());
                assert!((-0.08..0.24).contains(&h));
                extent = extent.max(across.dot(d).abs());
                assert!(across.perp_dot(d).abs() < 0.51);
            }
            assert!((extent - 5.).abs() < 0.01);
        }
    }
}
