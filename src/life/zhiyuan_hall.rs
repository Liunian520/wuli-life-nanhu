//! The outside flight and dining gallery share their landing elevation with
//! the existing slab. The west forecourt and flight dimensions are approximate.
use super::*;

pub(super) const LEVEL: f32 = 5.13;
// The street video shows two low risers in front of three glazed bays.
// Their dimensions are fitted to the existing street and dining floor.
const STEP: f32 = 0.14;
const PORCH: f32 = STEP * 2.;
const DOORS: [f32; 3] = [5.85, 10.15, 14.45];
const JAMB: f32 = 1.65;
const RUN: f32 = 0.38;
const WIDTH: f32 = 2.72;
const FOOT: f32 = -8.5;
const TURN: f32 = FOOT - RUN * 15.;
const BACK: f32 = TURN - 2.8;
const EXIT: f32 = FOOT + 3.9;
const METAL: u32 = 0xb9bec2;
const POST: u32 = 0x90979b;
const TILE: u32 = 0xddd9ce;
const NOSING: u32 = 0x805851;
const STRINGER: u32 = 0x9b524f;
const RAIL: u32 = 0xc5c7c6;
const BAR: f32 = -10.;

fn guard(s: &mut Scene, a: Vec3, b: Vec3) {
    let up = Vec3::Y;
    // A red sloping base below the metal rails is visible at the foot.
    // The stepped contact surface and continuous guard are kept separate.
    let offset = Vec3::X * 0.078;
    let low = Vec3::Y * 0.225;
    let high = Vec3::Y * 0.055;
    let saved = s.solids.take();
    for side in [-1., 1.] {
        let d = offset * side;
        s.face(
            [a + d - low, b + d - low, b + d + high, a + d + high],
            c(STRINGER),
        );
    }
    for (delta, color) in [(high, 0xbc7772), (-low, STRINGER)] {
        s.face(
            [
                a - offset + delta,
                b - offset + delta,
                b + offset + delta,
                a + offset + delta,
            ],
            c(color),
        );
    }
    for end in [a, b] {
        s.face(
            [
                end - offset - low,
                end + offset - low,
                end + offset + high,
                end - offset + high,
            ],
            c(STRINGER),
        );
    }
    let n = (a.distance(b) / 1.18).ceil() as i32;
    for j in 0..=n {
        let p = a.lerp(b, j as f32 / n as f32);
        s.rod(p, p + up * 1.06, 0.037, 0.037, RAIL, 8);
        s.rod(p + up * 0.055, p + up * 0.115, 0.064, 0.064, POST, 8);
    }
    for (y, r) in [(0.32, 0.019), (0.61, 0.019), (1.06, 0.043)] {
        s.rod(a + up * y, b + up * y, r, r, RAIL, 8);
    }
    s.solids = saved;
    // Continuous low barrier along the rake, separate from the handrail tubes.
    let n = (a.distance(b) / 0.46).ceil() as i32;
    let d = (b - a).abs() / n as f32;
    for j in 0..n {
        let p = a.lerp(b, (j as f32 + 0.5) / n as f32);
        s.collider(p + up * 0.49, vec3(d.x + 0.075, 1.03 + d.y, d.z + 0.075));
    }
}

// The street photo shows the grey spandrel wrapping around the stair,
// with a high divided window over the sign. Keep the decoration on the
// existing wall and glazing contacts, clear of the stair and upper doorway.
fn stair_corner(s: &mut Scene, outer: f32, lane: f32) {
    let saved = s.solids.take();
    let cladding = 0xabaeb1;
    let joint = 0x777f87;
    let center = (BACK + FOOT) * 0.5;
    let depth = FOOT - BACK;
    // Two continuous rows of side windows separated by the opaque band.
    s.cube(outer, 4.58, center, 0.23, 1.34, depth, cladding);
    s.cube(outer, 8.43, center, 0.24, 0.42, depth, cladding);
    for y in [3.93, 4.58, 5.23] {
        s.cube(outer - 0.12, y, center, 0.021, 0.025, depth, joint);
    }
    for j in 0..=5 {
        let z = BACK + depth * j as f32 / 5.;
        s.cube(outer - 0.12, 4.58, z, 0.021, 1.34, 0.026, joint);
    }
    for z in [BACK + 0.32, FOOT - 0.32] {
        s.cube(outer, 4.34, z, 0.29, 8.55, 0.64, cladding);
        for j in 1..=12 {
            let y = 0.03 + j as f32 * 0.65;
            s.cube(outer - 0.151, y, z, 0.02, 0.019, 0.64, joint);
        }
    }
    // Upper transom faces down the colonnade, above the old sign.
    s.cube(lane, 4.1, FOOT + 0.102, WIDTH, 2.30, 0.051, cladding);
    for y in [3.93, 4.58, 5.23] {
        s.cube(lane, y, FOOT + 0.134, WIDTH, 0.022, 0.019, joint);
    }
    s.cube(lane, 6.73, FOOT + 0.12, WIDTH, 2.96, 0.056, 0x66848a);
    for x in [
        lane - WIDTH * 0.5 + 0.065,
        lane + 0.37,
        lane + WIDTH * 0.5 - 0.065,
    ] {
        s.cube(x, 6.73, FOOT + 0.178, 0.09, 2.97, 0.093, METAL);
    }
    for y in [5.29, 8.17] {
        s.cube(lane, y, FOOT + 0.178, WIDTH, 0.089, 0.095, METAL);
    }
    s.cube(lane, 8.43, FOOT + 0.1, WIDTH, 0.42, 0.12, cladding);
    // Glazing turns the corner toward the first column. The existing wall
    // behind it still closes this side of the upper landing.
    let side = lane + WIDTH * 0.5;
    let z = (FOOT + EXIT) * 0.5;
    let span = EXIT - FOOT;
    s.cube(side - 0.09, 4.62, z, 0.095, 1.26, span, cladding);
    s.cube(side - 0.09, 6.73, z, 0.095, 2.96, span, 0x587880);
    for i in 0..=3 {
        let v = FOOT + span * i as f32 / 3.;
        s.cube(side - 0.159, 6.73, v, 0.078, 2.96, 0.076, METAL);
        s.cube(side - 0.145, 4.62, v, 0.02, 1.26, 0.022, joint);
    }
    for y in [5.29, 8.17] {
        s.cube(side - 0.159, y, z, 0.078, 0.085, span, METAL);
    }
    s.solids = saved;
}

// From the portico, take the lane beside the outside windows towards the
// courts. Turn across the shared landing and come back beside the hall.
// Both runs stay outside the main floor slab so there is no low ceiling.
fn stair(s: &mut Scene, west: f32) {
    let outer = west - 2. * WIDTH;
    let middle = west - WIDTH;
    let bottom_lane = middle - WIDTH * 0.5;
    let top_lane = middle + WIDTH * 0.5;
    for (x, from, sign, bottom, top) in [
        (bottom_lane, FOOT, -1., PORCH, LEVEL * 0.5),
        (top_lane, TURN, 1., LEVEL * 0.5, LEVEL),
    ] {
        let rise = (top - bottom) / 15.;
        for j in 0..15 {
            let y = bottom + (j + 1) as f32 * rise;
            let edge = from + sign * j as f32 * RUN;
            let z = edge + sign * RUN * 0.5;
            // Only the exposed riser is red. Looking down from the
            // landing, the return has a pale enclosure under its rake.
            let base = y - rise;
            s.cube(x, base * 0.5, z, WIDTH, base, RUN + 0.001, 0xdedcd5);
            s.cube(x, base + rise * 0.5, z, WIDTH, rise, RUN + 0.001, 0x985852);
            s.floor(x, z, WIDTH, RUN, y + 0.003, 0xb0bdc2);
            s.floor(x, edge + sign * 0.042, WIDTH, 0.075, y + 0.007, NOSING);
        }
        for side in [-1., 1.] {
            let u = x + side * (WIDTH * 0.5 - 0.08);
            guard(
                s,
                vec3(u, bottom + rise, from),
                vec3(u, top, from + sign * 15. * RUN),
            );
        }
    }
    s.cube(
        middle,
        LEVEL * 0.25,
        (BACK + TURN) * 0.5,
        WIDTH * 2.,
        LEVEL * 0.5,
        TURN - BACK,
        TILE,
    );
    s.cube(middle, 4.35, BACK, WIDTH * 2., 8.7, 0.19, CREAM);
    s.cube(
        top_lane,
        LEVEL * 0.5,
        (FOOT + EXIT) * 0.5,
        WIDTH,
        LEVEL,
        EXIT - FOOT,
        TILE,
    );
    s.cube(
        middle,
        4.23,
        (FOOT + EXIT) * 0.5,
        0.12,
        8.46,
        EXIT - FOOT,
        CREAM,
    );
    s.cube(top_lane, LEVEL + 1.62, EXIT, WIDTH, 3.24, 0.15, GLASS);
    // The visible return beside the entrance has metal-framed glazing.
    // No evidence for a passage behind this panel.
    let finish = s.solids.take();
    let mid_z = (FOOT + EXIT) * 0.5;
    let height = 2.95 - PORCH;
    let panel_y = PORCH + height * 0.5;
    s.cube(
        middle - 0.078,
        panel_y,
        mid_z,
        0.032,
        height,
        EXIT - FOOT,
        0x74898d,
    );
    for j in 0..=3 {
        let z = FOOT + (EXIT - FOOT) * j as f32 / 3.;
        s.cube(middle - 0.109, panel_y, z, 0.052, height, 0.079, RAIL);
    }
    for y in [PORCH + 0.064, 2.89] {
        s.cube(middle - 0.111, y, mid_z, 0.061, 0.104, EXIT - FOOT, RAIL);
    }
    for u in [0.33, 0.67] {
        s.cube(
            middle + u * WIDTH,
            1.61,
            FOOT - 0.028,
            0.024,
            2.65,
            0.046,
            0x686863,
        );
    }
    s.cube(top_lane, 0.355, FOOT - 0.029, WIDTH, 0.135, 0.06, 0x8a8277);
    s.solids = finish;

    // The entrance is tucked under the colonnade. Keep the glazing open
    // between mullions visually, with one continuous contact surface.
    s.collider(
        vec3(outer, 4.3, (BACK + FOOT) * 0.5),
        vec3(0.13, 8.6, FOOT - BACK),
    );
    for i in 0..=5 {
        let z = BACK + (FOOT - BACK) * i as f32 / 5.;
        s.cube(outer, 4.27, z, 0.19, 8.54, 0.126, METAL);
    }
    for y in [0.42, 2.48, 3.88, 5.28, 6.55, 8.19] {
        s.cube(outer, y, (BACK + FOOT) * 0.5, 0.17, 0.1, FOOT - BACK, METAL);
    }
    s.cube(
        outer,
        0.22,
        (BACK + FOOT) * 0.5,
        0.23,
        0.44,
        FOOT - BACK,
        CREAM,
    );
    s.cube(bottom_lane, 5.85, FOOT, WIDTH, 5.8, 0.17, CREAM);
    stair_corner(s, outer, bottom_lane);
    s.cube(bottom_lane, 3.58, FOOT + 0.13, 2.68, 0.87, 0.13, 0xe7e5dd);
    for side in [-1., 1.] {
        s.cube(
            bottom_lane,
            3.58 + side * 0.43,
            FOOT + 0.19,
            2.68,
            0.036,
            0.036,
            POST,
        );
        s.cube(
            bottom_lane + side * 1.32,
            3.58,
            FOOT + 0.19,
            0.036,
            0.86,
            0.036,
            POST,
        );
    }
    s.lettering(
        "南二食堂",
        vec3(bottom_lane, 3.58, FOOT + 0.205),
        2.42,
        0.69,
        0x343a40,
    );
    for u in [outer, middle] {
        s.cube(u, 1.49, FOOT, 0.16, 2.98, 0.29, IRON);
    }
    s.wall(
        s.origin.x + middle,
        s.origin.z + (BACK + FOOT) * 0.5,
        2. * WIDTH,
        FOOT - BACK,
    );
    s.wall(
        s.origin.x + top_lane,
        s.origin.z + (FOOT + EXIT) * 0.5,
        WIDTH,
        EXIT - FOOT,
    );
}

fn portico(s: &mut Scene, west: f32) {
    let outer = west - 2. * WIDTH;
    let mid = west - WIDTH;
    let end = 18.;
    s.cube(
        mid,
        8.82,
        (BACK + end) * 0.5,
        WIDTH * 2. + 0.52,
        0.42,
        end - BACK + 0.36,
        CREAM,
    );
    s.cube(
        outer - 0.17,
        8.65,
        (BACK + end) * 0.5,
        0.17,
        0.31,
        end - BACK + 0.36,
        METAL,
    );
    let z = (FOOT + end) * 0.5;
    let lip = outer - 0.27;
    s.cube(mid, STEP, z, WIDTH * 2. + 0.54, PORCH, end - FOOT, TILE);
    s.cube(lip - 0.26, STEP * 0.5, z, 0.52, STEP, end - FOOT, 0xb9b4ac);
    for (x, h) in [(lip, PORCH), (lip - 0.52, STEP)] {
        s.floor(x + 0.035, z, 0.065, end - FOOT, h + 0.005, 0x8e8982);
    }
    for j in 1..22 {
        s.floor(
            mid,
            FOOT + j as f32 * 1.2,
            WIDTH * 2. + 0.54,
            0.015,
            PORCH + 0.003,
            0xafa99e,
        );
    }
    for dz in [-3.35, 3.7, 8., 12.3, 16.6] {
        let x = outer + 0.44;
        let at = |h| vec3(x, h, dz);
        s.rod(at(PORCH), at(8.66), 0.39, 0.39, METAL, 14);
        for y in [0.35, 0.48, 1.63, 3.52, 6.92, 8.54] {
            let r = if y < 0.5 { 0.54 } else { 0.408 };
            s.rod(at(y - 0.06), at(y + 0.06), r, r, 0x8a8581, 14);
        }
        for y in [0.62, 1.09, 2.81, 4.46, 5.63, 7.92] {
            s.rod(at(y), at(y + 0.018), 0.396, 0.396, 0x7e8585, 14);
        }
        s.floor(mid, dz, WIDTH * 2., 0.16, PORCH + 0.006, 0xb7998b);
        s.collider(at(4.32), vec3(0.8, 8.64, 0.8));
        s.wall(s.origin.x + x, s.origin.z + dz, 0.83, 0.83);
        s.cube(mid, 8.5, dz, WIDTH * 2., 0.22, 0.32, METAL);
    }
    // Separate street doors to the ground floor, clear of the service wall.
    let mut a = -23.;
    for b in DOORS.into_iter().map(|z| z - JAMB).chain([23.]) {
        let z = (a + b) * 0.5;
        s.solid(west + 0.15, z, 0.3, b - a, 4.9, GLASS);
        let n = ((b - a) / 1.85).ceil() as usize;
        for j in 0..=n {
            s.cube(
                west - 0.045,
                2.42,
                a + (b - a) * j as f32 / n as f32,
                0.15,
                4.84,
                0.105,
                METAL,
            );
        }
        a = b + 2. * JAMB;
    }
    for dz in DOORS {
        // Half-height transition back down to the existing interior floor.
        s.cube(west + 0.53, STEP * 0.5, dz, 0.54, STEP, JAMB * 2., TILE);
        s.cube(west, 3.83, dz, 0.43, 1.96, JAMB * 2., GLASS);
        s.cube(west - 0.17, 2.92, dz, 0.28, 0.19, 3.46, METAL);
        for k in [-1., 1.] {
            s.cube(
                west - 0.13,
                1.51,
                dz + k * (JAMB - 0.07),
                0.23,
                2.78,
                0.15,
                METAL,
            );
        }
    }
    // The units behind the columns have paired, vertically stacked fans.
    for dz in [-3.58, -2.19, -0.8] {
        s.solid(west - 0.43, dz, 0.78, 1.28, 1.93, 0xd4d1bf);
        for y in [0.69, 1.49] {
            let center = vec3(west - 0.83, y, dz);
            s.rod(center, center - Vec3::X * 0.045, 0.356, 0.356, 0x595f61, 16);
            for j in -4..=4 {
                let h = j as f32 * 0.081;
                let span = (0.356_f32.powi(2) - h * h).sqrt() * 2.;
                s.cube(west - 0.89, y + h, dz, 0.024, 0.022, span, METAL);
            }
        }
        for j in -4..=4 {
            s.cube(
                west - 0.92,
                1.04,
                dz + j as f32 * 0.15,
                0.024,
                1.77,
                0.022,
                0xb8b2a0,
            );
        }
        for y in [0.31, 1.06, 1.9] {
            s.cube(west - 0.92, y, dz, 0.032, 0.041, 1.29, 0xb8b2a0);
        }
    }
    for h in [1.97, 3.32] {
        s.cube(west - 0.13, h, -1.99, 0.105, 0.069, 11.94, METAL);
    }
    s.cube(west - 0.24, 4.29, DOORS[1], 0.32, 1.28, 12.2, CREAM);
    s.yaw = std::f32::consts::FRAC_PI_2;
    s.lettering(
        "智苑食堂",
        vec3(DOORS[1], 4.29, -west + 0.415),
        7.35,
        1.09,
        0x343a40,
    );
    s.yaw = 0.;
}

pub(super) fn upper(s: &mut Scene, p: Place) {
    let w = p.width;
    let d = p.depth;
    let west = -w * 0.5;
    stair(s, west);
    portico(s, west);
    s.origin.y = LEVEL;
    s.floor(0., 0., w - 0.6, d - 0.6, 0.009, 0xdad5c6);
    for k in [-1., 1.] {
        s.cube(0., 1.71, k * (d * 0.5 - 0.15), w, 3.42, 0.29, 0xc6bfac);
    }
    for (a, b) in [(-d * 0.5, FOOT), (EXIT, d * 0.5)] {
        let l = b - a;
        let z = (a + b) * 0.5;
        s.cube(west + 0.12, 1.72, z, 0.3, 3.44, l, CREAM);
        s.cube(west - 0.075, 1.62, z, 0.16, 2.62, l - 0.14, GLASS);
        let n = (l / 1.84).ceil() as usize;
        for j in 0..=n {
            s.cube(
                west - 0.17,
                1.63,
                a + j as f32 * l / n as f32,
                0.12,
                2.72,
                0.105,
                METAL,
            );
        }
    }
    for z in [FOOT, EXIT] {
        s.cube(west, 1.55, z, 0.35, 3.1, 0.22, METAL);
    }
    s.cube(
        west,
        3.16,
        (FOOT + EXIT) * 0.5,
        0.41,
        0.62,
        EXIT - FOOT,
        CREAM,
    );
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
    let x = p.center.x - p.width * 0.5 - WIDTH;
    let at = |u, z| mid + pt(x + u, p.center.y + z) * k;
    for dz in DOORS {
        let (a, b) = (at(-WIDTH, dz), at(WIDTH, dz));
        draw_line(a.x, a.y, b.x, b.y, (k * JAMB * 2.).max(0.85), c(TILE));
    }
    let start = at(-WIDTH, BACK);
    draw_rectangle(start.x, start.y, 2. * WIDTH * k, (FOOT - BACK) * k, c(TILE));
    for j in 0..6 {
        let z = FOOT - (j as f32 + 0.5) * RUN * 2.5;
        let a = at(-WIDTH, z);
        draw_line(a.x, a.y, a.x + 2. * WIDTH * k, a.y, 0.72, c(NOSING));
    }
    // U-shaped trace follows the two flights, ending at the upper hall.
    let path = [
        at(-WIDTH * 0.5, FOOT),
        at(-WIDTH * 0.5, TURN - 1.4),
        at(WIDTH * 0.5, TURN - 1.4),
        at(WIDTH * 0.5, FOOT + 1.95),
        at(WIDTH, FOOT + 1.95),
    ];
    for line in path.windows(2) {
        let [a, b] = [line[0], line[1]];
        draw_line(a.x, a.y, b.x, b.y, 0.91, c(IRON));
    }
}
