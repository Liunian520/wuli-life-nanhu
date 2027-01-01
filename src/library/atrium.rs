//! A playable interpretation of the green courtyard. All dimensions are
//! relative to the original game deck. Only the first gallery is walkable.
use super::*;
mod detail;
mod foyer;
pub(super) mod furnishings;
pub(super) use detail::shade_floor;
const STONE: u32 = 0xe7dfcf;
const TRIM: u32 = 0xb6aea0;
const MAPLE: u32 = 0xb47950;
const RAIL: u32 = 0x536764;
const EDGE: f32 = 11.8;
const END: f32 = 16.5;
const LEVEL: f32 = 5.1;
const HEIGHT: f32 = 20.2;
const STAIR: f32 = 8.52;
const RUN: f32 = 0.345;
const STEPS: i32 = 32;
const LANDING: f32 = 1.65;

// Preserve the outside massing, roof support and world-space light well.
// A solid block here used to fill the entire space above the false ceiling.
pub(super) fn shell(s: &mut Scene) {
    for k in [-1., 1.] {
        s.cube(k * 29.75, 12.6, 0., 21.5, 15.2, 64.8, GLASS);
        s.cube(0., 12.6, k * 27.2, 38., 15.2, 10.4, GLASS);
    }
    s.cube(0., 20.1, 0., 38., 0.2, 44., STONE);
}

fn floor(s: &mut Scene) {
    s.floor(0., 0., 30.94, 69., 0.034, 0xb2b4ae);
    for i in -12..=12 {
        s.floor(i as f32 * 1.2, 0., 0.012, 69., 0.037, 0x999c94);
    }
    for j in -28..=28 {
        s.floor(0., j as f32 * 1.2, 30.8, 0.012, 0.037, 0x999c94);
    }
    for k in [-1., 1.] {
        s.floor(k * 11.59, 0., 0.12, 68.4, 0.042, 0x72776f);
        s.floor(0., k * 17.85, 30.8, 0.14, 0.041, 0x72776f);
        s.floor(0., k * 32.9, 5.2, 1.76, 0.041, 0x394f55);
        for j in -6..=6 {
            s.floor(0., k * 32.9 + j as f32 * 0.12, 5.16, 0.018, 0.044, 0x607477);
        }
        // Quieter, lower entrance bays. Keep the central floor continuous.
        s.cube(0., 4.95, k * 28.25, 31., 0.3, 12.5, IVORY);
        for x in [-5.9, 5.9] {
            s.cube(x, 2.43, k * 25.65, 0.63, 4.86, 0.63, STONE);
            s.cube(x, 0.21, k * 25.65, 0.67, 0.42, 0.67, TRIM);
        }
        for z in [18.8, 21.3, 24.15, 28.5, 31.6] {
            for x in [-4.65, 0., 4.65] {
                s.floor(x, k * z, 2.58, 0.15, 4.779, LIGHT);
            }
        }
    }
}

// One continuous, level gallery frames the void. The upper tiers carry
// progressively less detail, with deep reveals instead of inaccessible rooms.
fn tier(s: &mut Scene, level: i32) {
    let y = level as f32 * LEVEL;
    let near = level == 1;
    for k in [-1., 1.] {
        s.cube(
            k * (19. + EDGE) * 0.5,
            y - 0.15,
            0.,
            19. - EDGE,
            0.3,
            END * 2.,
            STONE,
        );
        s.cube(
            0.,
            y - 0.15,
            k * (22. + END) * 0.5,
            38.,
            0.3,
            22. - END,
            STONE,
        );
        s.floor(0., k * 19.22, 37.8, 5.35, y + 0.011, 0xc4c1b7);
        s.floor(k * 15.39, 0., 7.12, 32.95, y + 0.011, 0xbebdb5);
        s.cube(0., y + 2.37, k * 21.92, 38., 4.74, 0.19, 0x718284);
        s.cube(k * 18.84, y + 2.37, 0., 0.22, 4.74, 44., 0x829398);
        for j in -8..=8 {
            let u = j as f32 * 2.28;
            s.cube(u, y + 2.31, k * 21.78, 0.11, 4.62, 0.12, FRAME);
            for h in [1.01, 3.58] {
                s.cube(u, y + h, k * 21.80, 2.26, 0.085, 0.13, RAIL);
            }
        }
        for j in -9..=9 {
            let z = j as f32 * 2.29;
            s.cube(k * 18.69, y + 2.35, z, 0.14, 4.7, 0.11, FRAME);
            s.cube(k * 18.69, y + 3.53, z, 0.14, 0.084, 2.29, RAIL);
        }
        for j in -4..=4 {
            s.floor(j as f32 * 3.1, k * 19.8, 1.97, 0.16, y + 4.74, LIGHT);
            s.floor(k * 15.18, j as f32 * 3.7, 2., 0.18, y + 4.74, LIGHT);
        }
        // A pale limestone apron, framed glazing and green rail cap.
        let end_z = k * END;
        s.cube(0., y + 0.15, end_z, 2. * EDGE + 0.47, 1.20, 0.42, STONE);
        s.cube(0., y + 0.97, end_z, 2. * EDGE, 0.49, 0.064, 0x8ba8a1);
        s.cube(0., y + 1.24, end_z, 2. * EDGE, 0.075, 0.134, RAIL);
        s.cube(0., y - 0.435, end_z, 2. * EDGE, 0.13, 0.52, TRIM);
        for i in -7..=7 {
            s.cube(i as f32 * 1.54, y + 0.98, end_z, 0.045, 0.52, 0.085, RAIL);
        }
        let spans = if near {
            [(-END, LANDING), (LANDING + 2.65, END)]
        } else {
            [(-END, 0.), (0., END)]
        };
        for (a, b) in spans {
            let z = (a + b) * 0.5;
            let x = k * EDGE;
            s.cube(x, y + 0.15, z, 0.42, 1.2, b - a, STONE);
            s.cube(x, y - 0.435, z, 0.52, 0.13, b - a, TRIM);
            s.cube(x, y + 0.97, z, 0.064, 0.49, b - a, 0x8ba8a1);
            s.cube(x, y + 1.24, z, 0.134, 0.075, b - a, RAIL);
            let count = ((b - a) / 1.68).ceil() as i32;
            for n in 0..count {
                s.cube(
                    x,
                    y + 0.98,
                    a + (b - a) * n as f32 / count as f32,
                    0.085,
                    0.52,
                    0.045,
                    RAIL,
                );
            }
        }
        for z in [-13., -8., -3., 2., 7., 12.] {
            s.cube(k * 17.5, y + 0.45, z, 1.46, 0.9, 2.88, MAPLE);
            s.cube(k * 17.5, y + 0.96, z, 1.52, 0.095, 2.94, 0xefcd9f);
            if near {
                for side in [-1., 1.] {
                    let z = z + side * 0.72;
                    s.cube(k * 17.02, y + 1.14, z, 0.05, 0.26, 0.53, FRAME);
                    s.cube(k * 16.98, y + 1.14, z, 0.015, 0.22, 0.46, 0xadced3);
                    s.cube(k * 16.36, y + 0.45, z, 0.46, 0.09, 0.46, MAPLE);
                    s.cube(k * 16.36, y + 0.24, z, 0.09, 0.46, 0.09, FRAME);
                }
            }
        }
    }
}

fn stair(s: &mut Scene, k: f32) {
    let x = k * STAIR;
    let z0 = LANDING - RUN * STEPS as f32;
    let rise = LEVEL / STEPS as f32;
    for j in 0..STEPS {
        let y = (j + 1) as f32 * rise;
        let z = z0 + (j as f32 + 0.5) * RUN;
        s.cube(x, y - 0.17, z, 2.22, 0.34, RUN + 0.004, STONE);
        s.floor(x, z - 0.124, 2.1, 0.037, y + 0.007, 0x79796f);
        for sign in [-1., 1.] {
            let side = x + sign * 1.088;
            // A continuous collision skirt also catches players moving
            // sideways between the visible metal uprights.
            s.collider(vec3(side, y + 0.44, z), vec3(0.078, 1.12, RUN));
            if j % 3 == 0 {
                s.cube(side, y + 0.49, z, 0.045, 1., 0.045, RAIL);
            }
        }
    }
    for sign in [-1., 1.] {
        let side = x + sign * 1.088;
        for (dy, r, n) in [
            (1.032, 0.062, MAPLE),
            (0.56, 0.022, RAIL),
            (-0.095, 0.14, TRIM),
        ] {
            s.rod(
                vec3(side, dy + rise * 0.5, z0),
                vec3(side, LEVEL + dy + rise * 0.5, LANDING),
                r,
                r,
                n,
                6,
            );
        }
    }
    let inner = STAIR - 1.11;
    let w = EDGE - inner + 0.05;
    let mid = k * (inner + w * 0.5);
    s.cube(mid, LEVEL - 0.155, LANDING + 1.325, w, 0.31, 2.65, STONE);
    for (a, b, width, d) in [
        (inner, LANDING + 1.325, 0.11, 2.65),
        (inner + w * 0.5, LANDING + 2.65, w, 0.1),
        (
            (EDGE + STAIR + 1.12) * 0.5,
            LANDING,
            EDGE - STAIR - 1.12,
            0.11,
        ),
    ] {
        s.cube(k * a, LEVEL + 0.55, b, width, 1.10, d, 0x9ab6ad);
        s.cube(k * a, LEVEL + 1.124, b, width + 0.03, 0.075, d + 0.03, RAIL);
    }
}

fn canopy(s: &mut Scene) {
    // The light diffuser and the woven panels have their own daylight
    // response. A single quad per cloth keeps distant repetition cheap.
    let high = HEIGHT - 0.235;
    let quad = |p: Vec3, u: Vec3, v: Vec3| [p - u - v, p + u - v, p + u + v, p - u + v];
    s.quad(
        quad(vec3(0., high, 0.), Vec3::X * 11.62, Vec3::Z * 16.23),
        c(0xeafffa),
        -63.,
    );
    for j in -7..=7 {
        s.cube(j as f32 * 1.58, high - 0.13, 0., 0.119, 0.27, 32.5, RAIL);
    }
    for j in -10..=10 {
        s.cube(0., high - 0.095, j as f32 * 1.60, 23.32, 0.19, 0.105, RAIL);
    }
    let colors = [0x72b492, 0x85bd8c, 0x9bc79e, 0x64ab89, 0x85c19c];
    for a in -5_i32..=5 {
        for b in -6_i32..=6 {
            let x = a as f32 * 1.89;
            let z = b as f32 * 2.30;
            let h0 = 8.4 + ((a * 5 + b * 9).rem_euclid(7) as f32) * 0.77 + 0.18 * a.abs() as f32;
            let span = if (a + 2 * b).rem_euclid(4) == 0 {
                Vec3::Z
            } else {
                Vec3::X
            };
            let green = colors[(a * 13 + b * 7).rem_euclid(5) as usize];
            let center = vec3(x, (high + h0 - 0.28) * 0.5, z);
            s.quad(
                quad(center, span * 0.754, Vec3::Y * ((high - h0 - 0.28) * 0.5)),
                c(green),
                -64.,
            );
        }
    }
}

pub(super) fn planter(s: &mut Scene, x: f32, z: f32) {
    s.rod(vec3(x, 0.04, z), vec3(x, 0.5, z), 0.22, 0.315, 0xdfdbcc, 9);
    s.collider(vec3(x, 0.46, z), vec3(0.55, 0.88, 0.55));
    s.rod(
        vec3(x, 0.46, z),
        vec3(x, 0.511, z),
        0.26,
        0.27,
        0x614e3b,
        10,
    );
    furnishings::planter_surface(s, x, z);
    for j in 0..17 {
        let a = j as f32 * 2.4;
        let radius = 0.22 + (j % 5) as f32 * 0.048;
        let h = 0.84 + (j % 7) as f32 * 0.156;
        let p = vec3(x, 0.5, z);
        let q = p + vec3(a.cos() * radius, h - 0.51, a.sin() * radius);
        let v = vec3(-a.sin(), 0., a.cos()) * 0.125;
        let tip = q + vec3(a.cos() * 0.16, 0.072, a.sin() * 0.16);
        let n = [0x417655, 0x61925a, 0x7fa361, 0x487949][j % 4];
        let m = p.lerp(q, 0.71);
        furnishings::leaf(s, p, m, v, tip, n, j % 3 == 0);
    }
}

fn lounge(s: &mut Scene, k: f32) {
    for end in [-1., 1.] {
        let x = k * 8.07;
        let z = end * 13.68;
        s.cube(x, 0.225, z, 2.77, 0.32, 1.08, 0xadaea6);
        s.cube(x, 0.39, z, 2.81, 0.15, 1.12, 0xdadbd5);
        s.cube(x, 0.67, z + end * 0.45, 2.83, 0.62, 0.23, 0x973d54);
        s.cube(x, 0.095, z, 2.38, 0.13, 0.91, FRAME);
        for j in [-1., 1.] {
            s.cube(x + j * 1.42, 0.48, z, 0.125, 0.8, 1.13, 0x933c52);
        }
        furnishings::upholstery(s, x, z, end);
        planter(s, k * 8.14, end * 15.55);
        let x = k * 6.45;
        s.cube(x, 1.33, z + end * 0.64, 0.106, 2.65, 0.106, RAIL);
        s.cube(x, 2.13, z + end * 0.64, 0.14, 1.01, 0.14, LIGHT);
        s.cube(x, 2.69, z + end * 0.64, 0.141, 0.081, 0.141, RAIL);
        // Walnut screens follow the outer edge of the lower reading court.
        let z = end * 17.75;
        s.cube(k * 7.73, 0.667, z, 6.31, 1.26, 0.22, MAPLE);
        for i in 0..45 {
            s.cube(
                k * (4.66 + i as f32 * 0.139),
                0.67,
                z,
                0.04,
                1.19,
                0.245,
                0x906246,
            );
        }
        s.cube(k * 7.73, 1.326, z, 6.39, 0.08, 0.28, 0xe7b485);
    }
    for i in 0..3 {
        let x = k * (4.64 + i as f32 * 2.73);
        s.cube(x, LEVEL + 0.25, 19.44, 2.32, 0.47, 0.94, 0xb5afa0);
        s.cube(x, LEVEL + 0.7, 19.85, 2.32, 0.69, 0.226, 0x8f9f4b);
        s.cube(
            x + k * 1.12,
            LEVEL + 0.57,
            19.05,
            0.109,
            1.10,
            1.83,
            0x8f9f4b,
        );
    }
}

pub(super) fn build(s: &mut Scene) {
    floor(s);
    foyer::build(s);
    for n in 1..=3 {
        tier(s, n);
    }
    for k in [-1., 1.] {
        stair(s, k);
        lounge(s, k);
        detail::finish(s, k);
        for j in -3..=3 {
            let x = k * (EDGE + 0.22);
            let z = j as f32 * 5.34;
            s.cube(x, 9.98, z, 0.56, 19.96, 0.61, STONE);
            s.cube(x, 0.33, z, 0.63, 0.66, 0.69, TRIM);
        }
        for j in [-1, 1] {
            s.cube(j as f32 * 8.34, 10., k * 16.74, 0.49, 20., 0.54, STONE);
        }
    }
    canopy(s);
}
