//! The municipal underpass is separate from the two campus frontages.
//! See docs/WENXI.md for the distinction from the Xiongchu Avenue crossing.
use super::*;
const WEST: f32 = -620.;
const LID: f32 = -415.;
const NORTH: f32 = 94.;
const SOUTH: f32 = 107.6;
const LENGTH: f32 = LID - WEST;
const X: f32 = (LID + WEST) * 0.5;
const Z: f32 = (NORTH + SOUTH) * 0.5;
const GREY: u32 = 0xb8bbb6;
const METAL: u32 = 0x33615c;

// Leave a real opening in the southern turf panel. Nobody crossing between
// Hui and Zhi should see grass, a road decal or another floor above the cut.
pub(super) fn turf(s: &mut Scene) {
    for (a, b) in [(-64., NORTH), (SOUTH, 1600.)] {
        s.floor(0., (a + b) * 0.5, 3200., b - a, -0.021, GRASS);
    }
    for (a, b) in [(-1600., WEST), (LID, 1600.)] {
        s.floor((a + b) * 0.5, Z, b - a, SOUTH - NORTH, -0.021, GRASS);
    }
}

fn road_y(x: f32) -> f32 {
    -0.27 - 5.85 * ((x - WEST) / (LENGTH - 24.)).clamp(0., 1.)
}
fn paint(s: &mut Scene, a: f32, b: f32, z: f32, w: f32, h: f32, col: u32) {
    let v = |x, side| vec3(x, road_y(x) + h, z + side * w * 0.5);
    s.quad(
        [v(a, -1.), v(b, -1.), v(b, 1.), v(a, 1.)],
        c(col),
        geometry::surface(col),
    );
}
fn wall_face(s: &mut Scene, z: f32) {
    let n = 60;
    let step = LENGTH / n as f32;
    for j in 0..n {
        let a = WEST + j as f32 * step;
        let b = a + step;
        let col = if j % 2 == 0 { 0x8f9696 } else { 0x929a99 };
        s.quad(
            [
                vec3(a, road_y(a) - 0.1, z),
                vec3(b, road_y(b) - 0.1, z),
                vec3(b, 0.56, z),
                vec3(a, 0.56, z),
            ],
            c(col),
            geometry::surface(col),
        );
        let h = 0.48 - road_y(a);
        s.cube(a, 0.48 - h * 0.5, z, 0.062, h, 0.11, 0x6b797a);
        s.cube(a, 1.46, z, 0.1, 1.99, 0.105, METAL);
        for k in 1..=7 {
            s.cube(
                a + step * k as f32 / 8.,
                1.47,
                z,
                0.025,
                1.74,
                0.028,
                0x55716a,
            );
        }
    }
    // The base facing Hui has recessed vertical slots under a solid coping.
    s.cube(X, 0.45, z, LENGTH, 1.04, 0.36, GREY);
    if z == SOUTH {
        s.cube(X, 0.16, z + 0.184, LENGTH, 0.26, 0.016, 0x717a7c);
        for j in 0..n * 8 {
            let x = WEST + (j as f32 + 0.5) * step / 8.;
            s.quad(
                [
                    vec3(x - 0.13, 0.03, z + 0.196),
                    vec3(x + 0.13, 0.03, z + 0.196),
                    vec3(x + 0.13, 0.30, z + 0.196),
                    vec3(x - 0.13, 0.30, z + 0.196),
                ],
                c(GREY),
                geometry::surface(GREY),
            );
        }
        s.cube(X, 0.64, z + 0.18, LENGTH, 0.69, 0.065, GREY);
    }
    s.cube(X, 0.99, z, LENGTH, 0.09, 0.45, 0xe4dfcd);
    for h in [1.09, 1.52, 2.22, 2.38] {
        s.cube(X, h, z, LENGTH, 0.052, 0.074, METAL);
    }
    s.collider(vec3(X, 1.17, z), vec3(LENGTH, 2.45, 0.17));
}

pub(super) fn build(s: &mut Scene) {
    // Bounds block campus routing. The four lanes below are public traffic,
    // deliberately excluded from the campus road graph.
    s.wall(X, Z, LENGTH + 0.42, SOUTH - NORTH + 0.53);
    for (a, b) in [(WEST, LID - 24.), (LID - 24., LID + 16.)] {
        paint(s, a, b, Z, SOUTH - NORTH, 0., 0x444b51);
        paint(s, a, b, Z, 0.36, 0.012, 0xaab4a9);
        for side in [-1., 1.] {
            paint(s, a, b, Z + 6.41 * side, 0.12, 0.012, 0xe1dfd4);
            paint(s, a, b, Z + 0.28 * side, 0.1, 0.018, 0xf2bb47);
        }
    }
    for j in 0..34 {
        let x = WEST + j as f32 * 6.;
        for side in [-1., 1.] {
            paint(s, x, x + 2.84, Z + 3.3 * side, 0.12, 0.024, 0xe3e2df);
        }
    }
    for z in [NORTH, SOUTH] {
        wall_face(s, z);
    }
    for z in [NORTH + 0.1, SOUTH - 0.1, Z] {
        s.cube(LID + 7., -3.12, z, 15., 6.22, 0.27, 0x4b5254);
    }
    s.cube(LID + 7., -0.36, Z, 15., 0.62, SOUTH - NORTH, 0x727c7c);
    s.cube(LID + 14., -3.06, Z, 0.6, 6.18, SOUTH - NORTH, 0x181f26);
    s.cube(LID, 0.34, Z, 0.58, 0.78, 14.04, GREY);
    for z in [Z - 3.3, Z + 3.3] {
        for i in 0..4 {
            s.cube(
                LID + 1. + i as f32 * 3.45,
                -0.75,
                z,
                1.6,
                0.09,
                0.32,
                0xffedbf,
            );
        }
    }
    for k in -3..=3 {
        s.cube(LID, 1.51, Z + k as f32 * 2.21, 0.12, 1.82, 0.12, METAL);
    }
    for y in [0.95, 1.4, 1.85, 2.31] {
        s.cube(LID, y, Z, 0.09, 0.075, 13.6, METAL);
    }
    s.collider(vec3(LID, 1.2, Z), vec3(0.22, 2.4, 13.7));
    // The near-side campus lane runs along the concrete parapet, then bends
    // around the portal to join the existing north/south crossing.
    // The approach to the name wall runs along the side street.
    s.floor(-513.5, 124., 9., 23., 0.027, 0x98958e);
    s.floor(-463.5, 110.69, 114., 5.85, 0.029, 0x82888c);
    road(s, pt(-516., 110.7), pt(-407., 110.7), 4.4);
    s.floor(-457., 79., 98., 4.5, 0.031, STONE);
    for x in [-498., -474., -451., -427.] {
        lamp(s, x, 79.8);
    }
    for x in [-498., -469., -440., -422.] {
        for z in [83.8, 110.7] {
            s.floor(x, z, 4., 0.114, 0.044, LINE);
        }
    }
    // Two transverse frames span only the municipal cut. The western
    // one is about 34 m from the one opposite the supermarket.
    for x in [-484., -450.] {
        gantry(s, x);
    }
    // Dark display on the frame. No inferred message or clearance value.
    s.cube(-484.19, 3.38, Z, 0.25, 1.39, 9.16, 0x4b5354);
    s.cube(-484.33, 3.38, Z, 0.063, 1.25, 8.98, 0x222628);
    // Striped clearance bar at the mouth, clear of both side roads.
    for z in [NORTH - 0.4, SOUTH + 0.4] {
        s.wall(-517., z, 0.28, 0.28);
        for i in 0..8 {
            s.cube(
                -517.,
                0.28 + i as f32 * 0.56,
                z,
                0.28,
                0.56,
                0.28,
                stripe(i),
            );
        }
    }
    for i in 0..24 {
        s.cube(
            -517.,
            4.62,
            Z + (i as f32 - 11.5) * 0.61,
            0.28,
            0.28,
            0.61,
            stripe(i),
        );
    }
}

fn stripe(i: i32) -> u32 {
    if i % 2 == 0 { 0x2c2d2b } else { 0xe8ad30 }
}

fn gantry(s: &mut Scene, x: f32) {
    for z in [NORTH - 0.44, SOUTH + 0.44] {
        s.cube(x, 1.69, z, 0.24, 3.36, 0.24, 0xa6adae);
        s.wall(x, z, 0.24, 0.24);
    }
    for y in [2.98, 3.42] {
        s.cube(x, y, Z, 0.24, 0.11, 14.72, 0xb9bebd);
    }
    for j in 0..16 {
        let z = NORTH - 0.31 + j as f32 * 0.89;
        s.rod(
            vec3(x, 2.98, z),
            vec3(x, 3.42, z + 0.44),
            0.048,
            0.048,
            0xb6bcbb,
            5,
        );
        s.rod(
            vec3(x, 3.42, z + 0.44),
            vec3(x, 2.98, z + 0.89),
            0.048,
            0.048,
            0xb6bcbb,
            5,
        );
    }
}

pub(crate) fn map(mid: Vec2, k: f32, inset: bool) {
    let west = if inset { -610. } else { WEST };
    let a = mid + pt(west, NORTH) * k;
    draw_rectangle(a.x, a.y, (LID - west) * k, (SOUTH - NORTH) * k, c(0x535f62));
    let line = |p: Vec2, q: Vec2, width: f32, color| {
        let (a, b) = (mid + p * k, mid + q * k);
        draw_line(a.x, a.y, b.x, b.y, (width * k).max(0.65), c(color));
    };
    line(pt(west, Z), pt(LID, Z), 0.82, 0xeac779);
    for z in [NORTH, SOUTH] {
        line(pt(west, z), pt(LID, z), 1.4, METAL);
    }
    line(pt(LID, NORTH), pt(LID, SOUTH), 1.5, METAL);
    super::pocket::map(mid, k);
    life::stair_map(mid, k);
}
