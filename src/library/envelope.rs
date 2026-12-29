//! Library envelope. Bay numbers are read left-to-right from outside each face.
use super::*;
mod roof;

const WHITE_STONE: u32 = 0xf6f3eb;
const COPPER: u32 = 0xaa6039;
const DARK: u32 = 0x603722;
const SILL: f32 = 5.1;
const PITCH: f32 = 4.9;
const BACK: f32 = 32.46;
const GRID: f32 = 1.5;
const SOUTH: [&[(usize, usize)]; 10] = [
    &[],
    &[(8, 13), (44, 50)],
    &[],
    &[(0, 10), (38, 46)],
    &[(20, 31)],
    &[(46, 57)],
    &[(34, 43)],
    &[(17, 25)],
    &[(0, 8), (32, 40)],
    &[],
];
const NORTH: [&[(usize, usize)]; 10] = [
    &[],
    &[],
    &[],
    &[(13, 25)],
    &[(40, 49)],
    &[(7, 16)],
    &[(46, 57)],
    &[(0, 13)],
    &[(34, 43)],
    &[],
];

// The slab edge disappears between some rows, leaving two-storey openings.
fn joint(south: bool, row: usize) -> &'static [(usize, usize)] {
    match (south, row) {
        (true, 2) => &[(0, 5), (53, 57)],
        (true, 3) => &[(47, 57)],
        (true, 7) => &[(0, 8)],
        (true, 8) => &[(50, 57)],
        (true, 9) => &[(13, 19)],
        (false, 1) => &[(3, 13), (46, 57)],
        (false, 4) => &[(7, 12), (27, 31)],
        (false, 6) => &[(0, 4), (29, 36)],
        (false, 7) => &[(21, 29)],
        (false, 8) => &[(46, 57)],
        (false, 9) => &[(10, 18)],
        _ => &[],
    }
}

fn grid(i: usize) -> f32 {
    match i {
        0 => -HALF_WIDTH,
        57 => HALF_WIDTH,
        _ => (i as f32 - 28.5) * GRID,
    }
}

// Each uninterrupted run has a full-depth slab and reveal on both sides.
fn bands(s: &mut Scene, k: f32, row: usize, recess: f32) {
    let omitted = joint(k > 0., row);
    let y = SILL + PITCH * row as f32;
    let mut start = None;
    for i in 0..=57 {
        let cut = i == 57
            || (grid(i) + 0.75).abs() < recess
            || omitted.iter().any(|&(a, b)| (a..b).contains(&i));
        if !cut {
            start.get_or_insert(i);
        } else if let Some(left) = start.take() {
            let (a, b) = (grid(left), grid(i));
            s.cube(
                k * (a + b) * 0.5,
                y + 0.67,
                k * (BACK + HALF_DEPTH) * 0.5,
                b - a,
                1.34,
                HALF_DEPTH - BACK,
                WHITE_STONE,
            );
        }
    }
}

// Projecting bottom-hung lights along the dark curtain-wall strips.
fn vent(s: &mut Scene, k: f32, x: f32, y: f32) {
    let top = vec3(x, y + 0.97, k * (BACK + 0.06));
    let bottom = vec3(x, y, k * (BACK + 0.59));
    for (half, offset, col) in [(0.6, 0., 0x344144), (0.515, 0.04, 0xddebed)] {
        let dx = Vec3::X * half;
        let dz = Vec3::Z * k * offset;
        let a = bottom + dz + Vec3::Y * (offset * 3.);
        let b = top + dz - Vec3::Y * (offset * 3.);
        s.quad(
            [a - dx, a + dx, b + dx, b - dx],
            c(col),
            if offset > 0. { 11. } else { 0. },
        );
    }
}

fn facade(s: &mut Scene, k: f32) {
    let south = k > 0.;
    let slots = if south { SOUTH } else { NORTH };
    for (row, openings) in slots.iter().enumerate() {
        let y = SILL + row as f32 * PITCH;
        let recess = if south && row < 3 {
            13.5
        } else if !south && row < 2 {
            22.5
        } else {
            0.
        };
        bands(s, k, row, recess);
        for j in 0..=57 {
            let x = (j as f32 - 28.5) * GRID;
            if x.abs() < recess {
                continue;
            }
            let mut distance = 8;
            for &(a, b) in *openings {
                if (a..=b).contains(&j) {
                    if j < b && (x + 0.75).abs() < 39.8 && (j + row) % 3 != 0 {
                        vent(s, k, k * (x + 0.75), y + 1.53);
                    }
                    distance = 0;
                    break;
                }
                distance = distance.min(j.abs_diff(a).min(j.abs_diff(b)));
            }
            if distance == 0 {
                continue;
            }
            // Where the sill is absent, both rows share one continuous fin.
            // A single depth avoids an exposed step at the missing joint.
            let linked = |r| joint(south, r).iter().any(|&(a, b)| (a..=b).contains(&j));
            let mut lower = row;
            let mut upper = row;
            while lower > 0 && linked(lower) {
                lower -= 1;
            }
            while upper + 1 < slots.len() && linked(upper + 1) {
                upper += 1;
            }
            for level in &slots[lower..=upper] {
                for &(a, b) in *level {
                    if !(a..=b).contains(&j) {
                        distance = distance.min(j.abs_diff(a).min(j.abs_diff(b)));
                    }
                }
            }
            // A shallow S-curve in plan, from the flush outer fins to the glass.
            let t = distance as f32 / 8.;
            let depth = 0.45 + (HALF_DEPTH - BACK - 0.45) * t * t * (3. - 2. * t);
            let width = if j == 0 || j == 57 { 1. } else { 0.84 };
            let x = k * x;
            let front = k * (BACK + depth - 0.035);
            // Leave the last slots of the perpendicular facade visible.
            let back = if j == 0 || j == 57 {
                k * (BACK + (depth - 0.76).max(0.))
            } else {
                k * BACK
            };
            let y0 = if lower < row { y } else { y + 1.34 };
            let y1 = y + PITCH;
            let edge = Vec3::X * width * 0.5;
            let a = vec3(x, y0, front);
            let b = vec3(x, y1, front);
            // Recessed return faces stay in shade, even outside the shadow map.
            for side in [-1., 1.] {
                let offset = edge * side;
                let dz = Vec3::Z * (back - front);
                s.face(
                    [a + offset + dz, a + offset, b + offset, b + offset + dz],
                    shade(0xbbb7ab, if k * side > 0. { 0.53 } else { 0.77 }),
                );
            }
            s.face([a - edge, a + edge, b + edge, b - edge], c(WHITE_STONE));
        }
    }
}

// Flat details on the curtain wall and the ends of the entrance beams.
// Using faces keeps fine metalwork out of the collision list.
fn panel(s: &mut Scene, p: Vec3, u: Vec3, v: Vec3, tint: u32) {
    s.face([p - u - v, p + u - v, p + u + v, p - u + v], c(tint));
}

// An abstract seal, also visible from below when walking under the south eaves.
fn seal(s: &mut Scene, p: Vec3, normal: Vec3) {
    let u = Vec3::X;
    let v = normal.cross(u);
    panel(s, p + normal * 0.012, u * 0.334, v * 0.334, 0x502e27);
    let p = p + normal * 0.026;
    for side in [-1., 1.] {
        let a = p + v * (0.24 * side);
        panel(s, a, u * 0.27, v * 0.035, 0xd09371);
        for x in [-0.235, 0., 0.235] {
            panel(
                s,
                a - v * (0.115 * side) + u * x,
                u * 0.035,
                v * 0.08,
                0xd09371,
            );
        }
    }
}

fn projecting_beam(s: &mut Scene, x: f32, y: f32, front: f32) {
    s.cube(
        x,
        y,
        (front + BACK) * 0.5,
        0.78,
        0.78,
        front - BACK,
        0xa96045,
    );
    seal(s, vec3(x, y, front), Vec3::Z);
}

// White 心至楼 and gold 北大门, on a 16-unit grid as viewed from the north.
fn north_name(s: &mut Scene) {
    let mut glyph = |x: f32, strokes: &[&[(u8, u8)]], lintel: bool| {
        let (y, z, scale, color) = if lintel {
            (4.2, -34.59, 0.047, 0xffda83)
        } else {
            (11.25, -37.67, 0.1, 0xfffaf1)
        };
        let point =
            |(u, v): (u8, u8)| vec3(x + (8. - u as f32) * scale, y + (8. - v as f32) * scale, z);
        for stroke in strokes {
            for pair in stroke.windows(2) {
                let a = point(pair[0]);
                let b = point(pair[1]);
                let tangent = (b - a).normalize();
                let across = Vec3::Z.cross(tangent);
                panel(
                    s,
                    (a + b) * 0.5,
                    across * (0.68 * scale),
                    (b - a) * 0.5 + tangent * (0.45 * scale),
                    color,
                );
            }
        }
    };
    glyph(
        3.,
        &[
            &[(3, 7), (1, 12)],
            &[(5, 6), (6, 12), (8, 14), (13, 14), (14, 11)],
            &[(7, 2), (10, 5)],
            &[(12, 6), (15, 9)],
        ],
        false,
    );
    glyph(
        0.,
        &[
            &[(2, 2), (14, 2)],
            &[(7, 2), (3, 7), (12, 6)],
            &[(10, 4), (14, 8)],
            &[(8, 7), (8, 14)],
            &[(3, 10), (13, 10)],
            &[(1, 14), (15, 14)],
        ],
        false,
    );
    glyph(
        -3.,
        &[
            &[(1, 5), (6, 5)],
            &[(4, 1), (4, 15)],
            &[(4, 5), (1, 11)],
            &[(4, 7), (6, 9)],
            &[(8, 1), (9, 3)],
            &[(14, 1), (13, 3)],
            &[(7, 4), (15, 4)],
            &[(11, 1), (11, 8)],
            &[(11, 4), (7, 8)],
            &[(11, 4), (15, 8)],
            &[(10, 8), (8, 12), (15, 15)],
            &[(13, 10), (12, 13), (7, 15)],
            &[(7, 10), (15, 10)],
        ],
        false,
    );
    glyph(
        1.15,
        &[
            &[(6, 1), (6, 15)],
            &[(1, 6), (6, 6)],
            &[(1, 13), (6, 11)],
            &[(10, 1), (10, 14), (14, 14), (15, 11)],
            &[(10, 8), (15, 4)],
        ],
        true,
    );
    glyph(
        0.,
        &[
            &[(1, 6), (15, 6)],
            &[(8, 1), (8, 6), (6, 11), (1, 15)],
            &[(8, 6), (10, 11), (15, 15)],
        ],
        true,
    );
    glyph(
        -1.15,
        &[
            &[(3, 1), (5, 4)],
            &[(2, 5), (2, 15)],
            &[(7, 2), (14, 2), (14, 15), (11, 15)],
        ],
        true,
    );
}

// The built north portal has a continuous folded fascia, unlike the exposed
// beam ends in the design elevation. Its stanchions continue to the soffit.
fn north_canopy(s: &mut Scene, ceiling: f32) {
    s.cube(0., 11.25, -34.93, 29.34, 1.92, 4.94, 0x734331);
    for i in -8..8 {
        s.cube(
            (i as f32 + 0.5) * GRID,
            11.25,
            -37.49,
            0.87,
            2.,
            0.3,
            0xa46b51,
        );
    }
    for x in [-13.5, -4.5, 4.5, 13.5] {
        s.cube(
            x,
            (ceiling + 12.) * 0.5,
            -35.4,
            0.83,
            ceiling - 12.,
            1.52,
            0x86513b,
        );
    }
    for side in [-1., 1.] {
        s.cube(side * 13.5, 5.15, -35.99, 2.31, 10.3, 2.7, 0x80503e);
        for dx in [-0.75, 0.75] {
            s.cube(side * 13.5 + dx, 6.12, -37.46, 0.84, 12.24, 0.32, 0xa46b51);
        }
    }
    north_name(s);
}

// Sixteen projecting beams alternate with seventeen hangers on each tier.
fn south_canopy(s: &mut Scene, ceiling: f32) {
    for x in [-4.5, 4.5] {
        projecting_beam(s, x, 5.55, 36.9);
    }
    for level in 0..2 {
        let y = 10.1 + level as f32 * PITCH;
        let front = if level == 0 { 34.1 } else { 35.6 };
        let bottom = y - 1.48;
        for i in -8..=8 {
            let x = i as f32 * GRID;
            // Each row steps forward so the underside of both ranks reads
            // from the stair. The square ends remain clear of the next rank.
            s.cube(
                x,
                (bottom + ceiling) * 0.5,
                front,
                0.76,
                ceiling - bottom,
                0.76,
                0x995c46,
            );
            seal(s, vec3(x, bottom, front), -Vec3::Y);
            if i < 8 {
                projecting_beam(s, x + GRID * 0.5, y, front + 2.31);
            }
        }
    }
}

// Paired uprights, a deep double rack of beam ends and a glazed vestibule.
fn portico(s: &mut Scene, k: f32) {
    let south = k > 0.;
    let half = if south { 13.5 } else { 22.5 };
    let ceiling = if south { 19.8 } else { 14.9 };
    // Keep the short landing over the west climbing sequence.
    if south {
        s.cube(-10., 5.22, 35.55, 5.45, 0.48, 5.9, 0xa49f93);
        s.cube(-10., 5.38, 38.47, 5.55, 0.16, 0.13, IVORY);
    }
    s.cube(0., 4.93, k * 34.53, 6.44, 0.28, 3.84, 0xb4aca0);
    s.cube(
        0.,
        (ceiling + 5.) * 0.5,
        k * 32.48,
        half * 2.,
        ceiling - 5.,
        0.12,
        GLASS,
    );
    for side in [-1., 1.] {
        for axis in [4.5, 13.5, 22.5, 31.5, 40.5] {
            if !south && axis < half {
                continue;
            }
            let tall = axis < half;
            let high = if tall { 10.2 } else { SILL };
            let z = if tall { 35.4 } else { 35. };
            for dx in [-0.7, 0.7] {
                let x = side * axis + dx;
                s.cube(x, high * 0.5, k * z, 0.83, high, 1.52, COPPER);
                s.cube(x, high * 0.5, k * (z + 0.78), 0.42, high, 0.06, 0xc38550);
                s.cube(x, 0.24, k * z, 0.96, 0.48, 1.65, GREY);
            }
            if !tall && axis > half {
                let x = side * (axis - 4.5);
                s.cube(x, 1.78, k * 33., 8.78, 0.87, 0.53, COPPER);
                for j in -2..=2 {
                    vent(s, k, x + j as f32 * 1.5, 2.43);
                }
            }
        }
        // Full-height window bays continue behind the canopy.
        let mut x = GRID * 0.5;
        while x < half {
            panel(
                s,
                vec3(side * x, (ceiling + SILL) * 0.5, k * 32.58),
                Vec3::X * (k * 0.047),
                Vec3::Y * ((ceiling - SILL) * 0.5),
                FRAME,
            );
            x += GRID;
        }
    }
    let mut y = SILL + PITCH * 0.5;
    while y < ceiling {
        panel(
            s,
            vec3(0., y, k * 32.6),
            Vec3::X * (k * half),
            Vec3::Y * 0.048,
            FRAME,
        );
        y += PITCH * 0.5;
    }
    if south {
        south_canopy(s, ceiling);
    } else {
        north_canopy(s, ceiling);
    }
}

fn flank(s: &mut Scene, k: f32) {
    for end in [-1., 1.] {
        // The white end bays wrap around the corner. The exposed glass
        // at the ends of two south slots continues onto the side wall.
        for row in 0..10 {
            let y = SILL + row as f32 * PITCH;
            let is_right = k == end;
            let (lo, hi) = match (end > 0., is_right, row) {
                (true, true, 5) | (true, false, 3) => (9, 13),
                (true, false, 8) | (false, false, 7) => (10, 13),
                (false, true, 6) => (9, 13),
                (_, _, 2) => (0, 5),
                _ => (14, 14),
            };
            for i in 0..=13 {
                let z = end * (14.65 + i as f32 * 1.6);
                if !(lo..=hi).contains(&i) {
                    s.cube(
                        k * 41.805,
                        y + PITCH * 0.5,
                        z,
                        2.69,
                        PITCH,
                        0.78,
                        WHITE_STONE,
                    );
                }
            }
            let (a, b) = match row {
                1 | 4 => (14.3, 30.25),
                3 | 8 => (19.6, 36.),
                7 => (14.3, 26.),
                _ => (14.3, 36.),
            };
            s.cube(
                k * 41.83,
                y + 0.67,
                end * (a + b) * 0.5,
                2.74,
                1.34,
                b - a,
                WHITE_STONE,
            );
        }
    }
    for z in [-31.5, -22.5, -13.5, -4.5, 4.5, 13.5, 22.5, 31.5] {
        s.cube(k * 40.5, 2.55, z, 1.22, 5.1, 1.32, COPPER);
        s.cube(k * 40.5, 0.21, z, 1.4, 0.42, 1.51, GREY);
    }
    // Screen modules follow the ten-by-thirteen frame in the side photo.
    let (bottom, top) = (10.3, 50.15);
    // The screen sits above a recessed open gallery. Continue the sill
    // through the middle bay and set the handrail just behind the edge.
    let deck = SILL + 1.34;
    s.cube(k * 41.83, SILL + 0.67, 0., 2.74, 1.34, 28.6, WHITE_STONE);
    for z in [-13.5, -4.5, 4.5, 13.5] {
        s.cube(
            k * 41.56,
            (bottom + deck) * 0.5,
            z,
            0.83,
            bottom - deck,
            0.82,
            COPPER,
        );
    }
    for y in [deck + 0.93, deck + 1.1] {
        s.cube(k * 42.75, y, 0., 0.08, 0.065, 28.6, IVORY);
    }
    for i in -70..=70 {
        let post = i % 10 == 0;
        let h = if post { 1.1 } else { 0.93 };
        let w = if post { 0.04 } else { 0.015 };
        panel(
            s,
            vec3(k * 42.75, deck + h * 0.5, i as f32 * 0.2),
            Vec3::Y * (h * 0.5),
            Vec3::Z * (k * w),
            IVORY,
        );
    }
    for j in -4..=4 {
        s.cube(k * 41.15, 30.2, j as f32 * 3., 1.42, 0.29, 0.28, DARK);
    }
    s.cube(
        k * 41.81,
        (top + bottom) * 0.5,
        0.,
        0.28,
        top - bottom,
        27.5,
        0xb46f45,
    );
    for j in -5..=5 {
        s.cube(
            k * 42.03,
            (top + bottom) * 0.5,
            j as f32 * 2.75,
            0.23,
            top - bottom,
            0.105,
            DARK,
        );
    }
    for j in 0..=13 {
        let y = bottom + (top - bottom) * j as f32 / 13.;
        s.cube(k * 42.03, y, 0., 0.24, 0.11, 27.58, DARK);
    }
    for z in [-13.9, 13.9] {
        s.cube(k * 41.68, 30.2, z, 1.98, 40.35, 0.24, COPPER);
    }
}

pub(super) fn build(s: &mut Scene) {
    // Four separate wings keep the light well open to the glazing below.
    atrium::shell(s);
    for k in [-1., 1.] {
        s.cube(0., 26., k * 27.48, 81., 42., 10., GLASS);
        s.cube(k * 36., 27.6, 0., 9., 45.2, 45., GLASS);
        facade(s, k);
        flank(s, k);
        portico(s, k);
    }
    roof::build(s);
}
