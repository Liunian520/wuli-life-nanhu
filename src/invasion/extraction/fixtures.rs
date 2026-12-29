use super::*;

// Actor geometry only. Even on a scene with contact collection enabled,
// these props must not change the library's walkable floor or sight lines.
const SHELL: f32 = 31.;
const LAMP: f32 = 32.;
const INK: u32 = 0x142839;
const RIM: u32 = 0x34546a;
const IVORY: u32 = 0xe9e6d6;
const CYAN: u32 = 0x46d5ff;
const ORANGE: u32 = 0xffa844;
const VIOLET: u32 = 0xca96ff;
const WHITE: u32 = 0xf0ffff;

fn panel(s: &mut Scene, p: Vec3, x: Vec3, y: Vec3, tint: u32, material: f32) {
    s.quad(
        [p - x - y, p + x - y, p + x + y, p - x + y],
        c(tint),
        material,
    );
}

fn block(s: &mut Scene, p: Vec3, size: Vec3, tint: u32) {
    let x = Vec3::X * (size.x * 0.5);
    let y = Vec3::Y * (size.y * 0.5);
    let z = Vec3::Z * (size.z * 0.5);
    for sign in [-1., 1.] {
        panel(s, p + x * sign, y * sign, z, tint, SHELL);
        panel(s, p + y * sign, z * sign, x, tint, SHELL);
        panel(s, p + z * sign, x * sign, y, tint, SHELL);
    }
}

fn ring(s: &mut Scene, p: Vec3, r: f32, width: f32, tint: u32) {
    let mut a = Vec3::X;
    for i in 1..=20 {
        let (sin, cos) = (TAU * i as f32 / 20.).sin_cos();
        let b = vec3(cos, 0., sin);
        s.quad(
            [
                p + a * r,
                p + b * r,
                p + b * (r - width),
                p + a * (r - width),
            ],
            c(tint),
            LAMP,
        );
        a = b;
    }
}

// The sloping spine and split curved leaves face the plaza. The back has
// gilt covers so the book also reads from behind the defensive line.
fn open_book(s: &mut Scene, p: Vec3, time: f32, light: u32, edge: u32) {
    let yaw = 0.28 * (time * 0.82).sin();
    let across = vec3(yaw.cos(), 0., yaw.sin());
    let up = Vec3::Y * 0.8 + across.cross(Vec3::Y) * 0.6;
    let out = up.cross(across);
    for side in [-1., 1.] {
        let x = across * side;
        let cover = x * 0.80 + out * 0.13;
        let board = p + cover * 0.5 - out * 0.106;
        let h = up * 0.51;
        panel(s, board, cover * 0.5, h, INK, SHELL);
        for sign in [-1., 1.] {
            panel(
                s,
                board + h * sign + out * 0.02,
                cover * 0.5,
                out * 0.021,
                light,
                LAMP,
            );
            panel(
                s,
                board + cover * 0.5 * sign + out * 0.02,
                h,
                out * 0.021,
                light,
                LAMP,
            );
        }
        let emblem = board - out * 0.009;
        panel(
            s,
            emblem,
            cover * 0.135 + up * 0.115,
            cover * 0.135 - up * 0.115,
            light,
            LAMP,
        );
        panel(
            s,
            emblem - out * 0.005,
            cover * 0.072 + up * 0.062,
            cover * 0.072 - up * 0.062,
            INK,
            SHELL,
        );
        let corner = |u: f32| p + x * u + out * (0.16 * u + 0.085 * (PI * u / 0.76).sin());
        let half = up * 0.475;
        let mut a = corner(0.);
        for i in 1..=4 {
            let b = corner(i as f32 * 0.19);
            let fade = |t: f32| -> [u8; 4] {
                Color::from_vec(c(edge).to_vec().lerp(c(light).to_vec(), t)).into()
            };
            let lo = fade((i - 1) as f32 * 0.25);
            let hi = fade(i as f32 * 0.25);
            s.emit_colored_quad(
                [a - half, b - half, b + half, a + half],
                [lo, hi, hi, lo],
                LAMP,
                [out; 4],
            );
            let base = |t: f32| p + cover * (t * 0.19 / 0.80) - out * 0.075;
            for sign in [-1., 1.] {
                let dy = sign * half;
                s.quad(
                    [
                        a + dy,
                        b + dy,
                        base(i as f32) + dy,
                        base((i - 1) as f32) + dy,
                    ],
                    c(IVORY),
                    SHELL,
                );
            }
            a = b;
        }
        panel(s, a - out * 0.04, half, out * 0.044, IVORY, SHELL);
        // Short stamped lines follow the fold instead of intersecting it.
        for i in 0..5 {
            let y = 0.25 - i as f32 * 0.12;
            let end = if i == 4 { 0.44 } else { 0.636 };
            let at = |u| corner(u) + out * 0.012 + up * y;
            let h = up * if i == 0 { 0.027 } else { 0.012 };
            for (l, r) in [(0.123, 0.38), (0.38, end)] {
                panel(
                    s,
                    (at(l) + at(r)) * 0.5,
                    (at(r) - at(l)) * 0.5,
                    h,
                    if i == 0 { WHITE } else { INK },
                    LAMP,
                );
            }
        }
    }
    let ribbon = p + across * 0.09 - up * 0.424 + out * 0.073;
    panel(s, ribbon, across * 0.039, up * 0.206, 0xffbe48, LAMP);
}

pub(super) fn objective(s: &mut Scene, p: Vec2, hp: f32, time: f32) {
    // The atrium finish and its tile insets sit up to 44 mm above the deck.
    let foot = xyz(p, library::DECK + 0.05);
    let danger = hp <= 0.30;
    let (light, edge) = if danger {
        (0xff574b, 0xffbf72)
    } else {
        (0x42fbd3, 0x328afa)
    };
    let bob = (time * if danger { 5.2 } else { 2. }).sin();
    block(s, foot + Vec3::Y * 0.079, vec3(1.19, 0.16, 0.83), INK);
    block(s, foot + Vec3::Y * 0.227, vec3(0.91, 0.16, 0.61), RIM);
    block(s, foot + Vec3::Y * 0.365, vec3(1.08, 0.125, 0.78), INK);
    for side in [-1., 1.] {
        panel(
            s,
            foot + vec3(0., 0.22, 0.31 * side),
            Vec3::X * 0.39,
            Vec3::Y * 0.034,
            light,
            LAMP,
        );
        panel(
            s,
            foot + vec3(0.46 * side, 0.22, 0.),
            Vec3::Z * 0.245,
            Vec3::Y * 0.034,
            edge,
            LAMP,
        );
    }
    ring(s, foot + Vec3::Y * 0.012, 0.92, 0.038, light);
    ring(s, foot + Vec3::Y * 0.436, 0.32, 0.074, edge);
    ring(s, foot + Vec3::Y * (0.56 + 0.035 * bob), 0.26, 0.032, light);
    open_book(s, foot + Vec3::Y * (1.30 + 0.058 * bob), time, light, edge);
    for i in 0..6 {
        let angle = i as f32 * 2.4 + time * 0.64;
        let h = (i as f32 * 0.41 + time * 0.48).fract();
        let at = foot + xyz(dir(angle) * (0.31 + h * 0.62), 0.50 + h * 1.14);
        let radius = 0.037 * (h * PI).sin();
        let x = xyz(dir(angle), 0.) * radius;
        let y = Vec3::Y * radius * 1.65;
        panel(s, at, x + y, x - y, light, LAMP);
    }
}

fn gate(s: &mut Scene, foot: Vec3, pulse: f32) {
    // Thin luminous strips link the turnstiles across the lane. Keep
    // the central gap clear for the player, even during a slowdown pulse.
    for sign in [-1., 1.] {
        let end = foot + Vec3::X * (sign * 3.0);
        block(s, end + Vec3::Y * 0.23, vec3(0.22, 0.48, 0.52), RIM);
        block(s, end + Vec3::Y * 0.48, vec3(0.23, 0.053, 0.54), CYAN);
        let strip = foot + Vec3::X * (sign * 1.74);
        panel(
            s,
            strip + Vec3::Y * 0.009,
            Vec3::X * 1.18,
            Vec3::Z * 0.105,
            INK,
            SHELL,
        );
        for i in 0..6 {
            let at = strip + vec3((i as f32 - 2.5) * 0.38, 0.015, 0.);
            panel(
                s,
                at,
                Vec3::X * 0.11,
                vec3(sign * 0.05, 0., 0.082),
                CYAN,
                LAMP,
            );
        }
        if pulse > 0. {
            let line = strip + Vec3::Y * (pulse * 0.74);
            panel(s, line, Vec3::X * 1.18, Vec3::Y * 0.027, CYAN, LAMP);
        }
    }
    // Keep the gap visually open when no readers are passing through.
    for sign in [-1., 1.] {
        let post = foot + Vec3::X * sign * 0.48;
        block(s, post + Vec3::Y * 0.65, vec3(0.22, 1.04, 0.48), IVORY);
        block(s, post + Vec3::Y * 1.16, vec3(0.25, 0.15, 0.52), INK);
        for face in [-1., 1.] {
            let p = post + Vec3::Z * face * 0.246;
            panel(
                s,
                p + Vec3::Y * 0.68,
                Vec3::X * 0.067,
                Vec3::Y * 0.35,
                RIM,
                SHELL,
            );
            panel(
                s,
                p + Vec3::Y * 0.84 + Vec3::Z * face * 0.012,
                Vec3::X * 0.031,
                Vec3::Y * 0.14,
                CYAN,
                LAMP,
            );
            panel(
                s,
                post + vec3(0., 1.16, face * 0.268),
                Vec3::X * 0.086,
                Vec3::Y * 0.024,
                CYAN,
                LAMP,
            );
        }
        let half = 0.066 + 0.113 * pulse;
        let p = post + vec3(-sign * (0.105 + half), 0.79, 0.);
        block(s, p, vec3(2. * half, 0.43, 0.044), RIM);
        for side in [-1., 1.] {
            panel(
                s,
                p + Vec3::Z * side * 0.028,
                Vec3::X * half,
                Vec3::Y * 0.016,
                CYAN,
                LAMP,
            );
        }
    }
    if pulse > 0. {
        let r = 0.68 + (1. - pulse) * 2.65;
        ring(s, foot + Vec3::Y * 0.015, r, 0.13 * pulse, CYAN);
        for y in [0.37, 0.56, 0.75] {
            panel(
                s,
                foot + Vec3::Y * y,
                Vec3::X * 0.39,
                Vec3::Y * 0.029 * pulse,
                WHITE,
                LAMP,
            );
        }
    }
}

fn flying_book(s: &mut Scene, start: Vec3, target: Vec2, t: f32) {
    let end = xyz(target, floor(target) + 0.68);
    let path = |u: f32| start.lerp(end, u) + Vec3::Y * (3.4 * u * (1. - u));
    let p = path(t);
    let spin = Quat::from_rotation_y(t * TAU) * Quat::from_rotation_z(0.29 + 0.42 * (PI * t).sin());
    let x = spin * Vec3::X * 0.205;
    let y = spin * Vec3::Y * 0.048;
    let z = spin * Vec3::Z * 0.265;
    for sign in [-1., 1.] {
        panel(s, p + y * sign, x * 1.05, z * 1.04, ORANGE, LAMP);
        panel(s, p + z * sign, x, y, IVORY, LAMP);
        panel(
            s,
            p + x * sign,
            z,
            y,
            if sign > 0. { IVORY } else { INK },
            LAMP,
        );
    }
    let right = (end - start)
        .cross(Vec3::Y)
        .try_normalize()
        .unwrap_or(Vec3::X);
    for side in [-1., 1.] {
        let off = right * side * 0.105;
        let mut prev = p + off;
        for i in 1..=4 {
            let u = (t - i as f32 * 0.047).max(0.);
            if t == 0. {
                break;
            }
            let a = path(u) + off;
            let w = Vec3::Y * (0.009 * (5 - i) as f32);
            s.quad(
                [a - w * 0.7, prev - w, prev + w, a + w * 0.7],
                c(ORANGE),
                LAMP,
            );
            prev = a;
            if u == 0. {
                break;
            }
        }
    }
}

fn return_box(s: &mut Scene, foot: Vec3, pulse: f32, target: Option<Vec2>) {
    block(s, foot + Vec3::Y * 0.61, vec3(0.95, 0.95, 0.60), IVORY);
    block(s, foot + Vec3::Y * 1.26, vec3(1.01, 0.41, 0.65), INK);
    block(s, foot + Vec3::Y * 1.49, vec3(1.04, 0.085, 0.68), ORANGE);
    for side in [-1., 1.] {
        let q = foot + Vec3::Z * 0.332 * side;
        panel(
            s,
            q + Vec3::Y * 1.26,
            Vec3::X * 0.39,
            Vec3::Y * 0.113,
            ORANGE,
            LAMP,
        );
        panel(
            s,
            q + vec3(0., 1.26, 0.007 * side),
            Vec3::X * 0.345,
            Vec3::Y * 0.072,
            INK,
            SHELL,
        );
        let step = foot + vec3(0., 1.204, 0.393 * side);
        block(s, step, vec3(0.72, 0.043, 0.21), RIM);
        block(s, step + Vec3::Y * 0.055, vec3(0.45, 0.065, 0.145), IVORY);
        panel(
            s,
            step + vec3(0., 0.063, 0.079 * side),
            Vec3::X * 0.221,
            Vec3::Y * 0.03,
            ORANGE,
            LAMP,
        );
        // Three contrasting spines on the lower door.
        for (i, tint) in [RIM, ORANGE, INK].into_iter().enumerate() {
            let p = foot + vec3((i as f32 - 1.) * 0.15, 0.58, 0.307 * side);
            let h = [0.201, 0.25, 0.166][i];
            panel(
                s,
                p + Vec3::Y * (h - 0.18),
                Vec3::X * 0.063,
                Vec3::Y * h,
                tint,
                SHELL,
            );
            panel(
                s,
                p + vec3(0., -0.115, 0.008 * side),
                Vec3::X * 0.048,
                Vec3::Y * 0.018,
                WHITE,
                LAMP,
            );
        }
    }
    if pulse > 0.
        && let Some(q) = target
    {
        flying_book(s, foot + Vec3::Y * 1.62, q, 1. - pulse);
    }
}

fn speaker(s: &mut Scene, foot: Vec3, pulse: f32) {
    block(s, foot + Vec3::Y * 0.47, vec3(0.52, 0.71, 0.41), RIM);
    block(s, foot + Vec3::Y * 1.06, vec3(0.155, 0.67, 0.15), INK);
    let p = foot + Vec3::Y * 1.445;
    for sign in [-1., 1.] {
        let forward = Vec3::Z * sign;
        let at = |i: i32| {
            let (a, b) = (i as f32 * TAU / 10.).sin_cos();
            vec3(a, b, 0.)
        };
        let end = p + forward * 0.436;
        let r = 0.395 + pulse * 0.036;
        for i in 0..10 {
            let (u, v) = (at(i), at(i + 1));
            let a = end + u * r;
            let b = end + v * r;
            s.quad([p + u * 0.156, p + v * 0.156, b, a], c(IVORY), SHELL);
            let inner = end - forward * 0.01;
            let l = inner + u * (r - 0.052);
            let h = inner + v * (r - 0.052);
            s.quad([a, b, h, l], c(VIOLET), LAMP);
            let hub = end - forward * 0.089;
            s.quad([l, h, hub + v * 0.115, hub + u * 0.115], c(INK), SHELL);
            if i % 2 == 0 {
                s.quad(
                    [
                        hub,
                        hub + u * 0.115,
                        hub + v * 0.115,
                        hub + at(i + 2) * 0.115,
                    ],
                    c(VIOLET),
                    LAMP,
                );
            }
        }
        for j in -2..=2 {
            let base = foot + forward * 0.214 + vec3(j as f32 * 0.076, 0.466, 0.);
            let height = 0.055 + (2. - (j as f32).abs()) * (0.037 + pulse * 0.04);
            panel(s, base, Vec3::X * 0.022, Vec3::Y * height, VIOLET, LAMP);
        }
    }
    if pulse > 0. {
        let r = 0.53 + 3.1 * (1. - pulse);
        ring(
            s,
            foot + Vec3::Y * (0.095 + pulse * 1.29),
            r,
            0.093 * pulse,
            VIOLET,
        );
        ring(
            s,
            foot + Vec3::Y * (0.26 + pulse * 1.19),
            r * 0.8,
            0.058 * pulse,
            WHITE,
        );
    }
}

pub(super) fn tower(
    s: &mut Scene,
    kind: usize,
    p: Vec2,
    level: u8,
    pulse: f32,
    time: f32,
    target: Option<Vec2>,
) {
    let foot = xyz(p, floor(p) + 0.053);
    let tint = match kind {
        0 => CYAN,
        1 => ORANGE,
        _ => VIOLET,
    };
    ring(s, foot, 0.735, 0.038, tint);
    if level == 0 {
        let half = 0.21 + (time * 2.5).sin() * 0.018;
        let h = Vec3::Y * 0.008;
        panel(s, foot + h, Vec3::X * half, Vec3::Z * 0.045, tint, LAMP);
        panel(
            s,
            foot + h * 2.,
            Vec3::Z * half,
            Vec3::X * 0.045,
            tint,
            LAMP,
        );
        return;
    }
    block(s, foot + Vec3::Y * 0.058, vec3(1.235, 0.176, 0.789), INK);
    for side in [-1., 1.] {
        for i in -1..=1 {
            let bar = foot + vec3(0.208 * i as f32, 0.076, side * 0.401);
            panel(
                s,
                bar,
                Vec3::X * 0.086,
                Vec3::Y * 0.032,
                if i + 1 < i32::from(level) { tint } else { RIM },
                LAMP,
            );
        }
    }
    let pulse = pulse.clamp(0., 1.);
    match kind {
        0 => gate(s, foot, pulse),
        1 => return_box(s, foot, pulse, target),
        _ => speaker(s, foot, pulse),
    }
}
