//! The outside flight and dining gallery share their landing elevation with
//! the existing slab. The west forecourt and flight dimensions are approximate.
use super::*;

pub(super) const LEVEL: f32 = 5.13;
const RISE: f32 = LEVEL / 30.;
const RUN: f32 = 0.38;
const LANDING: f32 = 1.8;
const POST: u32 = 0x435354;
const TILE: u32 = 0xddd9ce;
const NOSING: u32 = 0x8e928e;
const PITCH: f32 = 2.8;
const TOP_Z: f32 = -2.;
const BAR: f32 = -10.;

fn guard(s: &mut Scene, a: Vec3, b: Vec3) {
    let up = Vec3::Y;
    let n = (a.distance(b) / 1.18).ceil() as i32;
    for j in 0..=n {
        let p = a.lerp(b, j as f32 / n as f32);
        s.cube(p.x, p.y + 0.51, p.z, 0.073, 1.12, 0.073, POST);
    }
    for y in [0.32, 0.61, 1.06] {
        s.rod(a + up * y, b + up * y, 0.043, 0.043, POST, 6);
    }
    // Continuous low barrier along the rake, separate from the handrail tubes.
    let n = (a.distance(b) / 0.46).ceil() as i32;
    let d = (b - a).abs() / n as f32;
    for j in 0..n {
        let p = a.lerp(b, (j as f32 + 0.5) / n as f32);
        s.collider(p + up * 0.49, vec3(d.x + 0.075, 1.03 + d.y, d.z + 0.075));
    }
}

fn stair(s: &mut Scene, west: f32) {
    let x = west - PITCH;
    let length = RUN * 15.;
    let start = TOP_Z - 2. * length - LANDING;
    let width = 4.45;
    s.floor(x, start - 1.64, 5.8, 3.41, 0.047, TILE);
    for flight in 0..2 {
        let z = start + (length + LANDING) * flight as f32;
        let bottom = LEVEL * 0.5 * flight as f32;
        for j in 0..15 {
            let y = bottom + (j + 1) as f32 * RISE;
            let at = z + (j as f32 + 0.5) * RUN;
            s.cube(x, y * 0.5, at, width, y, RUN + 0.001, TILE);
            s.floor(x, at - RUN * 0.5 + 0.045, width, 0.052, y + 0.005, NOSING);
        }
        for side in [-1., 1.] {
            let u = x + side * (width * 0.5 - 0.05);
            let a = vec3(u, bottom + RISE, z);
            let b = vec3(u, bottom + LEVEL * 0.5, z + length);
            guard(s, a, b);
            if flight == 0 {
                guard(s, b, b + Vec3::Z * LANDING);
            }
        }
    }
    s.cube(
        x,
        LEVEL * 0.25,
        start + length + LANDING * 0.5,
        width,
        LEVEL * 0.5,
        LANDING,
        TILE,
    );
    s.cube(west - 2.55, LEVEL * 0.5, 0.25, 5.3, LEVEL, 4.5, TILE);
    let corner = vec3(west - 5., LEVEL, 2.4);
    guard(s, corner, vec3(west - 5., LEVEL, TOP_Z));
    guard(s, corner, vec3(west, LEVEL, 2.4));
    s.cube(west - 2.4, 8.26, 0.17, 5.68, 0.22, 5.2, CREAM);
    s.cube(west - 5.18, 8.23, 0.17, 0.14, 0.34, 5.2, JADE);
    s.cube(west - 2.44, 8.12, 0.17, 2.77, 0.07, 0.23, LAMP);
    // Navigation is two-dimensional. Keep vehicles and through paths out of the stair.
    s.wall(
        s.origin.x + west - 2.54,
        s.origin.z + (start + 2.5) * 0.5,
        5.12,
        2.5 - start,
    );
}

pub(super) fn upper(s: &mut Scene, p: Place) {
    let w = p.width;
    let d = p.depth;
    let west = -w * 0.5;
    stair(s, west);
    s.origin.y = LEVEL;
    s.floor(0., 0., w - 0.6, d - 0.6, 0.009, 0xdad5c6);
    for k in [-1., 1.] {
        s.cube(0., 1.71, k * (d * 0.5 - 0.15), w, 3.42, 0.29, 0xc6bfac);
        // Both sides of the door remain solid, never a full-width hidden box.
        let l = d * 0.5 - 2.;
        let z = k * (2. + l * 0.5);
        s.cube(west + 0.12, 1.72, z, 0.3, 3.44, l, CREAM);
        s.cube(west - 0.075, 1.64, z, 0.16, 1.92, l - 0.13, GLASS);
        s.cube(west - 0.1, 0.55, z, 0.43, 0.19, l, CREAM);
        for j in 0..=8 {
            s.cube(
                west - 0.17,
                1.64,
                k * (2. + j as f32 * l / 8.),
                0.12,
                2.1,
                0.12,
                IRON,
            );
        }
        s.cube(west - 0.05, 1.51, k * 2., 0.53, 3.02, 0.27, JADE);
        s.cube(west + 0.65, 1.28, k * 1.92, 1.26, 2.56, 0.082, GLASS);
        s.cube(west + 1.25, 1.28, k * 1.92, 0.08, 2.56, 0.11, IRON);
    }
    s.cube(west, 3.05, 0., 0.4, 0.82, 4., CREAM);
    s.cube(-west - 0.15, 1.72, 0., 0.32, 3.44, d, CREAM);
    // The seating is a playable approximation. Keep raised furniture out
    // of the ground-floor navigation mask, but retain its 3D contacts.
    let ground = s.walls.len();
    let (tint, menu) = menu(12);
    let pitch = counter_width(p);
    s.cube(0., 1.69, -16.85, w - 0.5, 3.38, 11., 0xc4ba9f);
    for (j, name) in menu.into_iter().enumerate() {
        counter(s, (j as f32 - 2.) * pitch, BAR, pitch, name, tint);
    }
    for j in -5_i32..=5 {
        if j == 0 {
            continue;
        }
        let x = j as f32 * 4.95;
        for z in [-4.8, 4.8, 10., 15.2, 20.] {
            table(s, x, z, if j % 2 == 0 { WOOD } else { tint });
        }
    }
    for j in -3..=3 {
        for z in [-6., 0., 6., 12., 18.] {
            s.cube(j as f32 * 8., 3.29, z, 3.84, 0.08, 0.29, LAMP);
        }
    }
    s.walls.truncate(ground);
    s.origin.y = 0.;
}

pub(super) fn at_counter(g: &Game) -> Option<Service> {
    let p = PLACES[12];
    let d = g.p - p.center;
    let pitch = counter_width(p);
    if (g.h - LEVEL).abs() < 0.08 && (0.0..3.45).contains(&(d.y - BAR)) && d.x.abs() < 2.5 * pitch {
        let j = (d.x / pitch).round() as i32 + 2;
        menu(12).1.get(j as usize).copied().map(Service::Food)
    } else {
        None
    }
}

pub(crate) fn stair_map(mid: Vec2, k: f32) {
    let p = PLACES[12];
    let at = mid + (p.center - pt(p.width * 0.5 + PITCH, 0.)) * k;
    let start = TOP_Z - 30. * RUN - LANDING;
    draw_rectangle(
        at.x - 2.35 * k,
        at.y + start * k,
        5.15 * k,
        (2.5 - start) * k,
        c(0xeae3d3),
    );
    for j in 0..6 {
        let y =
            at.y + (start + (j as f32 + 0.5) * 5. * RUN + if j >= 3 { LANDING } else { 0. }) * k;
        draw_line(at.x - 2.2 * k, y, at.x + 2.2 * k, y, 0.72, c(NOSING));
    }
}
