//! The central bay reaches the doors. The reading wings stop short of
//! the columned exterior walkways and sit below the original upper storeys.
use super::*;

const END: f32 = 32.14;
const INNER: f32 = 15.5;
const ROWS: [f32; 6] = [3.5, 8.5, 13., 17.8, 24., 30.6];

pub(crate) fn inside(q: Vec2) -> bool {
    let q = q.abs();
    (q.x < INNER && q.y < DOOR + 0.05) || (q.x < WING_EDGE && q.y < END)
}

// Enter one of the longitudinal aisles via a gap between desk rows.
// Use the same sign when refreshing the route midway through a turn.
pub(crate) fn wing_exit(path: &mut Vec<Vec2>, q: Vec2, side: f32) {
    let turn = |x: f32, z: f32| CENTER + pt(x * q.x.signum(), z);
    let x = q.x.abs();
    let lane = if x < 22.85 {
        18.65
    } else if x < 31.3 {
        27.1
    } else {
        35.7
    };
    let end = side * ROWS[5];
    if (q.y - end).abs() > 0.42 {
        if (x - lane).abs() > 0.45 {
            let gap = ROWS
                .into_iter()
                .min_by(|a, b| (q.y.abs() - a).abs().total_cmp(&(q.y.abs() - b).abs()))
                .unwrap()
                * q.y.signum();
            if (q.y - gap).abs() > 0.42 {
                path.push(turn(x, gap));
            }
            path.push(turn(lane, gap));
        }
        path.push(turn(lane, end));
    }
    path.extend([turn(0., end), turn(0., side * 32.)]);
}

fn shell(s: &mut Scene, k: f32) {
    let mid = k * (INNER + WING_EDGE) * 0.5;
    let width = WING_EDGE - INNER;
    s.cube(k * 37.775, 2.55, 0., 0.45, 5.1, 64.8, GLASS);
    s.cube(mid, 4.95, 0., width, 0.3, 64.8, IVORY);
    s.floor(mid, 0., width + 0.09, END * 2., 0.034, 0xb2b4ae);
    for i in 13..=31 {
        s.floor(k * i as f32 * 1.2, 0., 0.012, 64.2, 0.037, 0x999c94);
    }
    for i in -26..=26 {
        s.floor(mid, i as f32 * 1.2, width, 0.012, 0.037, 0x999c94);
    }
    for x in [18.65, 27.1, 35.7] {
        for sign in [-1., 1.] {
            s.floor(k * x + sign * 0.91, 0., 0.058, 64.2, 0.039, 0x787d74);
        }
    }
    for end in [-1., 1.] {
        let z = end * END;
        s.cube(mid, 2.55, z, width + 0.09, 5.1, 0.45, GLASS);
        s.cube(mid, 2.45, z - end * 0.25, width, 4.9, 0.115, 0x94b3bb);
        for j in 0..=10 {
            s.cube(
                k * (15.75 + j as f32 * 2.14),
                2.4,
                z - end * 0.33,
                0.084,
                4.8,
                0.088,
                FRAME,
            );
        }
        for h in [0.77, 1.6, 3.71] {
            s.cube(mid, h, z - end * 0.31, width, 0.07, 0.099, FRAME);
        }
    }
}

// Low upholstered study booths by the glazing. The warmer west wing
// and cooler east wing can be distinguished from across the hall.
fn booth(s: &mut Scene, x: f32, z: f32, accent: u32) {
    atrium::shade_floor(s, x, z, 6.1, 3.9, 0.046);
    for sign in [-1., 1.] {
        let bx = x + sign * 1.6;
        s.cube(bx, 0.24, z, 0.91, 0.42, 2.6, accent);
        s.cube(bx + sign * 0.41, 0.79, z, 0.21, 0.82, 2.6, accent);
        for i in -1..=1 {
            s.cube(
                bx - sign * 0.1,
                0.48,
                z + i as f32 * 0.855,
                0.71,
                0.15,
                0.835,
                0xe6ded0,
            );
        }
    }
    s.cube(x, 0.78, z, 1.3, 0.077, 2.26, 0xe6ba88);
    atrium::furnishings::tabletop(s, x, z);
    s.cube(x, 0.4, z, 0.36, 0.78, 1.03, FRAME);
    for (i, n) in [BLUE, IVORY, 0xac6038].into_iter().enumerate() {
        s.cube(
            x + 0.03 * i as f32,
            0.84 + 0.042 * i as f32,
            z - 0.31,
            0.38,
            0.042,
            0.28,
            n,
        );
    }
}

fn lighting(s: &mut Scene, x: f32, z: f32) {
    for side in [-1., 1.] {
        s.cube(x + side * 1.79, 4.41, z, 0.029, 0.76, 0.029, FRAME);
    }
    s.cube(x, 4.02, z, 4.72, 0.17, 0.38, 0x607274);
    s.floor(x, z, 4.54, 0.274, 3.927, LIGHT);
    atrium::furnishings::diffuser(s, x, z);
}

pub(super) fn build(s: &mut Scene) {
    let mut rng = light::Seed(1391);
    for k in [-1., 1.] {
        shell(s, k);
        let accent = reading::zone(k);
        for end in [-1., 1.] {
            for dz in [5.8, 11., 15., 21., 27.] {
                let z = end * dz;
                let inner = 22.85 * k;
                let outer = 31.3 * k;
                for x in [inner, outer] {
                    lighting(s, x, z);
                }
                if dz == 11. || dz == 15. {
                    reading::stack(s, inner, z, &mut rng);
                    atrium::shade_floor(s, inner, z, 6.22, 1.66, 0.046);
                } else if dz == 21. {
                    reading::table(s, inner, z, end);
                    atrium::shade_floor(s, inner, z, 6.12, 3.06, 0.046);
                } else {
                    s.cube(inner, 2.4, z, 0.68, 4.8, 0.68, IVORY);
                    s.cube(inner, 0.5, z, 0.72, 0.99, 0.72, OAK);
                    s.cube(inner, 3.75, z, 0.73, 0.43, 0.73, accent);
                    for sign in [-1., 1.] {
                        atrium::planter(s, inner + sign * 1.04, z);
                    }
                }
                if dz == 5.8 || dz == 27. {
                    booth(s, outer, z, accent);
                } else {
                    reading::table(s, outer, z, k);
                    atrium::shade_floor(s, outer, z, 6.12, 3.06, 0.046);
                }
            }
        }
        for x in [22.85, 31.3] {
            lighting(s, k * x, 0.);
        }
        booth(s, k * 22.85, 0., accent);
        for sign in [-1., 1.] {
            atrium::planter(s, k * 31.3 + sign * 2., 0.);
        }
    }
}
